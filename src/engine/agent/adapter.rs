//! O contrato entre o chat e um provedor de agente (padrão Adapter).
//!
//! Cada provedor (route) — Claude CLI, uma API, outro CLI... — implementa
//! [`ChatAdapter`] traduzindo o seu protocolo para [`Request`] na ida e
//! [`AgentEvent`]s na volta. O chat só conhece este contrato, então um
//! provedor novo entra sem mudar a interface: basta implementar o trait e
//! registrá-lo em [`super::adapters::all`].

use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;
use std::sync::mpsc::Receiver;
use std::time::{Duration, Instant};

use super::{AccountState, AccountStatus, AgentEvent, LoginCommand, LoginStrategy, PermissionMode};
use crate::extension::Contribution;

/// Uma skill instalada no provedor, onde (ex.: `usuário`) e o arquivo dela.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProviderSkill {
    /// Como se chama na `/` (ex.: `docs`, `postman:api-mocking`).
    pub name: String,
    pub description: String,
    pub scope: &'static str,
    pub path: PathBuf,
}

/// Uma mensagem para o agente.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Request<'a> {
    pub prompt: &'a str,
    pub mode: PermissionMode,
    /// Sessão a continuar (o `session_id` do último [`AgentEvent::Init`]).
    pub session_id: Option<&'a str>,
    /// Continua de uma cópia da sessão, sem gravar nela (o `/btw`, com o
    /// agente ainda respondendo na sessão). Só o Claude usa: o terra só
    /// manda nele.
    pub fork: bool,
    /// Modelo escolhido na Config (um [`ModelOption::id`]); `None` usa o
    /// padrão do provedor.
    pub model: Option<&'a str>,
    /// Conta escolhida na Config (um [`AccountOption::id`]); `None` usa a
    /// conta padrão do provedor.
    pub account: Option<&'a str>,
    /// Nível de esforço (um dos [`ModelInfo::efforts`]); `None` usa o padrão.
    pub effort: Option<&'a str>,
    /// Modelo dos sub agentes, escolhido na Config (um [`ModelInfo::id`]);
    /// `None` deixa o agente decidir.
    pub subagent_model: Option<&'a str>,
    /// O que as extensões ativas no workspace acrescentam ao agente.
    pub extensions: &'a Contribution,
    /// Ferramentas liberadas só nesta mensagem: os `allow` dos
    /// [`AgentEvent::Blocked`] que o usuário permitiu.
    pub allowed_tools: &'a [String],
    /// Texto somado ao prompt de sistema (ex.: os sub agentes para delegar);
    /// o provedor que não tem como recebê-lo o ignora.
    pub system_prompt: Option<&'a str>,
}

/// Uma conta do provedor que pode ser escolhida na Config.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountOption {
    /// O que fica salvo e vai no [`Request`]; `None` é a conta padrão.
    pub id: Option<String>,
    /// O que aparece na tela (ex.: `Trabalho · eu@empresa.com (Empresa)`).
    pub label: String,
}

/// Um modelo que o provedor oferece na Config.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelOption {
    /// O que vai para o provedor (ex.: `opus`).
    pub id: String,
    /// O que aparece na tela (ex.: `Opus`).
    pub label: String,
}

/// Um comando que o agente informa (ex.: `/model`). A função de cada um é
/// uma interface do terra; o agente só diz quais existem.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandInfo {
    /// Sem a `/` (ex.: `model`).
    pub name: String,
    pub description: String,
    /// É uma skill (ou um comando do usuário ou de plugin), não um comando
    /// embutido: escolhida na `/`, vira um badge no input, como o `@`.
    pub skill: bool,
}

/// Um modelo que o agente informa, com o que ele aceita.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelInfo {
    /// O que vai para o provedor (ex.: `opus`).
    pub id: String,
    /// Nome para a tela (ex.: `Opus 5.5`).
    pub label: String,
    pub description: String,
    /// O modelo de fato (ex.: `claude-opus-5-5`), quando o id é um apelido.
    pub resolved: Option<String>,
    /// Níveis de esforço aceitos, do menor para o maior (vazio: não tem).
    pub efforts: Vec<String>,
}

/// Comandos e modelos do agente, carregados uma vez por conta.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Catalog {
    pub commands: Vec<CommandInfo>,
    pub models: Vec<ModelInfo>,
    /// O modelo que o provedor usa quando nenhum é escolhido.
    pub default_model: Option<String>,
}

