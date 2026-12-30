//! O OpenCode CLI (`opencode`) como agente: [`OpenCodeAdapter`] adapta o CLI
//! ao contrato [`ChatAdapter`] do chat.
//!
//! Cada mensagem roda `opencode run --format json`; a partir da segunda, com
//! `-s <sessão>` para manter a conversa. O prompt vai pela entrada, que é
//! fechada em seguida (é o fim da entrada que manda o OpenCode responder).
//! Uma thread lê a saída (um JSON por linha) e a transforma em
//! [`AgentEvent`]s.
//!
//! O que o `run` não tem, e por isso fica de fora:
//! - pedidos de permissão: o `--format json` não os expõe. O OpenCode segue a
//!   permissão da configuração dele; no Yolo, o terra passa `--auto`;
//! - contas por pasta: o OpenCode guarda as credenciais por provider, e o
//!   login (`opencode auth login`) é interativo no terminal dele. O `/login`
//!   só mostra como entrar;
//! - hooks e MCP das extensões: são do Claude Code. As variáveis de ambiente
//!   das extensões entram, como nos outros provedores;
//! - prompt de sistema por processo: o `run` não tem flag para isso. A
//!   instrução dos sub agentes (`terra send`) vai na frente da primeira
//!   mensagem da conversa (veja [`with_system_prompt`]);
//! - os comandos da `/`: os do OpenCode não são listados no catálogo, e os
//!   que o terra não implementa vão para o agente.

mod catalog;
mod daily;
mod stream;

use std::env;
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::thread;

use self::stream::StreamParser;
use crate::agent::{
    AgentEvent, Catalog, ChatAdapter, Interactive, LoginStrategy, PermissionMode, Request, Session,
    TokenReport, explain_failure, kill_tree, launch, own_group,
};
use crate::extension::Contribution;

const NOT_FOUND: &str = "OpenCode CLI não encontrado no PATH. Instale em https://opencode.ai";

/// Desliga as skills do Claude Code (`~/.claude/skills`) no OpenCode: a lista
/// delas ia no prompt de cada chamada ao modelo (~3k tokens) e elas são do
/// Claude. As skills do próprio OpenCode continuam.
const NO_CLAUDE_SKILLS: (&str, &str) = ("OPENCODE_DISABLE_CLAUDE_CODE_SKILLS", "1");

/// O OpenCode CLI do `PATH` como provedor do chat.
pub struct OpenCodeAdapter {
    /// Executável; `None` quando não está instalado.
    bin: Option<PathBuf>,
}

impl OpenCodeAdapter {
    /// Procura o `opencode` no `PATH`.
    pub fn detect() -> Self {
        Self {
            bin: find_opencode(),
        }
    }
}

/// O login do OpenCode é interativo no terminal dele; o `/login` só orienta.
struct OpenCodeLogin;

impl LoginStrategy for OpenCodeLogin {
    /// Os avisos de credencial do OpenCode.
    fn error_words(&self) -> &'static [&'static str] {
        &["not authenticated", "unauthorized", "authentication"]
    }

    fn help(&self) -> Option<String> {
        Some(
            "O OpenCode não tem login pelo terra: rode `opencode auth login` no terminal e abra \
             o terra de novo."
                .to_string(),
        )
    }
}

impl ChatAdapter for OpenCodeAdapter {
    fn name(&self) -> &str {
        NAME
    }

    fn id(&self) -> &str {
        "opencode"
    }

    fn is_available(&self) -> bool {
        self.bin.is_some()
    }

    fn unavailable_hint(&self) -> String {
        NOT_FOUND.to_string()
    }

