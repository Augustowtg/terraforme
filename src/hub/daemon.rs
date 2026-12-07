//! O processo do hub (`terra __hub`): escuta no [`Endpoint`], guarda o
//! estado das instâncias e repassa o que muda aos monitores.
//!
//! ```text
//! serve():
//!     trava o hub.guard; outro processo tem a trava → outro hub está vivo → sai
//!     conecta? um hub de antes da trava está vivo → sai
//!     apaga o socket órfão (de um hub morto) e faz o bind
//!     grava o hub.lock (temporário + rename)
//!     retoma as execuções que ficaram na fila (ver dispatch)
//!     loop: aceita conexões (uma thread por cliente); vê as execuções; a
//!           cada 1 s marca as instâncias stale e tira as gone; sem
//!           conexões por IDLE_EXIT e sem execução rodando, apaga o lock e sai
//! ```
//!
//! Dois hubs iniciando juntos se resolvem sozinhos: só um consegue a trava.
//!
//! O hub nunca escreve direto num cliente: cada conexão tem uma
//! [`Outbox`], uma fila limitada com uma thread que escreve. Um cliente que
//! não lê enche a fila e é desconectado, sem segurar os outros.

use std::fs::{self, File, OpenOptions};
use std::io::{self, BufReader, Write};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{self, SyncSender, TrySendError};
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread;
use std::time::{Duration, Instant};

use anyhow::{Context, Result};
use interprocess::local_socket::prelude::*;
use interprocess::local_socket::{ListenerNonblockingMode, ListenerOptions, Stream};
use serde_json::{Value, json};

use super::endpoint::Endpoint;
use super::protocol::{Health, now, recv, send};
use super::{APP_VERSION, Conn, GONE_KEEP, LOG_MAX, OUTBOX, PROTO, STALE_AFTER};
use crate::orchestrator::config::Config;

/// De quanto em quanto tempo o hub revê a saúde das instâncias.
const SWEEP: Duration = Duration::from_secs(1);
/// A espera entre um `accept` vazio e o próximo.
const POLL: Duration = Duration::from_millis(50);
/// O tempo sem conexões dos hubs dos testes: folgado para a máquina lenta
/// (o runner do CI) não fechar o hub entre duas conexões do teste.
#[cfg(test)]
pub(crate) const TEST_IDLE: Duration = Duration::from_secs(2);

mod dispatch;
mod mail;

/// Roda o hub deste usuário até ele ficar sem conexões.
pub fn run() -> Result<()> {
    // O servidor do app mobile, aberto na rede enquanto o hub vive; com a
    // porta ocupada (outro hub), o hub segue sem ele.
    thread::spawn(|| crate::remote::listen_default());
    serve(&Endpoint::current()?, super::IDLE_EXIT)
}

/// Roda o hub em `endpoint`; sai depois de `idle_exit` sem conexões, ou
/// logo, se outro hub já está vivo.
pub fn serve(endpoint: &Endpoint, idle_exit: Duration) -> Result<()> {
    endpoint.prepare()?;
    let log = Arc::new(Log::open(endpoint));
    let Some((listener, _guard)) = bind(endpoint)? else {
        log.line("outro hub já está vivo; saindo");
        return Ok(());
    };
    write_lock(endpoint).context("não foi possível gravar o hub.lock")?;
    log.line(&format!(
        "hub {APP_VERSION} (proto {PROTO}) em {}",
        endpoint.socket.display()
    ));
    let hub = Arc::new(Hub {
        state: Mutex::default(),
        home: endpoint.home.clone(),
        claude: endpoint.claude.clone(),
        config: Mutex::default(),
        dispatcher: Mutex::default(),
        quit: AtomicBool::new(false),
        clients: AtomicU64::new(0),
        idle_since: Mutex::new(Some(Instant::now())),
        next_conn: AtomicU64::new(1),
        log,
    });
    // As execuções que ficaram na fila quando o hub anterior saiu.
    hub.recover();
    // O tempo sem conexões conta a partir de agora, com o hub pronto.
    *hub.idle_since.lock().unwrap() = Some(Instant::now());
    let mut last_sweep = Instant::now();
    loop {
        match listener.accept() {
            Ok(stream) => {
                client(&hub, stream);
                continue;
            }
            Err(err) if err.kind() == io::ErrorKind::WouldBlock => thread::sleep(POLL),
            Err(err) => {
                hub.log.line(&format!("accept falhou: {err}"));
                thread::sleep(POLL);
            }
        }
        hub.poll_runs();
        if last_sweep.elapsed() >= SWEEP {
            hub.sweep();
            // Uma mudança no orchestrator.toml (despausar, mais execuções
            // ao mesmo tempo) vale em até 1 s.
            hub.pump();
            last_sweep = Instant::now();
        }
        if hub.quit.load(Ordering::SeqCst) {
            hub.log
                .line("um terra com o protocolo mais novo pediu a troca do hub");
            break;
        }
        let idle = hub.idle_since.lock().unwrap().map(|t| t.elapsed());
        // Com execução rodando, o hub espera mesmo sem janelas.
        if idle.is_some_and(|idle| idle >= idle_exit) && !hub.busy() {
            // Um terra que acabou de conectar espera na fila do listener:
            // sair agora o deixaria com a conexão fechada sem resposta.
            if let Ok(stream) = listener.accept() {
                client(&hub, stream);
                continue;
            }
            hub.log.line("nenhum terminal aberto; saindo");
            break;
        }
    }
    remove_lock(endpoint);
    Ok(())
}