/// Uma janela de limite de uso (ex.: as 5 horas da sessão).
#[derive(Debug, Clone, PartialEq)]
pub struct UsageWindow {
    /// O que aparece na tela (ex.: `Sessão (5 h)`).
    pub label: String,
    /// Quanto da janela já foi usado, de 0 a 100.
    pub percent: f64,
    /// Quando a janela zera (segundos Unix); `None` quando o provedor não diz.
    pub resets_at: Option<i64>,
    /// O que mostrar no lugar de quando zera (ex.: o valor que resta do
    /// crédito extra).
    pub detail: Option<String>,
    /// É a janela da sessão (as 5 horas), a da barra de consumo do chat.
    pub session: bool,
}

/// O consumo da conta no provedor (aba Consumo).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Usage {
    /// Plano da conta (ex.: `Max`), quando o provedor informa.
    pub plan: Option<String>,
    pub windows: Vec<UsageWindow>,
}

impl Usage {
    /// A janela da sessão (as 5 horas), quando o plano tem.
    pub fn session(&self) -> Option<&UsageWindow> {
        self.windows.iter().find(|w| w.session)
    }
}

/// Os tokens gastos numa hora de um dia.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct HourTokens {
    /// Entrada e saída.
    pub tokens: u64,
    /// Criação e leitura de cache.
    pub cache: u64,
}

/// Os tokens gastos num dia (aba Consumo, gráfico por dia e por hora).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DailyTokens {
    /// O dia, no fuso local.
    pub date: jiff::civil::Date,
    /// Entrada e saída.
    pub tokens: u64,
    /// Criação e leitura de cache.
    pub cache: u64,
    /// Cada hora do dia (0 a 23), no fuso local.
    pub hours: [HourTokens; 24],
}

impl DailyTokens {
    /// Um dia sem consumo.
    pub fn empty(date: jiff::civil::Date) -> Self {
        Self {
            date,
            tokens: 0,
            cache: 0,
            hours: [HourTokens::default(); 24],
        }
    }
}

/// Os tokens gastos com um modelo num período.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ModelTokens {
    /// O id que o provedor informa (ex.: `claude-opus-5-5`).
    pub model: String,
    /// Entrada e saída.
    pub tokens: u64,
    /// Criação e leitura de cache.
    pub cache: u64,
}

impl ModelTokens {
    /// Soma um gasto ao modelo `model` da lista (que entra se for novo).
    pub fn add(list: &mut Vec<ModelTokens>, model: &str, tokens: u64, cache: u64) {
        let index = list
            .iter()
            .position(|m| m.model == model)
            .unwrap_or_else(|| {
                list.push(ModelTokens {
                    model: model.to_string(),
                    ..Default::default()
                });
                list.len() - 1
            });
        list[index].tokens += tokens;
        list[index].cache += cache;
    }
}

/// Os tokens dos últimos dias (aba Consumo e `terra usage`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TokenReport {
    /// Cada dia, o mais antigo primeiro; dias sem uso vêm com 0.
    pub days: Vec<DailyTokens>,
    /// O total do período por modelo.
    pub models: Vec<ModelTokens>,
    /// O mesmo, só do que foi gasto na pasta do workspace (e nas de dentro).
    pub workspace: Vec<ModelTokens>,
}

/// As configurações com que a interface original do provedor abre.
#[derive(Debug, Default, Clone, Copy)]
pub struct Interactive<'a> {
    pub account: Option<&'a str>,
    pub model: Option<&'a str>,
    pub effort: Option<&'a str>,
    /// Modelo dos sub agentes (ver [`Request::subagent_model`]).
    pub subagent_model: Option<&'a str>,
    pub mode: Option<PermissionMode>,
    /// O que as extensões ativas no workspace acrescentam ao agente.
    pub extensions: Option<&'a Contribution>,
    /// Sessão a continuar (a do chat), para a interface abrir nela.
    pub session_id: Option<&'a str>,
    /// Comando a rodar ao abrir (ex.: `/hooks`).
    pub command: Option<&'a str>,
}

/// Onde um comando da `/` roda quando o terra não tem interface para ele.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommandRoute {
    /// Vai para o agente, que responde no chat.
    Agent,
    /// Só existe na interface original do provedor: ela abre, fora da tela
    /// do terra, na sessão do chat e com o comando.
    Original,
    /// O terra não roda (ex.: pagamento e plano).
    Blocked,
}

