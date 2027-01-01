//! Definição dos argumentos (clap) e execução dos comandos.

#[path = "cli/app/app.rs"]
mod app;
#[path = "cli/chat/chat.rs"]
pub mod chat;
#[path = "cli/config/config.rs"]
pub mod config;
#[path = "cli/docs/docs.rs"]
mod docs;
#[path = "cli/extensions/extensions.rs"]
mod extensions;
#[path = "cli/login/login.rs"]
mod login;
#[path = "cli/orchestrator/orchestrator.rs"]
mod orchestrator;
#[path = "cli/app/screen.rs"]
mod screen;
#[path = "cli/teams/teams.rs"]
pub mod teams;
#[path = "cli/terminal/term.rs"]
mod term;
#[path = "cli/terminal/terminals.rs"]
pub mod terminals;
#[path = "cli/update/update.rs"]
mod update;
#[path = "cli/usage/usage.rs"]
pub mod usage;
#[path = "cli/widgets/widgets.rs"]
pub mod widgets;
#[path = "cli/workspace/workspace.rs"]
mod workspace;

use std::env;
use std::fs;
use std::io::{IsTerminal, stdout};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use clap::{Args, Parser, Subcommand};

use crate::db::{self, Db, SaveOutcome};
use crate::hub;
use crate::settings;
use crate::theme;

#[derive(Parser)]
#[command(
    name = "terraforme",
    bin_name = "terra",
    version,
    about = "Navegue entre seus workspaces pelo terminal"
)]
struct Cli {
    /// Arquivo onde o path escolhido é gravado; usado pela função de shell `terra`.
    #[arg(long, global = true, value_name = "ARQUIVO", hide = true)]
    cwd_file: Option<PathBuf>,

    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Abre a interface e registra o diretório atual nos recentes
    Cli,
    /// Lista os workspaces recentes e salvos e entra no escolhido
    Workspace(WorkspaceArgs),
    /// Mostra o consumo da conta e os tokens por modelo e na workspace
    Usage(UsageArgs),
    /// Atualiza o terra pelo instalador do GitHub (a última release)
    Upgrade(UpgradeArgs),
    /// Mostra os terminais do terra abertos, por workspace (pelo orquestrador)
    Status(StatusArgs),
    /// Manda uma mensagem a outro agente (pelo orquestrador)
    Send(SendArgs),
    /// Abre, lê e escreve nos terminais da aba Terminal do terra que abriu o agente
    #[command(subcommand)]
    Term(TermCommand),
    /// Notas de handoff entre agentes
    #[command(subcommand)]
    Handoff(HandoffCommand),
    /// Conclui a execução despachada em que o agente roda, com um resumo
    Done {
        /// O resumo do que foi feito
        summary: Vec<String>,
    },
    /// Inicia o servidor HTTP para controle e monitoramento remoto pelo app mobile
    Remote(RemoteArgs),

    /// O daemon orquestrador: um por usuário, iniciado pelo primeiro terra e
    /// fechado com o último (uso interno)
    #[command(name = "__hub", hide = true)]
    Hub,

    /// O gancho de permissão do Antigravity (`agy`): o `agy` o roda antes de
    /// cada ferramenta e ele leva o pedido ao usuário (uso interno)
    #[command(hide = true)]
    AgyPermissionHook(AgyHookArgs),

    /// O programa de senha do `sudo` dos agentes: pede a senha no chat do
    /// terra (uso interno)
    #[command(hide = true)]
    SudoAskpass {
        /// O arquivo do canal do chat
        channel: PathBuf,
    },
}

#[derive(Args)]
pub struct RemoteArgs {
    /// Porta onde o servidor HTTP vai escutar
    #[arg(long, default_value_t = crate::remote::PORT)]
    pub port: u16,

    /// Endereço de bind (0.0.0.0 para conexões da rede local/Wi-Fi)
    #[arg(long, default_value = "0.0.0.0")]
    pub bind: String,
}

#[derive(Args)]
struct AgyHookArgs {
    /// O arquivo do canal do chat do terra, onde o usuário decide
    #[arg(long, value_name = "ARQUIVO")]
    channel: PathBuf,