/// Atende a conexão aceita numa thread própria.
fn client(hub: &Arc<Hub>, stream: Stream) {
    // Em alguns sistemas Unix, a conexão aceita herda o `O_NONBLOCK` do
    // listener; o hub lê bloqueando.
    #[cfg(unix)]
    if let Err(err) = stream.set_nonblocking(false) {
        hub.log.line(&format!("conexão sem modo bloqueante: {err}"));
        return;
    }
    hub.clients.fetch_add(1, Ordering::SeqCst);
    *hub.idle_since.lock().unwrap() = None;
    let hub = Arc::clone(hub);
    thread::spawn(move || {
        hub.handle(stream);
        if hub.clients.fetch_sub(1, Ordering::SeqCst) == 1 {
            *hub.idle_since.lock().unwrap() = Some(Instant::now());
        }
    });
}

/// O listener do hub (com a trava do `hub.guard`, que vive com ele), ou
/// `None` se outro hub já está vivo.
///
/// Quem decide é a trava: só um processo a tem, e o SO a solta quando ele
/// morre (até num `kill -9`). Com ela, um socket que ainda existe é de um
/// hub morto e pode ser apagado; sem ela, dois hubs subindo juntos depois
/// de um `kill -9` apagariam o socket um do outro e ficariam os dois vivos.
fn bind(endpoint: &Endpoint) -> Result<Option<(LocalSocketListener, File)>> {
    let guard = OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(&endpoint.guard)
        .with_context(|| format!("não foi possível abrir {}", endpoint.guard.display()))?;
    match guard.try_lock() {
        Ok(()) => {}
        Err(fs::TryLockError::WouldBlock) => return Ok(None),
        Err(fs::TryLockError::Error(err)) => {
            return Err(err).context("não foi possível travar o hub.guard");
        }
    }
    // Um hub de antes da trava (v0.9) não a pega: se ele atende, fica ele.
    if Stream::connect(endpoint.name()?).is_ok() {
        return Ok(None);
    }
    // O socket que sobrou é de um hub morto (no Windows, o pipe some com
    // ele e não há o que apagar).
    #[cfg(unix)]
    let _ = fs::remove_file(&endpoint.socket);
    let options = ListenerOptions::new()
        .name(endpoint.name()?)
        .nonblocking(ListenerNonblockingMode::Accept);
    // No Windows, só o usuário (e o sistema) abrem o pipe.
    #[cfg(windows)]
    let options = {
        use interprocess::os::windows::local_socket::ListenerOptionsExt;
        options.security_descriptor(super::endpoint::owner_only()?)
    };
    match options.create_sync() {
        Ok(listener) => Ok(Some((listener, guard))),
        // Um hub de antes da trava ganhou a corrida.
        Err(err) if in_use(&err) => Ok(None),
        Err(err) => Err(err)
            .with_context(|| format!("não foi possível escutar em {}", endpoint.socket.display())),
    }
}