/// Um provedor de agente para o chat.
pub trait ChatAdapter {
    /// Nome no botão do título do input (ex.: "Claude").
    fn name(&self) -> &str;

    /// O que fica salvo na Config para escolher este provedor (ex.:
    /// `claude`). Por padrão, o nome.
    fn id(&self) -> &str {
        self.name()
    }

    /// `false` quando o provedor não está instalado ou configurado; o chat
    /// fica Desconectado.
    fn is_available(&self) -> bool;

    /// O que mostrar quando o provedor não está disponível.
    fn unavailable_hint(&self) -> String {
        format!("{} não está disponível.", self.name())
    }

    /// Modo padrão configurado no provedor para o diretório `cwd` e a conta
    /// `account`, para o chat começar em sincronia com ele.
    fn configured_mode(&self, _cwd: &Path, _account: Option<&str>) -> Option<PermissionMode> {
        None
    }

    /// Contas que podem ser escolhidas na Config, a padrão primeiro. Vazio
    /// quando o provedor não tem contas.
    fn accounts(&self) -> Vec<AccountOption> {
        self.login_strategy()
            .map(|login| login.accounts())
            .unwrap_or_default()
    }

    /// Como está o login da conta `account`; sem o provedor instalado, ela
    /// fica desconectada. Pode demorar: chamar fora da thread da tela.
    fn account_status(&self, account: Option<&str>) -> AccountStatus {
        if !self.is_available() {
            return AccountState::Disconnected.into();
        }
        self.login_strategy()
            .map_or_else(|| AccountState::Ok.into(), |login| login.status(account))
    }

    /// A conta salva `account` como ela deve ficar: uma conta que é só
    /// outro nome da Default vira `None`. O padrão a deixa como está.
    fn normalize_account(&self, account: Option<String>) -> Option<String> {
        account
    }

    /// As skills instaladas no provedor para `cwd` e a conta `account`,
    /// para a Config mostrar. Vazio quando ele não tem skills.
    fn skills(&self, _cwd: &Path, _account: Option<&str>) -> Vec<ProviderSkill> {
        Vec::new()
    }

    /// Onde roda o comando `name` (sem a `/`) que o terra não implementa.
    fn command_route(&self, _name: &str) -> CommandRoute {
        CommandRoute::Agent
    }

    /// Modelos que podem ser escolhidos na Config, além do padrão.
    fn models(&self) -> Vec<ModelOption> {
        Vec::new()
    }

    /// Nome do modelo para a tela (ex.: `claude-opus-5-5` → `Opus - 5.5`).
    fn model_label(&self, id: &str) -> String {
        id.to_string()
    }

    /// O id do modelo `id` com o esforço `effort`, no provedor em que o nível
    /// faz parte do id (ex.: `gemini-3.8-flash-low`). `None` nos outros.
    fn model_with_effort(&self, _id: &str, _effort: &str) -> Option<String> {
        None
    }

    /// Começa a carregar, em segundo plano, os comandos e modelos do agente
    /// para a conta `account`. `None` quando o provedor não informa nada.
    fn load_catalog(&self, _account: Option<&str>) -> Option<Receiver<Result<Catalog, String>>> {
        None
    }