    fn login_strategy(&self) -> Option<Box<dyn LoginStrategy + '_>> {
        Some(Box::new(OpenCodeLogin))
    }

    /// O `opencode` interativo, na sessão do chat e com o modelo escolhido.
    /// No Yolo, `--auto`: fora da tela, o terra não aprova nada.
    fn interactive(&self, cwd: &Path, options: Interactive<'_>) -> Option<Command> {
        let bin = self.bin.as_ref()?;
        let mut cmd = match options.extensions {
            Some(extensions) => launch(
                bin,
                HARNESS,
                &without_headroom(extensions),
                options.session_id.is_none(),
                command,
            ),
            None => command(bin),
        };
        cmd.current_dir(cwd);
        cmd.env(NO_CLAUDE_SKILLS.0, NO_CLAUDE_SKILLS.1);
        if let Some(model) = options.model {
            cmd.args(["-m", model]);
        }
        if options.mode == Some(PermissionMode::Yolo) {
            cmd.arg("--auto");
        }
        if let Some(extensions) = options.extensions {
            cmd.envs(extensions.env.iter().map(|(k, v)| (k, v)));
        }
        if let Some(session) = options.session_id {
            cmd.args(["-s", session]);
        }
        Some(cmd)
    }

    /// Os modelos do `opencode models`, sem chamar o modelo.
    fn load_catalog(&self, _account: Option<&str>) -> Option<Receiver<Result<Catalog, String>>> {
        Some(catalog::load(self.bin.clone()?))
    }

    /// Os tokens por dia do banco do OpenCode.
    fn load_daily(
        &self,
        _account: Option<&str>,
        days: usize,
        workspace: &Path,
    ) -> Option<Receiver<Result<TokenReport, String>>> {
        Some(daily::load(
            daily::default_file()?,
            days,
            workspace.to_path_buf(),
        ))
    }

    /// O nome do modelo como o `opencode models` o informa.
    fn model_label(&self, id: &str) -> String {
        display_model(id)
    }

    fn start(&self, request: Request<'_>) -> Result<Box<dyn Session>, String> {
        let bin = self.bin.as_ref().ok_or(NOT_FOUND)?;
        Ok(Box::new(Run::start(bin, request)?))
    }
}

/// Argumentos do `opencode run` para uma mensagem. O prompt vai pela entrada.
/// No Yolo, `--auto` aprova o que o OpenCode pediria. Numa conversa nova, o
/// `--title` dá o título, sem a chamada extra ao modelo que o OpenCode faria
/// para gerá-lo (o OpenCode 2 não aceita o `--title` sem valor).
fn cli_args<'a>(
    mode: PermissionMode,
    session: Option<&'a str>,
    model: Option<&'a str>,
    title: Option<&'a str>,
) -> Vec<&'a str> {
    let mut args = vec!["run", "--format", "json"];
    if mode == PermissionMode::Yolo {
        args.push("--auto");
    }
    if let Some(model) = model {
        args.extend(["-m", model]);
    }
    if let Some(id) = session {
        args.extend(["-s", id]);
    }
    if let Some(title) = title {
        args.extend(["--title", title]);
    }
    args
}

/// Um id de sessão no formato do OpenCode (`ses_` + 12 hex do tempo
/// decrescente + 14 base62), para a conversa nova já nascer com ele: o
/// `-s` cria a sessão que não existe, e é por ele que o `ai-memory run`
/// liga o chat ao workstream. Sem o `-s`, o OpenCode 2 roda no serviço em
/// segundo plano e o `ai-memory` nunca fica sabendo o id.
fn new_session_id() -> String {
    const BASE62: &[u8] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";
    let ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64;
    // decrescente, como o OpenCode: a mais nova vem primeiro na lista
    let time = !(ms << 12) & 0xffff_ffff_ffff;
    let mut bytes = [0u8; 14];
    let _ = getrandom::fill(&mut bytes);
    let random: String = bytes
        .iter()
        .map(|b| BASE62[*b as usize % 62] as char)
        .collect();
    format!("ses_{time:012x}{random}")
}

/// O `opencode` de uma execução despachada (`None` sem ele no `PATH`), sem
/// as skills do Claude Code.
pub fn run_command() -> Option<Command> {
    let mut cmd = command(&find_opencode()?);
    cmd.env(NO_CLAUDE_SKILLS.0, NO_CLAUDE_SKILLS.1);
    Some(cmd)
}

/// Os argumentos do `opencode` de uma execução despachada: o `--auto` (sem
/// ninguém para aprovar), o modelo e o título. O prompt vai pela entrada, que
/// o hub fecha em seguida.
pub fn run_args(model: Option<&str>, title: &str) -> Vec<String> {
    cli_args(PermissionMode::Yolo, None, model, Some(title))
        .into_iter()
        .map(str::to_string)
        .collect()
}

/// O título de uma conversa nova: a primeira linha do prompt, até 50
/// caracteres.
fn title(prompt: &str) -> String {
    let line = prompt.trim().lines().next().unwrap_or_default().trim();
    let title: String = line.chars().take(50).collect();
    if title.is_empty() {
        "terra".to_string()
    } else {
        title
    }
}

/// Segue a saída de uma execução despachada (ver [`crate::agent::follow`]).
/// O `run` não tem um evento final: o fim é o `step_finish` que não pede
/// ferramentas.
pub fn follow(path: &Path) -> Box<dyn Session> {
    let mut parser = StreamParser::new(None);
    crate::agent::follow(path, "\"reason\":\"stop\"", move |line| parser.parse(line))
}