type LocalSocketListener = interprocess::local_socket::Listener;

fn in_use(err: &io::Error) -> bool {
    matches!(
        err.kind(),
        io::ErrorKind::AddrInUse | io::ErrorKind::PermissionDenied
    )
}

/// Grava o `hub.lock` de forma atômica (temporário + rename).
fn write_lock(endpoint: &Endpoint) -> io::Result<()> {
    let lock = json!({
        "pid": std::process::id(),
        "start_time": now(),
        "endpoint": endpoint.socket.to_string_lossy(),
        "proto": PROTO,
        "versao_app": APP_VERSION,
    });
    let tmp = endpoint.lock.with_extension("lock.tmp");
    fs::write(&tmp, format!("{lock:#}\n"))?;
    fs::rename(&tmp, &endpoint.lock)
}

/// Apaga o `hub.lock`, se ainda é o deste hub.
fn remove_lock(endpoint: &Endpoint) {
    let ours = fs::read_to_string(&endpoint.lock)
        .ok()
        .and_then(|text| serde_json::from_str::<Value>(&text).ok())
        .is_some_and(|lock| lock["pid"] == std::process::id());
    if ours {
        let _ = fs::remove_file(&endpoint.lock);
    }
}

/// O `hub.log`: o hub não tem terminal. Passando de [`LOG_MAX`], ele vira
/// `hub.log.1` (o anterior sai) e recomeça.
struct Log {
    path: PathBuf,
    file: Mutex<Option<File>>,
}

impl Log {
    fn open(endpoint: &Endpoint) -> Self {
        Self {
            path: endpoint.log.clone(),
            file: Mutex::new(Self::append(&endpoint.log)),
        }
    }

    fn append(path: &PathBuf) -> Option<File> {
        OpenOptions::new().create(true).append(true).open(path).ok()
    }

    fn line(&self, text: &str) {
        let mut file = self.file.lock().unwrap_or_else(|e| e.into_inner());
        let Some(open) = file.as_mut() else {
            return;
        };
        let _ = writeln!(
            open,
            "{} [{}] {text}",
            jiff::Timestamp::now(),
            std::process::id()
        );
        if open.metadata().is_ok_and(|m| m.len() > LOG_MAX) {
            let _ = fs::rename(&self.path, self.path.with_extension("log.1"));
            *file = Self::append(&self.path);
        }
    }
}

/// A fila de saída de uma conexão: uma thread escreve o que entra nela.
/// Cheia ([`OUTBOX`] mensagens), o cliente é lento demais e a conexão fecha.
#[derive(Clone)]
struct Outbox {
    tx: SyncSender<Value>,
    conn: Conn,
    log: Arc<Log>,
}

impl Outbox {
    fn open(conn: Conn, log: Arc<Log>) -> Self {
        let (tx, rx) = mpsc::sync_channel::<Value>(OUTBOX);
        let mut out = conn.clone();
        let failed = Arc::clone(&log);
        thread::spawn(move || {
            while let Ok(msg) = rx.recv() {
                if let Err(err) = send(&mut out, &msg) {
                    failed.line(&format!("envio falhou: {err}"));
                    out.close();
                    break;
                }
            }
        });
        Self { tx, conn, log }
    }

    /// Põe `msg` na fila. `false` quando o cliente caiu ou está lento
    /// demais: aí a conexão fecha, e quem a lê vê o fim.
    fn push(&self, msg: Value) -> bool {
        match self.tx.try_send(msg) {
            Ok(()) => true,
            Err(err) => {
                if matches!(err, TrySendError::Full(_)) {
                    self.log
                        .line("cliente lento (fila de saída cheia); desconectado");
                }
                self.conn.close();
                false
            }
        }
    }
}

/// Uma instância no hub.
struct Entry {
    /// O objeto que os monitores recebem.
    info: Value,
    health: Health,
    last_signal: Instant,
    gone_at: Option<Instant>,
    /// A conexão dona do registro: uma instância que reconecta troca de
    /// conexão, e o fim da antiga não pode marcá-la como `gone`.
    conn: u64,
    /// A fila de saída da instância (as mensagens para as abas dela).
    outbox: Outbox,
}