    /// Como o provedor entra nas contas dele: os métodos de conta e login
    /// daqui usam a estratégia. `None` quando ele não tem login nem contas.
    fn login_strategy(&self) -> Option<Box<dyn LoginStrategy + '_>> {
        None
    }

    /// O comando que entra de novo na conta `account` (ex.: quando o token
    /// foi revogado). Ele é interativo: o terra sai da tela enquanto ele roda.
    /// `None` quando o provedor não tem login.
    fn login(&self, account: Option<&str>) -> Option<LoginCommand> {
        self.login_strategy()?.login(account)
    }

    /// O comando que adiciona uma conta nova ao provedor (o `/new-login`):
    /// como o [`login`](Self::login), interativo e fora da tela, mas num
    /// lugar novo, sem mexer nas contas que já existem. Depois dele, a conta
    /// aparece em [`accounts`](Self::accounts). `None` quando o provedor só
    /// tem uma conta.
    fn new_login(&self) -> Option<LoginCommand> {
        self.login_strategy()?.new_login()
    }

    /// Trechos, em minúsculas, das mensagens de erro do provedor que pedem
    /// um novo login (ex.: `"log in again"`). O chat então sugere o `/login`.
    /// Vazio: o chat nunca sugere.
    fn login_error_words(&self) -> &[&str] {
        self.login_strategy()
            .map(|login| login.error_words())
            .unwrap_or_default()
    }

    /// Como entrar na conta quando o provedor não tem login pelo terra
    /// ([`login`](Self::login) é `None`): o texto que o `/login` mostra.
    fn login_help(&self) -> Option<String> {
        self.login_strategy()?.help()
    }

    /// O comando que abre a interface original do provedor (ex.: o `claude`
    /// interativo) em `cwd`, com a conta, o modelo, o esforço e o modo
    /// escolhidos (`None` fica com o do provedor). O terra sai da tela
    /// enquanto ele roda. `None` quando o provedor não tem uma.
    fn interactive(&self, _cwd: &Path, _options: Interactive<'_>) -> Option<Command> {
        None
    }

    /// Começa uma resposta. No [`PermissionMode::Yolo`], o adapter deve
    /// aprovar tudo o que o agente pedir.
    fn start(&self, request: Request<'_>) -> Result<Box<dyn Session>, String>;
}

/// Uma resposta em andamento. Soltar (drop) interrompe a resposta.
pub trait Session {
    /// Eventos que chegaram desde a última chamada, sem esperar. A resposta
    /// termina com [`AgentEvent::Done`] ou [`AgentEvent::Failed`].
    fn poll(&mut self) -> Vec<AgentEvent>;

    /// Responde a um [`AgentEvent::PermissionRequest`]: `allow` aprova o uso
    /// da ferramenta, senão ele é negado.
    fn respond(&mut self, _id: &str, _allow: bool) {}

    /// Responde a um [`AgentEvent::Question`]: a pergunta e a resposta de
    /// cada uma, na ordem.
    fn answer(&mut self, _id: &str, _answers: &[(String, String)]) {}
}

/// O processo de `bin` (o provedor `harness` no lançador, ex.: `claude`),
/// iniciado pelos lançadores das extensões ativas
/// ([`Contribution::launch_line`]); sem lançadores, `direct(bin)`. `fresh`:
/// a conversa é nova (não continua uma sessão).
pub fn launch(
    bin: &Path,
    harness: &str,
    extensions: &Contribution,
    fresh: bool,
    direct: fn(&Path) -> Command,
) -> Command {
    let mut extensions = extensions.clone();
    let workstream = extensions.workstream(harness);
    let env = extensions.env.clone();
    extensions.launchers.retain_mut(|launcher| {
        if launcher.create.is_empty() {
            return true;
        }
        let key = (launcher.program.clone(), workstream.clone());
        let known = CREATED
            .lock()
            .unwrap()
            .iter()
            .find(|(k, _)| *k == key)
            .map(|(_, p)| p.clone());
        if let Some(project) = known {
            if let Some(project) = project {
                launcher.args.splice(1..1, project);
            }
            return true;
        }
        let mut args = launcher.create_line(&bin.to_string_lossy(), harness, &workstream);
        let (mut timed_out, error) = run_create(&launcher.program, &args, &env);
        // Numa pasta sem projeto gravado, o `ai-memory run` sem terminal não
        // escolhe o projeto, nem com uma opção só: o terra a escolhe, e o
        // `ai-memory` a grava para a pasta. O `create` roda na pasta do
        // terra, a mesma do agente.
        let folder = std::env::current_dir().unwrap_or_default();
        let project = chosen_project(&error, &folder);
        if let Some(project) = &project {
            args.splice(1..1, project.clone());
            launcher.args.splice(1..1, project.clone());
            timed_out = run_create(&launcher.program, &args, &env).0;
        }
        // Encerrado por tempo, pode não ter criado o workstream, e o
        // `--workstream` só seleciona um que existe.
        let created =
            !timed_out || has_workstream(&launcher.program, &workstream, project.as_ref(), &env);
        if created {
            CREATED.lock().unwrap().push((key, project));
        }
        created
    });
    let line = extensions.launch_line(&bin.to_string_lossy(), harness, fresh);
    match line.split_first() {
        Some((program, args)) if !extensions.launchers.is_empty() => {
            let mut cmd = Command::new(program);
            cmd.args(args);
            cmd
        }
        _ => direct(bin),
    }
}