    /// Edições de arquivo passam sem perguntar (modo Accept Edits)
    #[arg(long)]
    accept_edits: bool,
}

#[derive(Args)]
struct SendArgs {
    /// O agente de destino: o nome de uma aba (`/agente`) ou de um
    /// `[agents.<nome>]` do orchestrator.toml
    #[arg(required_unless_present = "batch")]
    agent: Option<String>,
    /// O texto da mensagem (nível 1)
    text: Vec<String>,
    /// Um arquivo para o agente ler (nível 2); pode repetir
    #[arg(long = "ref", value_name = "ARQUIVO")]
    refs: Vec<PathBuf>,
    /// A nota de handoff (nível 3), criada com `terra handoff new`
    #[arg(long, value_name = "ARQUIVO")]
    handoff: Option<PathBuf>,
    /// Uma etiqueta para a mensagem (ex.: testes)
    #[arg(long)]
    tag: Option<String>,
    /// Espera a execução do agente terminar e imprime o resultado (só para
    /// os agentes do orchestrator.toml)
    #[arg(long = "esperar", conflicts_with = "batch")]
    wait: bool,
    /// Manda várias mensagens de nível 1 de um arquivo (`-` é a entrada),
    /// uma por linha: `agente: texto`. Linhas vazias e com `#` são puladas
    #[arg(long = "lote", value_name = "ARQUIVO", conflicts_with_all = ["agent", "refs", "handoff"])]
    batch: Option<PathBuf>,
}

#[derive(Subcommand)]
enum TermCommand {
    /// Abre um terminal na pasta do workspace e mostra o nome dele
    Open,
    /// Lista os nomes dos terminais abertos
    List,
    /// Mostra a tela do terminal
    Read { name: String },
    /// Digita o texto no terminal e aperta Enter
    Send { name: String, text: Vec<String> },
}

#[derive(Subcommand)]
enum HandoffCommand {
    /// Cria uma nota de handoff em branco para o agente e mostra o caminho
    New {
        /// O agente de destino
        agent: String,
    },
}

#[derive(Args)]
struct StatusArgs {
    /// Imprime a lista do orquestrador em JSON
    #[arg(long)]
    json: bool,
}

#[derive(Args)]
struct UsageArgs {
    /// O provedor (ex.: claude, antigravity); o padrão é o do workspace
    #[arg(long, value_name = "ID")]
    provider: Option<String>,
    /// A conta do provedor (ex.: .claude-trabalho); o padrão é a do workspace
    #[arg(long, value_name = "ID")]
    account: Option<String>,
    /// Quantos dias os tokens somam, contando hoje
    #[arg(long, default_value_t = 14, value_parser = clap::value_parser!(u16).range(1..=365), value_name = "N")]
    days: u16,
    /// Imprime em JSON
    #[arg(long)]
    json: bool,
}

#[derive(Args)]
struct UpgradeArgs {
    /// Usa o instalador do repositório do diretório atual (install-linux.sh
    /// no Linux, install.ps1 no Windows)
    #[arg(long)]
    repo: bool,

    /// Argumentos passados ao instalador (ex.: -y, --dev)
    #[arg(
        trailing_var_arg = true,
        allow_hyphen_values = true,
        value_name = "ARGS"
    )]
    args: Vec<String>,
}

#[derive(Args)]
struct WorkspaceArgs {
    /// Salva o diretório atual como workspace
    #[arg(long)]
    save: bool,

    /// Só imprime os workspaces salvos e os recentes, sem abrir a lista
    #[arg(long, conflicts_with = "save")]
    list: bool,

    /// Com --list, imprime em JSON
    #[arg(long, requires = "list")]
    json: bool,

    /// Nome do workspace (padrão: nome da pasta)
    #[arg(long, value_name = "NOME", requires = "save")]
    name: Option<String>,
}