/// As extensões sem o lançador do Headroom. O `headroom wrap opencode` troca o
/// provider do OpenCode pelo proxy dele, o que desliga o cache de prompt
/// (7.7k -> 11k tokens numa mensagem simples), registra um MCP a mais e
/// imprime um banner na saída do `--format json`.
fn without_headroom(extensions: &Contribution) -> Contribution {
    let mut extensions = extensions.clone();
    extensions.launchers.retain(|l| l.program != "headroom");
    extensions
}

/// Põe `system` na frente do prompt só na primeira mensagem da conversa
/// (`first`); nas seguintes o OpenCode já o tem no histórico.
fn with_system_prompt(prompt: &str, system: Option<&str>, first: bool) -> String {
    match system {
        Some(system) if first => format!("{system}\n\n{prompt}"),
        _ => prompt.to_string(),
    }
}

/// Procura o executável do OpenCode no `PATH`.
fn find_opencode() -> Option<PathBuf> {
    let names: &[&str] = if cfg!(windows) {
        &["opencode.exe", "opencode.cmd"]
    } else {
        &["opencode"]
    };
    env::split_paths(&env::var_os("PATH")?)
        .flat_map(|dir| names.iter().map(move |name| dir.join(name)))
        .find(|path| path.is_file())
}

/// O nome do provedor, como o adapter mostra.
pub const NAME: &str = "OpenCode";

/// O OpenCode no `ai-memory run`.
const HARNESS: &str = "opencode";

/// O processo do `opencode`. Instalado no npm no Windows, ele é um `.cmd`,
/// que precisa do `cmd.exe`.
fn command(bin: &Path) -> Command {
    if bin.extension().is_some_and(|ext| ext == "cmd") {
        let mut cmd = Command::new("cmd");
        cmd.arg("/C").arg(bin);
        cmd
    } else {
        Command::new(bin)
    }
}

/// Uma resposta do agente em andamento. Encerrar (drop) mata o processo.
struct Run {
    child: Child,
    events: Receiver<AgentEvent>,
}

impl Run {
    fn start(bin: &Path, request: Request<'_>) -> Result<Run, String> {
        // A conversa nova já sai com o id (veja [`new_session_id`]); com o
        // `-s`, o `ai-memory run` recusa o `--fresh`, então ela não é
        // `fresh` para o lançador.
        let new = request.session_id.is_none();
        let session = request
            .session_id
            .map_or_else(new_session_id, str::to_string);
        let mut cmd = launch(
            bin,
            HARNESS,
            &without_headroom(request.extensions),
            false,
            command,
        );
        let title = new.then(|| title(request.prompt));
        cmd.args(cli_args(
            request.mode,
            Some(&session),
            request.model,
            title.as_deref(),
        ));
        cmd.envs(request.extensions.env.iter().map(|(k, v)| (k, v)));
        cmd.env(NO_CLAUDE_SKILLS.0, NO_CLAUDE_SKILLS.1);
        // Num grupo próprio, para o fim do turno levar junto o que os
        // lançadores abrem.
        own_group(&mut cmd);
        let mut child = cmd
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|err| format!("não foi possível iniciar o opencode: {err}"))?;

        let stdin = child.stdin.take();
        let message = with_system_prompt(
            request.prompt,
            request.system_prompt,
            request.session_id.is_none(),
        );
        let model = request.model.map(str::to_string);

        let workstream = request.extensions.workstream(HARNESS);
        let mut stderr = child.stderr.take().expect("stderr configurado como pipe");
        let stderr = thread::spawn(move || {
            let mut text = String::new();
            let _ = stderr.read_to_string(&mut text);
            text
        });

        let stdout = child.stdout.take().expect("stdout configurado como pipe");
        let (tx, events) = mpsc::channel();
        thread::spawn(move || {
            // A entrada é fechada logo depois do prompt: é o fim dela que
            // manda o `opencode run` responder.
            if let Some(mut pipe) = stdin {
                let _ = writeln!(pipe, "{message}");
                let _ = pipe.flush();
            }
            let mut parser = StreamParser::new(model.as_deref());
            let mut done = false;
            for line in BufReader::new(stdout).lines().map_while(Result::ok) {
                for event in parser.parse(&line) {
                    if matches!(event, AgentEvent::Done { .. }) {
                        done = true;
                    }
                    if tx.send(event).is_err() {
                        return;
                    }
                }
                if done {
                    return;
                }
            }
            if !done {
                let stderr = stderr.join().unwrap_or_default();
                let message = explain_failure(&stderr, HARNESS, &workstream)
                    .or_else(|| last_lines(&stderr, 3))
                    .unwrap_or_else(|| "o opencode encerrou sem responder".to_string());
                let _ = tx.send(AgentEvent::Failed(message));
            }
        });