/// Roda o `create` de um lançador, fora do console do terra (veja
/// [`own_group`]). Devolve se ele foi encerrado por tempo e o que escreveu
/// no stderr.
fn run_create(program: &str, args: &[String], env: &[(String, String)]) -> (bool, String) {
    let mut create = Command::new(program);
    own_group(&mut create);
    let child = create
        .args(args)
        .envs(env.iter().map(|(k, v)| (k, v)))
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::piped())
        .spawn();
    let Ok(mut child) = child else {
        return (false, String::new());
    };
    let Some(mut stderr) = child.stderr.take() else {
        return (wait_or_kill(&mut child, CREATE_TIMEOUT), String::new());
    };
    // Lê em outra thread: com o pipe cheio, o processo não sairia.
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let mut text = String::new();
        let _ = stderr.read_to_string(&mut text);
        let _ = tx.send(text);
    });
    let timed_out = wait_or_kill(&mut child, CREATE_TIMEOUT);
    let text = rx.recv_timeout(Duration::from_secs(1)).unwrap_or_default();
    (timed_out, text)
}

/// As opções (id, nome) do erro `project name is ambiguous` do `ai-memory
/// run`, que as lista numa linha: `Authorized choices: <id> (<nome>), <id>
/// (<nome>)`. Vazio em outro erro.
fn project_choices(error: &str) -> Vec<(String, String)> {
    if !error.contains("project name is ambiguous") {
        return Vec::new();
    }
    let Some((_, rest)) = error.split_once("Authorized choices:") else {
        return Vec::new();
    };
    let line = rest.trim_start().lines().next().unwrap_or_default();
    line.split(", ")
        .filter_map(|choice| {
            let (id, name) = choice.trim().split_once(' ')?;
            let name = name.trim().strip_prefix('(')?.strip_suffix(')')?;
            let is_id = id.len() >= 8 && id.chars().all(|c| c.is_ascii_hexdigit() || c == '-');
            is_id.then(|| (id.to_string(), name.to_string()))
        })
        .collect()
}

/// O projeto do erro `project 'x' is ambiguous in workspace ...: it is the
/// name of project 'x' and the legacy key of project 'dono-x'` do `ai-memory`
/// 3.1: dois projetos atendem por `x`, o nome da pasta. Devolve o `dono-x`,
/// o único que o `--project` alcança: o nome `x` sempre dá o mesmo erro, e o
/// `ai-memory run` 3.1 não aceita o id.
fn same_name_project(error: &str) -> Option<&str> {
    if !error.contains("is ambiguous in workspace") {
        return None;
    }
    let (_, rest) = error.split_once("legacy key of project '")?;
    let (name, _) = rest.split_once('\'')?;
    (!name.is_empty()).then_some(name)
}

/// A opção do `ai-memory` (`--project` ou `--project-id`, com o valor) para
/// o projeto que o terra escolhe quando o nome da pasta é ambíguo.
type ProjectArgs = [String; 2];

/// O projeto que o terra escolhe quando o `ai-memory run` falhou porque o
/// nome é ambíguo: o de [`same_name_project`] ou, em `project name is
/// ambiguous`, a opção, se há uma só; com várias, a que tem o nome da pasta
/// `folder`. Sem nenhuma, `None`: o erro chega ao usuário
/// ([`explain_failure`]).
fn chosen_project(error: &str, folder: &Path) -> Option<ProjectArgs> {
    if let Some(name) = same_name_project(error) {
        return Some(["--project".to_string(), name.to_string()]);
    }
    let by_id = |id: String| ["--project-id".to_string(), id];
    let choices = project_choices(error);
    if let [(id, _)] = choices.as_slice() {
        return Some(by_id(id.clone()));
    }
    let folder = folder.file_name()?.to_string_lossy().to_lowercase();
    let mut named = choices
        .into_iter()
        .filter(|(_, name)| name.to_lowercase() == folder);
    match (named.next(), named.next()) {
        (Some((id, _)), None) => Some(by_id(id)),
        _ => None,
    }
}