#[derive(Default)]
struct State {
    /// Na ordem em que chegaram.
    instances: Vec<(String, Entry)>,
    monitors: Vec<(u64, Outbox)>,
    /// Os pedidos do `terra term` esperando a resposta da janela.
    terms: std::collections::HashMap<u64, mpsc::Sender<Value>>,
}

impl State {
    fn entry(&mut self, id: &str) -> Option<&mut Entry> {
        self.instances
            .iter_mut()
            .find(|(i, _)| i == id)
            .map(|(_, e)| e)
    }

    /// Manda `msg` a todos os monitores; o que não recebe sai da lista.
    fn broadcast(&mut self, msg: &Value) {
        self.monitors.retain(|(_, out)| out.push(msg.clone()));
    }

    fn update(&mut self, id: &str, changes: Value) {
        self.broadcast(&json!({"t": "instance_updated", "id": id, "changes": changes}));
    }
}

struct Hub {
    state: Mutex<State>,
    /// A pasta do orquestrador (o `orchestrator.toml` e as mensagens).
    home: PathBuf,
    /// O `claude` das execuções, quando não é o do `PATH` (os testes).
    claude: Option<PathBuf>,
    /// A última configuração válida e o último erro dela (ver
    /// [`Hub::config`]).
    config: Mutex<(Config, Option<String>)>,
    /// As filas e as execuções dos agentes da configuração.
    dispatcher: Mutex<dispatch::Dispatcher>,
    /// Pedido de saída (um terra com o protocolo mais novo).
    quit: AtomicBool,
    /// As conexões abertas, de qualquer papel.
    clients: AtomicU64,
    /// Desde quando o hub está sem conexões.
    idle_since: Mutex<Option<Instant>>,
    next_conn: AtomicU64,
    log: Arc<Log>,
}

impl Hub {
    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// A próxima mensagem da conexão; `None` no fim dela ou num erro de
    /// leitura, que vai para o log.
    fn read(&self, input: &mut BufReader<Conn>) -> Option<Value> {
        match recv(input) {
            Ok(msg) => msg,
            Err(err) => {
                self.log.line(&format!("leitura falhou: {err}"));
                None
            }
        }
    }

    fn handle(&self, stream: Stream) {
        let conn = self.next_conn.fetch_add(1, Ordering::SeqCst);
        let stream = Conn::new(stream);
        let mut input = BufReader::new(stream.clone());
        let output = Outbox::open(stream, Arc::clone(&self.log));
        let hello = match recv(&mut input) {
            Ok(Some(hello)) if hello["t"] == "hello" => hello,
            Err(err) => return self.log.line(&format!("conexão recusada: {err}")),
            _ => return,
        };
        match hello["role"].as_str() {
            Some("instance") => self.instance(conn, hello, input, &output),
            Some("monitor") => self.monitor(conn, input, output),
            Some("sender") => self.sender(input, &output),
            _ => {}
        }
        // A conexão fecha quando a thread da fila termina de escrever o que
        // ficou (o `reject`, por exemplo) e solta a última cópia dela.
    }