        Ok(Run { child, events })
    }
}

impl Session for Run {
    fn poll(&mut self) -> Vec<AgentEvent> {
        self.events.try_iter().collect()
    }
}

impl Drop for Run {
    fn drop(&mut self) {
        kill_tree(&mut self.child);
    }
}

fn last_lines(text: &str, n: usize) -> Option<String> {
    let lines: Vec<&str> = text
        .lines()
        .filter(|line| !line.trim().is_empty())
        .collect();
    (!lines.is_empty()).then(|| lines[lines.len().saturating_sub(n)..].join("\n"))
}

/// O id do modelo como o OpenCode o mostra (`provider/modelo`).
pub fn display_model(id: &str) -> String {
    id.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::extension::Launcher;

    #[test]
    fn opencode_does_not_run_behind_headroom() {
        let launcher = |program: &str| Launcher {
            program: program.to_string(),
            args: Vec::new(),
            fresh: Vec::new(),
            create: Vec::new(),
        };
        let extensions = Contribution {
            launchers: vec![launcher("rtk"), launcher("headroom")],
            ..Contribution::default()
        };
        let kept = without_headroom(&extensions).launchers;
        assert_eq!(kept, [launcher("rtk")]);
    }

    #[test]
    fn cli_args_run_json_and_resume_the_session() {
        let args = cli_args(
            PermissionMode::Plan,
            Some("ses_1"),
            Some("opencode/modelo"),
            None,
        );
        assert_eq!(
            args,
            [
                "run",
                "--format",
                "json",
                "-m",
                "opencode/modelo",
                "-s",
                "ses_1"
            ]
        );
        assert!(!args.contains(&"--auto"));

        let args = cli_args(PermissionMode::Yolo, None, None, Some("Oi"));
        assert_eq!(args, ["run", "--format", "json", "--auto", "--title", "Oi"]);

        let args = cli_args(PermissionMode::Plan, Some("ses_2"), None, Some("Oi"));
        assert_eq!(
            args,
            ["run", "--format", "json", "-s", "ses_2", "--title", "Oi"]
        );
    }

    #[test]
    fn a_new_chat_gets_an_opencode_session_id_up_front() {
        let id = new_session_id();
        assert!(id.starts_with("ses_"));
        assert_eq!(id.len(), 4 + 12 + 14);
        assert!(id[4..].chars().all(|c| c.is_ascii_alphanumeric()));
        assert_ne!(id, new_session_id());
    }

    #[test]
    fn title_is_the_first_line_of_the_prompt() {
        assert_eq!(
            title(
                "Corrija o login
Detalhes"
            ),
            "Corrija o login"
        );
    }

    #[test]
    fn opencode_runs_without_the_claude_code_skills() {
        let adapter = OpenCodeAdapter {
            bin: Some(PathBuf::from("opencode")),
        };
        let options = Interactive {
            account: None,
            model: None,
            effort: None,
            subagent_model: None,
            mode: None,
            extensions: None,
            session_id: None,
            command: None,
        };
        let cmd = adapter.interactive(Path::new("."), options).unwrap();
        let value = cmd
            .get_envs()
            .find(|(key, _)| *key == NO_CLAUDE_SKILLS.0)
            .and_then(|(_, value)| value);
        assert_eq!(value, Some(std::ffi::OsStr::new("1")));
    }

    #[test]
    fn the_system_prompt_goes_only_in_front_of_the_first_message() {
        assert_eq!(with_system_prompt("oi", Some("sub"), true), "sub\n\noi");
        assert_eq!(with_system_prompt("oi", Some("sub"), false), "oi");
        assert_eq!(with_system_prompt("oi", None, true), "oi");
    }

    #[test]
    fn adapter_without_opencode_is_unavailable() {
        let adapter = OpenCodeAdapter { bin: None };
        assert!(!adapter.is_available());
        assert_eq!(adapter.name(), "OpenCode");
        assert_eq!(adapter.id(), "opencode");
        let request = Request {
            prompt: "oi",
            mode: PermissionMode::Agente,
            session_id: None,
            fork: false,
            model: None,
            account: None,
            effort: None,
            subagent_model: None,
            extensions: &Contribution::default(),
            allowed_tools: &[],
            system_prompt: None,
        };
        assert_eq!(adapter.start(request).err().as_deref(), Some(NOT_FOUND));
        assert!(adapter.login(None).is_none());
        assert!(adapter.login_help().is_some());
        assert!(adapter.accounts().is_empty());
    }
}