/// A mensagem do Chat quando o agente não iniciou porque o `ai-memory` não
/// sabe qual projeto usar na pasta: as opções e o comando que grava a
/// escolha. `None` em outro erro.
pub fn explain_failure(stderr: &str, harness: &str, workstream: &str) -> Option<String> {
    let choices = project_choices(stderr);
    let (first, _) = choices.first()?;
    let list: Vec<String> = choices
        .iter()
        .map(|(id, name)| format!("{id} ({name})"))
        .collect();
    Some(format!(
        "O ai-memory não sabe qual projeto usar nesta pasta. Opções: {}. Escolha uma \
         rodando nesta pasta `ai-memory run --no-autowire --project-id {first} --workstream \
         {workstream} --or-new {harness} --version`, com o id escolhido no lugar de {first}, \
         e envie a mensagem de novo.",
        list.join(", ")
    ))
}

/// Os workstreams (lançador, nome) que [`launch`] já criou nesta execução:
/// o `create` roda na thread da tela e, no Windows, leva ~0,7 s, então só
/// roda na primeira mensagem de cada um.
/// Com o projeto que o terra escolheu para o `ai-memory`, se escolheu.
static CREATED: Mutex<Vec<((String, String), Option<ProjectArgs>)>> = Mutex::new(Vec::new());

/// O quanto [`launch`], que roda na thread da tela, espera cada chamada ao
/// lançador.
const CREATE_TIMEOUT: Duration = Duration::from_secs(5);

/// Se o `ai-memory workstreams` lista `name` no projeto `project` (`None` é o
/// da pasta); falha ou demora contam como não.
fn has_workstream(
    program: &str,
    name: &str,
    project: Option<&ProjectArgs>,
    env: &[(String, String)],
) -> bool {
    let mut list = Command::new(program);
    own_group(&mut list);
    let child = list
        // 100 é o máximo do `--limit`.
        .args(["workstreams", "--json", "--limit", "100"])
        .args(project.into_iter().flatten())
        .envs(env.iter().map(|(k, v)| (k, v)))
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::null())
        .spawn();
    let Ok(mut child) = child else {
        return false;
    };
    let Some(mut stdout) = child.stdout.take() else {
        return false;
    };
    // Lê em outra thread: com o pipe cheio, o processo não sairia.
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let mut text = String::new();
        let _ = stdout.read_to_string(&mut text);
        let _ = tx.send(text);
    });
    let timed_out = wait_or_kill(&mut child, CREATE_TIMEOUT);
    let text = rx.recv_timeout(Duration::from_secs(1)).unwrap_or_default();
    !timed_out && text.contains(&format!("\"name\": \"{name}\""))
}