    fn instance(&self, conn: u64, hello: Value, mut input: BufReader<Conn>, output: &Outbox) {
        let proto = hello["proto"].as_u64().unwrap_or(0);
        if proto != PROTO {
            // O mais novo vence: com o terra mais novo, o hub sai e ele
            // inicia outro; com o mais antigo, ele segue sem o hub.
            let newer = proto > PROTO;
            let action = if newer {
                "restart_hub"
            } else {
                "upgrade_instance"
            };
            output.push(json!({"t": "reject", "reason": "proto_mismatch", "action": action}));
            if newer {
                self.quit.store(true, Ordering::SeqCst);
            }
            return;
        }
        let Some(id) = hello["id"].as_str().map(str::to_string) else {
            return;
        };
        let mut info = hello;
        let rejected = self.claim_names(&id, &mut info["status"]);
        if let Some(fields) = info.as_object_mut() {
            for key in ["t", "proto", "role"] {
                fields.remove(key);
            }
            fields.insert("health".into(), Health::Alive.as_str().into());
            fields.insert("last_seen".into(), now().into());
            fields.insert("reason".into(), Value::Null);
        }
        {
            let mut state = self.state();
            state.instances.retain(|(i, _)| *i != id);
            state.broadcast(&json!({"t": "instance_added", "instance": info}));
            state.instances.push((
                id.clone(),
                Entry {
                    info,
                    health: Health::Alive,
                    last_signal: Instant::now(),
                    gone_at: None,
                    conn,
                    outbox: output.clone(),
                },
            ));
        }
        if !output.push(json!({"t": "welcome", "proto": PROTO, "hub": APP_VERSION})) {
            return self.gone(&id, conn, None);
        }
        for msg in rejected {
            output.push(msg);
        }
        let mut reason = None;
        while let Some(msg) = self.read(&mut input) {
            match msg["t"].as_str() {
                Some("heartbeat") => self.signal(&id, None),
                Some("status") => self.signal(&id, Some(&msg)),
                Some("ack") => self.ack(msg["id"].as_str().unwrap_or_default()),
                Some("term_reply") => self.term_reply(msg),
                // A resposta do usuário a um pedido de permissão de uma
                // execução (ver dispatch).
                Some("permission_answer") => self.permission_answer(
                    msg["run"].as_str().unwrap_or_default(),
                    msg["request_id"].as_str().unwrap_or_default(),
                    msg["allow"] == true,
                ),
                // Depois do `bye`, a instância não manda mais nada; a
                // conexão fecha no `gone` (a janela ainda a lê numa thread).
                Some("bye") => {
                    reason = Some(msg["reason"].as_str().unwrap_or("exit").to_string());
                    break;
                }
                _ => {}
            }
        }
        self.gone(&id, conn, reason);
    }

    /// Um sinal da instância: o `heartbeat` ou um `status`.
    fn signal(&self, id: &str, status: Option<&Value>) {
        let mut state = self.state();
        let Some(entry) = state.entry(id) else {
            return;
        };
        entry.last_signal = Instant::now();
        let seen = now();
        entry.info["last_seen"] = seen.into();
        let mut changes = serde_json::Map::new();
        if entry.health == Health::Stale {
            entry.health = Health::Alive;
            entry.info["health"] = Health::Alive.as_str().into();
            changes.insert("health".into(), Health::Alive.as_str().into());
        }
        if let Some(msg) = status {
            let mut fields = msg.clone();
            if let Some(fields) = fields.as_object_mut() {
                fields.remove("t");
            }
            let rejected = self.claim_names_in(&state, id, &mut fields);
            let Some(entry) = state.entry(id) else {
                return;
            };
            for msg in rejected {
                entry.outbox.push(msg);
            }
            entry.info["status"] = fields.clone();
            changes.insert("status".into(), fields);
        }
        if !changes.is_empty() {
            changes.insert("last_seen".into(), seen.into());
            state.update(id, Value::Object(changes));
        }
    }

    /// A conexão da instância fechou: o sinal principal de morte (o SO
    /// fecha o socket até num `kill -9`).
    fn gone(&self, id: &str, conn: u64, reason: Option<String>) {
        let mut state = self.state();
        let Some(entry) = state.entry(id).filter(|e| e.conn == conn) else {
            return;
        };
        let reason = reason.unwrap_or_else(|| "crash".into());
        // Fecha a conexão: a thread da janela que lê o hub vê o fim.
        entry.outbox.conn.close();
        entry.health = Health::Gone;
        entry.gone_at = Some(Instant::now());
        entry.info["health"] = Health::Gone.as_str().into();
        entry.info["reason"] = reason.clone().into();
        state.update(id, json!({"health": "gone", "reason": reason}));
    }

    fn monitor(&self, conn: u64, mut input: BufReader<Conn>, output: Outbox) {
        if !output.push(json!({"t": "welcome", "proto": PROTO, "hub": APP_VERSION})) {
            return;
        }
        loop {
            match self.read(&mut input) {
                Some(msg) if msg["t"] == "subscribe" => break,
                Some(_) => {}
                None => return,
            }
        }
        {
            let mut state = self.state();
            // Com o lock, nenhuma mudança passa à frente do snapshot.
            let instances: Vec<&Value> = state.instances.iter().map(|(_, e)| &e.info).collect();
            if !output.push(json!({"t": "snapshot", "instances": instances})) {
                return;
            }
            state.monitors.push((conn, output));
        }
        // Depois do `subscribe`, o monitor só manda o `bye`, ao fechar.
        while let Some(msg) = self.read(&mut input) {
            if msg["t"] == "bye" {
                break;
            }
        }
        self.state().monitors.retain(|(c, _)| *c != conn);
    }