pub fn run() -> Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Command::Cli => open_app()?,
        Command::Workspace(args) if args.save => save_workspace(args.name.as_deref())?,
        Command::Workspace(args) if args.list => list_workspaces(args.json)?,
        Command::Usage(args) => show_usage(args)?,
        Command::Workspace(_) => open_workspace(cli.cwd_file.as_deref())?,
        Command::Upgrade(args) => crate::upgrade::run(args.repo, &args.args)?,
        Command::Status(args) => status(args.json)?,
        Command::Send(args) => send(args)?,
        Command::Done { summary } => done(&summary.join(" "))?,
        Command::Term(command) => term(command)?,
        Command::Remote(args) => crate::remote::serve(&args.bind, args.port)?,
        Command::Handoff(HandoffCommand::New { agent }) => {
            let (from, _) = crate::orchestrator::sender();
            let home = hub::endpoint::Endpoint::current()?.home;
            let path = crate::orchestrator::send::new_handoff(&agent, &from, &home)
                .map_err(anyhow::Error::msg)?;
            println!("{}", path.display());
        }
        Command::Hub => hub::daemon::run()?,
        Command::AgyPermissionHook(args) => {
            use crate::engine::agent::adapters::antigravity::permission;
            permission::hook(&args.channel, args.accept_edits);
        }
        Command::SudoAskpass { channel } => std::process::exit(crate::sudo::askpass(&channel)),
    }
    Ok(())
}

/// Abre a tela principal. Ela sempre abre: um problema com o banco, o
/// diretório ou o home vira um aviso no chat, e o que faltou fica só nesta
/// execução (banco em memória, configurações numa pasta temporária).
fn open_app() -> Result<()> {
    let mut warnings = Vec::new();
    let mut warn = |err: anyhow::Error| warnings.push(format!("{err:#}"));
    let db = match Db::open_default() {
        Ok(db) => db,
        Err(err) => {
            warn(err.context("o terra abriu sem o banco; recentes e salvos não serão gravados"));
            Db::open_in_memory()?
        }
    };
    let dir = current_dir().unwrap_or_else(|err| {
        warn(err);
        env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
    });
    if let Err(err) = db.touch_recent(&dir) {
        warn(err);
    }
    // As configurações e o histórico são do workspace, que nasce sozinho na
    // primeira vez que o diretório abre.
    let name = db.workspace_folder(&dir).unwrap_or_else(|err| {
        warn(err);
        db::default_name(&dir)
    });
    let root = db::data_dir().unwrap_or_else(|err| {
        warn(err);
        env::temp_dir().join(".terraforme")
    });
    let files = app::ConfigFiles {
        workspace: settings::config_file(&root, &name),
        history: settings::history_file(&root, &name),
        global: settings::global_file(&root),
    };
    if let Err(err) = files.create() {
        warn(err);
    }
    screen::run_app(db, dir, name, files, warnings)
}

/// O `terra status`: os terminais abertos, por workspace. Sem o
/// orquestrador, ele inicia (e, sem terminais, fecha logo depois).
fn status(as_json: bool) -> Result<()> {
    let instances = hub::client::snapshot().context("não foi possível falar com o orquestrador")?;
    if as_json {
        println!("{:#}", serde_json::json!({ "instances": instances }));
        return Ok(());
    }
    let instances: Vec<_> = instances
        .iter()
        .filter_map(hub::protocol::Instance::from_json)
        .collect();
    if instances.is_empty() {
        println!("Nenhuma instância ativa.");
        return Ok(());
    }
    for (i, workspace) in hub::view::by_workspace(&instances).iter().enumerate() {
        if i > 0 {
            println!();
        }
        println!("{}  ·  {}", workspace.name, workspace.summary());
        for instance in &workspace.instances {
            println!("  {}", hub::view::instance_line(instance));
            if instance.health != hub::protocol::Health::Gone {
                for tab in &instance.status.tabs {
                    println!("    {}", hub::view::tab_line(tab));
                }
            }
        }
    }
    Ok(())
}