/// Espera o processo sair por até `limit`; depois disso, encerra a árvore e
/// devolve `true`.
fn wait_or_kill(child: &mut std::process::Child, limit: Duration) -> bool {
    let start = Instant::now();
    while matches!(child.try_wait(), Ok(None)) {
        if start.elapsed() >= limit {
            kill_tree(child);
            return true;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    false
}

/// Põe o processo num grupo próprio, para [`kill_tree`] encerrar também o
/// que ele abre (ex.: o `rtk` abre o `ai-memory`, que abre o `claude`).
#[cfg(unix)]
pub fn own_group(cmd: &mut Command) {
    use std::os::unix::process::CommandExt;
    cmd.process_group(0);
}

#[cfg(windows)]
pub fn own_group(cmd: &mut Command) {
    use std::os::windows::process::CommandExt;
    const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    // Console próprio e oculto: sem isso o agente (e o menu de saída do
    // `ai-memory`) usa o console do terra e quebra o modo raw dele.
    cmd.creation_flags(CREATE_NEW_PROCESS_GROUP | CREATE_NO_WINDOW);
}

/// Encerra o processo e os que ele abriu: matar só o primeiro de uma cadeia
/// de lançadores deixaria o agente rodando, e o `ai-memory` segurando o
/// workstream.
pub fn kill_tree(child: &mut std::process::Child) {
    let pid = child.id().to_string();
    // O `--` é obrigatório: sem ele o `kill` do procps-ng lê `-<pid>` como
    // opção e manda o sinal para outro alvo (`-1xxxx` vira `kill(-1)`, que
    // mata todos os processos do usuário e derruba a sessão gráfica).
    #[cfg(unix)]
    let tree = Command::new("kill")
        .args(["-KILL", "--", &format!("-{pid}")])
        .stderr(std::process::Stdio::null())
        .status();
    #[cfg(windows)]
    let tree = Command::new("taskkill")
        .args(["/PID", &pid, "/T", "/F"])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status();
    let _ = tree;
    let _ = child.kill();
    let _ = child.wait();
}

#[cfg(test)]
mod project_tests {
    use super::*;

    const ONE: &str = "Error: opening managed workstream; the agent was not started\n\
        Caused by:\n    project name is ambiguous; rerun with --project-id <id>. \
        Authorized choices: 01a1f94b-b13c-7fb1-a307-d3654cb0b137 (Administrator)\n";

    const TWO: &str = "Error: opening managed workstream; the agent was not started\n\
        Caused by:\n    project name is ambiguous; rerun with --project-id <id>. \
        Authorized choices: 01a1f94b-b13c-7fb1-a307-d3654cb0b137 (Administrator), \
        01a27228-0000-7000-8000-000000000000 (projetor)\n";

    const SAME_NAME: &str = "Error: opening managed workstream; the agent was not started\n\
        Caused by:\n    POST /workstream/runs: server returned 400 Bad Request: \
        {\"error\":\"project 'kaizen' is ambiguous in workspace 'the resolved workspace': \
        it is the name of project 'kaizen' and the legacy key of project 'dono-kaizen'\"}\n";

    fn args(option: &str, value: &str) -> ProjectArgs {
        [option.to_string(), value.to_string()]
    }

    #[test]
    fn with_two_projects_of_the_same_name_the_one_with_the_full_name_is_chosen() {
        assert_eq!(
            chosen_project(SAME_NAME, Path::new("C:/projetos/kaizen")),
            Some(args("--project", "dono-kaizen"))
        );
    }

    #[test]
    fn an_ambiguous_project_with_one_choice_is_chosen() {
        assert_eq!(
            chosen_project(ONE, Path::new("qualquer")),
            Some(args("--project-id", "01a1f94b-b13c-7fb1-a307-d3654cb0b137"))
        );
    }

    #[test]
    fn with_several_choices_the_one_named_as_the_folder_is_chosen() {
        assert_eq!(
            chosen_project(TWO, Path::new("C:/Users/Administrator/Desktop/projetor")),
            Some(args("--project-id", "01a27228-0000-7000-8000-000000000000"))
        );
    }

    #[test]
    fn with_several_choices_and_none_named_as_the_folder_the_chat_explains() {
        assert_eq!(chosen_project(TWO, Path::new("C:/outra")), None);
        let message = explain_failure(TWO, "opencode", "terra-opencode").unwrap();
        assert!(message.contains("01a27228-0000-7000-8000-000000000000 (projetor)"));
        assert!(message.contains("--workstream terra-opencode --or-new opencode"));
    }
}

#[cfg(test)]
mod create_tests {
    use super::*;
    use crate::extension::Launcher;

    #[test]
    fn the_workstream_is_created_only_on_the_first_message() {
        // Um `create` que demora ~1 s.
        let (program, create) = if cfg!(windows) {
            ("ping", vec!["-n", "2", "127.0.0.1"])
        } else {
            ("sleep", vec!["1"])
        };
        let extensions = Contribution {
            launchers: vec![Launcher {
                program: program.to_string(),
                create: create.into_iter().map(str::to_string).collect(),
                ..Launcher::default()
            }],
            scope: Some("create-uma-vez".to_string()),
            ..Contribution::default()
        };
        let send = || {
            let start = Instant::now();
            launch(Path::new("agente"), "claude", &extensions, false, |bin| {
                Command::new(bin)
            });
            start.elapsed()
        };
        assert!(send() >= Duration::from_millis(500));
        assert!(send() < Duration::from_millis(500));
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use crate::extension::Launcher;

    #[test]
    fn a_create_that_never_ends_does_not_block_launch() {
        let extensions = Contribution {
            launchers: vec![Launcher {
                program: "sleep".to_string(),
                args: vec![Launcher::HARNESS.to_string()],
                create: vec!["60".to_string()],
                ..Launcher::default()
            }],
            ..Contribution::default()
        };
        let start = Instant::now();
        let cmd = launch(Path::new("true"), "claude", &extensions, true, |bin| {
            Command::new(bin)
        });
        assert!(start.elapsed() < CREATE_TIMEOUT * 2);
        // `sleep workstreams` falha: sem workstream, o agente vai direto.
        assert_eq!(cmd.get_program(), "true");
    }
}