    /// Marca como `stale` as instâncias sem sinal e tira as `gone` antigas.
    fn sweep(&self) {
        let mut state = self.state();
        let mut stale = Vec::new();
        let mut removed = Vec::new();
        for (id, entry) in &mut state.instances {
            match entry.health {
                Health::Alive if entry.last_signal.elapsed() > STALE_AFTER => {
                    entry.health = Health::Stale;
                    entry.info["health"] = Health::Stale.as_str().into();
                    stale.push(id.clone());
                }
                Health::Gone if entry.gone_at.is_some_and(|t| t.elapsed() > GONE_KEEP) => {
                    removed.push((id.clone(), entry.info["reason"].clone()));
                }
                _ => {}
            }
        }
        for id in stale {
            state.update(&id, json!({"health": "stale"}));
        }
        for (id, reason) in removed {
            state.instances.retain(|(i, _)| *i != id);
            state.broadcast(&json!({"t": "instance_removed", "id": id, "reason": reason}));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hub::client;

    use crate::hub::protocol::Status;

    #[test]
    fn the_log_turns_into_log_1_past_the_limit() {
        let dir = tempfile::tempdir().unwrap();
        let endpoint = Endpoint::in_dir(dir.path());
        let log = Log::open(&endpoint);
        let line = "x".repeat(1000);
        for _ in 0..1100 {
            log.line(&line);
        }
        let old = fs::metadata(endpoint.log.with_extension("log.1")).unwrap();
        assert!(old.len() > LOG_MAX);
        assert!(fs::metadata(&endpoint.log).unwrap().len() < LOG_MAX / 2);
    }

    #[test]
    fn instances_join_update_and_leave_while_the_monitor_follows() {
        let dir = tempfile::tempdir().unwrap();
        let endpoint = Endpoint::in_dir(dir.path());
        let server = {
            let endpoint = endpoint.clone();
            thread::spawn(move || serve(&endpoint, TEST_IDLE).unwrap())
        };
        // O monitor espera o hub subir (sem iniciar outro).
        let monitor = client::Monitor::start_with(endpoint.clone(), false);
        let wait = |what: &str, ok: &dyn Fn(&[crate::hub::protocol::Instance]) -> bool| {
            let deadline = Instant::now() + Duration::from_secs(5);
            loop {
                let (_, instances) = monitor.instances();
                if ok(&instances) {
                    return instances;
                }
                assert!(Instant::now() < deadline, "esperando {what}: {instances:?}");
                thread::sleep(Duration::from_millis(20));
            }
        };
        let status = Status {
            chats: 1,
            ..Status::default()
        };
        let mut reporter = client::Reporter::start_with(
            endpoint.clone(),
            false,
            "terraforme-cli".into(),
            "/proj/terraforme-cli".into(),
            status,
        );
        let instances = wait("a instância entrar", &|i| i.len() == 1);
        assert_eq!(instances[0].workspace, "terraforme-cli");
        assert_eq!(instances[0].health, Health::Alive);
        assert!(!instances[0].status.running);

        reporter.set_status(Status {
            running: true,
            task: Some("Pensando...".into()),
            chats: 3,
            agents: 2,
            ..Status::default()
        });
        let instances = wait("o status chegar", &|i| i[0].status.running);
        assert_eq!(instances[0].status.agents, 2);
        assert_eq!(instances[0].status.task.as_deref(), Some("Pensando..."));

        // O `terra status`: a lista de uma vez.
        let snapshot = client::snapshot_with(&endpoint, false).unwrap();
        assert_eq!(snapshot.len(), 1);

        // Fechar o terra manda o `bye`.
        drop(reporter);
        let instances = wait("a instância sair", &|i| i[0].health == Health::Gone);
        assert_eq!(instances[0].reason.as_deref(), Some("exit"));

        // Sem conexões, o hub sai sozinho e leva o lock.
        drop(monitor);
        server.join().unwrap();
        assert!(!endpoint.lock.exists());
    }
}