/// O `terra term`: só de dentro de um agente do terra, nos terminais da
/// janela dele.
fn term(command: TermCommand) -> Result<()> {
    let window = env::var(crate::orchestrator::WINDOW_ENV)
        .context("o `terra term` só funciona de dentro de um agente do terra")?;
    let (op, name, text) = match command {
        TermCommand::Open => ("open", String::new(), String::new()),
        TermCommand::List => ("list", String::new(), String::new()),
        TermCommand::Read { name } => ("read", name, String::new()),
        TermCommand::Send { name, text } => ("send", name, text.join(" ")),
    };
    let endpoint = hub::endpoint::Endpoint::current()?;
    let reply = hub::client::send_term(&endpoint, &window, op, &name, &text)
        .context("não foi possível falar com o orquestrador")?;
    let text = reply["text"].as_str().unwrap_or_default();
    if reply["t"] != "term_reply" || reply["ok"] != true {
        anyhow::bail!("{text}");
    }
    if !text.is_empty() {
        println!("{text}");
    }
    Ok(())
}

/// O `terra send`: confere, grava a nota e manda pelo hub. Uma linha de
/// saída, porque ela entra no contexto do agente que mandou.
fn send(args: SendArgs) -> Result<()> {
    use crate::orchestrator::config::Config;
    let endpoint = hub::endpoint::Endpoint::current()?;
    let config = Config::load(&Config::path(&endpoint.home))
        .map_err(|err| anyhow::anyhow!("orchestrator.toml: {err}"))?;
    let wait = args.wait;
    let Some(batch) = &args.batch else {
        let args = crate::orchestrator::send::Args {
            to: args.agent.unwrap_or_default(),
            text: (!args.text.is_empty()).then(|| args.text.join(" ")),
            refs: args.refs,
            handoff: args.handoff,
            tag: args.tag,
        };
        let (line, id) = send_one(&args, &config, &endpoint)?;
        println!("{line}");
        if wait && config.agent(&args.to).is_some() {
            return wait_run(&endpoint.home, &id);
        }
        return Ok(());
    };
    // O lote: uma mensagem por linha, sem um LLM no meio. Uma recusada não
    // para as outras; o comando falha no fim se alguma falhou.
    let text = if batch.as_os_str() == "-" {
        std::io::read_to_string(std::io::stdin())?
    } else {
        std::fs::read_to_string(batch).with_context(|| batch.display().to_string())?
    };
    let items = crate::orchestrator::send::batch(&text).map_err(anyhow::Error::msg)?;
    let mut failed = 0;
    for (to, text) in items {
        let args = crate::orchestrator::send::Args {
            to,
            text: Some(text),
            tag: args.tag.clone(),
            ..Default::default()
        };
        match send_one(&args, &config, &endpoint) {
            Ok((line, _)) => println!("{line}"),
            Err(err) => {
                failed += 1;
                println!("{}: {err}", args.to);
            }
        }
    }
    if failed > 0 {
        anyhow::bail!("{failed} mensagem(ns) do lote recusada(s)");
    }
    Ok(())
}

/// O `--esperar`: espera a execução da mensagem `id` terminar e imprime o
/// resultado; o comando falha junto com ela.
fn wait_run(home: &Path, id: &str) -> Result<()> {
    loop {
        if let Some((ok, text)) = crate::orchestrator::send::run_result(home, id) {
            println!("{text}");
            if !ok {
                std::process::exit(1);
            }
            return Ok(());
        }
        std::thread::sleep(std::time::Duration::from_secs(1));
    }
}

/// Manda uma mensagem e devolve a linha de resposta e o id dela.
fn send_one(
    args: &crate::orchestrator::send::Args,
    config: &crate::orchestrator::config::Config,
    endpoint: &hub::endpoint::Endpoint,
) -> Result<(String, String)> {
    use crate::orchestrator::message::State;
    let (from, hops) = crate::orchestrator::sender();
    let message = crate::orchestrator::send::prepare(
        args,
        &from,
        hops,
        config,
        &endpoint.home,
        &current_dir()?,
    )
    .map_err(|reject| anyhow::anyhow!("recusada: {}", reject.text))?;
    let reply = hub::client::send_message(endpoint, true, &message.to_json())
        .context("não foi possível falar com o orquestrador")?;
    match reply["state"].as_str().and_then(State::parse) {
        Some(state) if reply["t"] == "sent" => Ok((
            crate::orchestrator::send::sent_line(&message, state),
            message.id.clone(),
        )),
        _ => anyhow::bail!(
            "recusada: {}",
            reply["text"].as_str().unwrap_or("sem motivo")
        ),
    }
}

/// O `terra done`: o resumo da execução do `TERRA_RUN`. A execução termina
/// quando o `claude` sai; o resumo fica no registro dela.
fn done(summary: &str) -> Result<()> {
    let Ok(run) = env::var(crate::orchestrator::RUN_ENV) else {
        anyhow::bail!("o terra done só funciona dentro de uma execução do orquestrador");
    };
    let endpoint = hub::endpoint::Endpoint::current()?;
    let summary = (!summary.trim().is_empty()).then_some(summary.trim());
    let reply = hub::client::send_done(&endpoint, &run, summary)
        .context("não foi possível falar com o orquestrador")?;
    if reply["t"] != "ok" {
        anyhow::bail!(
            "recusado: {}",
            reply["text"].as_str().unwrap_or("sem motivo")
        );
    }
    println!("ok");
    Ok(())
}

fn save_workspace(name: Option<&str>) -> Result<()> {
    let db = Db::open_default()?;
    let path = current_dir()?;
    match db.save_workspace(&path, name)? {
        SaveOutcome::Saved(name) => {
            let msg = format!("Workspace \"{name}\" salvo: {}", path.display());
            println!("{}", theme::paint_success(&msg, stdout().is_terminal()));
        }
        SaveOutcome::AlreadySaved(name) => println!("Este path já está salvo como {name}"),
    }
    Ok(())
}

/// O `terra usage`: sem `--provider` e `--account`, os do workspace do
/// diretório atual (o `config.json` dele).
fn show_usage(args: UsageArgs) -> Result<()> {
    let dir = current_dir()?;
    let saved = Db::open_default()
        .and_then(|db| db.workspace_folder(&dir))
        .ok()
        .zip(db::data_dir().ok())
        .and_then(|(name, root)| {
            settings::AgentSettings::load_file(&settings::config_file(&root, &name))
        })
        .unwrap_or_default();
    // A conta salva é do provedor salvo: com outro provedor, ela não vale.
    let account = match &args.provider {
        Some(id) if saved.provider.as_deref() != Some(id) => args.account,
        _ => args.account.or(saved.account),
    };
    let provider = args.provider.or(saved.provider);
    usage::run(
        provider.as_deref(),
        account.as_deref(),
        args.days as usize,
        args.json,
        &dir,
    )
}

/// O `terra workspace --list`: os salvos e os recentes, para scripts.
fn list_workspaces(as_json: bool) -> Result<()> {
    const ALL: usize = i64::MAX as usize;
    let db = Db::open_default()?;
    let (saved, recents) = (db.workspaces(0, ALL)?, db.recents(0, ALL)?);
    if as_json {
        let saved: Vec<_> = saved
            .iter()
            .map(|w| serde_json::json!({"name": w.name, "path": w.path}))
            .collect();
        let recents: Vec<_> = recents
            .iter()
            .map(|r| serde_json::json!({"path": r.path, "last_used_at": r.last_used_at}))
            .collect();
        println!(
            "{:#}",
            serde_json::json!({"saved": saved, "recents": recents})
        );
        return Ok(());
    }
    println!("Salvos");
    let width = saved.iter().map(|w| w.name.chars().count()).max();
    for workspace in &saved {
        let width = width.unwrap_or(0);
        println!("  {:<width$}  {}", workspace.name, workspace.path.display());
    }
    println!("\nRecentes");
    for recent in &recents {
        println!("  {}", recent.path.display());
    }
    Ok(())
}

fn open_workspace(cwd_file: Option<&Path>) -> Result<()> {
    let db = Db::open_default()?;
    let Some(path) = workspace::run_workspace(&db)? else {
        return Ok(());
    };
    match cwd_file {
        Some(file) => fs::write(file, path.to_string_lossy().as_bytes())
            .with_context(|| format!("não foi possível gravar {}", file.display()))?,
        // Sem a função de shell não há como trocar de diretório: mostra o path.
        None => println!("{}", path.display()),
    }
    Ok(())
}

fn current_dir() -> Result<PathBuf> {
    let dir = env::current_dir().context("não foi possível ler o diretório atual")?;
    db::canonical_path(&dir).with_context(|| format!("não foi possível resolver {}", dir.display()))
}
