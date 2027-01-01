//! Tela principal do `terra cli`: barra de abas no topo e o conteúdo da aba
//! ativa logo abaixo. `Esc` leva o foco ao botão "Sair"; `Enter` nele abre a
//! confirmação de saída. Saindo de um workspace que não está salvo, a tela
//! pergunta se ele deve ser salvo (Sim, Não ou Não, sem perguntar de novo).
//!
//! O orquestrador é a aba com os terminais do terra abertos na máquina,
//! separados por workspace (vindos do daemon orquestrador, o [`hub`]), e as
//! configurações dos chats delegados (os sub agentes), que por enquanto só
//! ficam salvas. Cada terra conta ao hub o que está fazendo a cada tick. Chats além do principal se abrem
//! com `Alt+N`: aparecem numa barra de chats embaixo da barra de abas, no
//! mesmo tema, e `Alt+←/→` troca de chat.

mod auto_answer;
mod draw;
mod hub_sync;
pub(crate) use hub_sync::run_viewer;
mod keys;
mod limit_sweep;
mod provider;
mod settings;
mod team_models;
#[cfg(test)]
mod tests;

use std::path::PathBuf;

use self::auto_answer::AutoAnswer;
use super::orchestrator::{self as orchestrator_tab, OrchestratorView};
use super::term::Term;
use super::terminals::Terminals;
use super::update::UpdateView;
use crate::cli::chat::Chat;
use crate::cli::config::ConfigView;
use crate::cli::teams::TeamsView;
use crate::cli::usage::view::{SessionUsage, UsageView};
use crate::db::Db;
use crate::engine::agent::adapters::ProviderOption;
use crate::extension::Registry;
use crate::hub;
use crate::hub::client::{Monitor, Reporter};
use crate::platform::keyboard;
use crate::settings::{AgentSettings, ExtensionSettings, Interface};

/// O título do chat do terra na barra de chats.
const MAIN_CHAT_TITLE: &str = "Principal";

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    #[default]
    Chat,
    /// Os bots com uma função cada e o chat Geral.
    Teams,
    /// Os shells do usuário, que o agente do chat também usa.
    Terminal,
    /// Só com uma versão nova do terra no GitHub.
    Atualizacao,
    Consumo,
    /// As configurações dos chats delegados.
    Orquestrador,
    Config,
}

impl Tab {
    const ALL: [Tab; 7] = [
        Tab::Chat,
        Tab::Teams,
        Tab::Terminal,
        Tab::Atualizacao,
        Tab::Consumo,
        Tab::Orquestrador,
        Tab::Config,
    ];

    fn title(self) -> &'static str {
        match self {
            Tab::Chat => "Chat",
            Tab::Teams => "Teams",
            Tab::Terminal => "Terminal",
            Tab::Atualizacao => "Atualização",
            Tab::Consumo => "Consumo",
            Tab::Config => "Configurações",
            Tab::Orquestrador => "Orquestrador",
        }
    }

    /// Próxima aba, voltando para a primeira depois da última. A aba
    /// Atualização só entra com versão nova (`update`).
    fn next(self, update: bool) -> Tab {
        let next = Self::ALL[(self as usize + 1) % Self::ALL.len()];
        if !next.visible(update) {
            return next.next(update);
        }
        next
    }

    fn visible(self, update: bool) -> bool {
        self != Tab::Atualizacao || update
    }
}

/// Onde está o foco da tela.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
enum Focus {
    #[default]
    Tabs,
    /// Botão "Sair" selecionado.
    Quit,
    /// Caixa de confirmação aberta; `true` quando "Sim" está selecionado.
    Confirm(bool),
    /// Pergunta, ao sair, se o workspace deve ser salvo; a opção selecionada.
    SaveAsk(SaveChoice),
}

/// As opções da pergunta de salvar o workspace.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SaveChoice {
    Yes,
    No,
    /// Não, e não perguntar mais neste workspace.
    NeverAsk,
}

impl SaveChoice {
    const ALL: [SaveChoice; 3] = [SaveChoice::Yes, SaveChoice::No, SaveChoice::NeverAsk];

    /// A opção ao lado (`step` 1 ou -1), dando a volta.
    fn step(self, step: isize) -> SaveChoice {
        let i = (self as isize + step).rem_euclid(Self::ALL.len() as isize);
        Self::ALL[i as usize]
    }
}

/// O diretório aberto e se ele já é um workspace salvo.
struct Workspace {
    dir: PathBuf,
    saved: bool,
}

/// Os arquivos do terra: o `config.json` do workspace (as configurações), o
/// SQLite do workspace (o histórico de conversas) e o `config.json` global
/// (as do orquestrador).
pub struct ConfigFiles {
    pub workspace: PathBuf,
    pub history: PathBuf,
    pub global: PathBuf,
}

impl ConfigFiles {
    /// Cria o que falta do workspace (a pasta, o `config.json` e o histórico),
    /// como o `terra.sqlite`, sem mexer no que já existe.
    pub fn create(&self) -> anyhow::Result<()> {
        crate::settings::create_file(&self.workspace)?;
        crate::db::history::move_old_file(&self.history)?;
        crate::db::history::ChatHistory::open(&self.history)?;
        Ok(())
    }
}

/// Um chat novo, aberto com `Alt+N`, além do principal.
struct ChatTab {
    /// O id do chat no hub.
    id: String,
    /// A execução despachada que a aba mostra (só leitura).
    run: Option<String>,
    title: String,
    chat: Chat,
}

#[derive(Default)]
pub struct App {
    tab: Tab,
    focus: Focus,
    chat: Chat,
    /// O id do chat principal no hub.
    chat_id: String,
    /// Os chats além do principal, abertos com `Alt+N`.
    chats: Vec<ChatTab>,
    /// Os tokens dos chats já fechados, que continuam no consumo geral.
    closed_tokens: u64,
    /// O chat que aparece na aba Chat: 0 é o do terra, os outros são os
    /// de [`App::chats`].
    active_chat: usize,
    config_view: ConfigView,
    /// A aba Teams, com os bots e o chat Geral.
    teams: TeamsView,
    usage: UsageView,
    /// O consumo da sessão, para a barra de consumo do chat.
    session_usage: SessionUsage,
    /// A aba Atualização, com a versão nova do terra.
    update_view: UpdateView,
    auto_answer: AutoAnswer,
    /// Os tokens que as respostas automáticas gastaram.
    auto_tokens: u64,
    settings: AgentSettings,
    /// Os modelos dos provedores dos bots do Teams e dos sub agentes,
    /// para a Config.
    team_models: team_models::TeamModels,
    /// As extensões conhecidas (estratégias), já detectadas.
    registry: Registry,
    /// As extensões ativas na conta do agente (e as de usar sempre).
    extensions: ExtensionSettings,
    /// O `c` da Config: o nome e o script das extensões a instalar, para o
    /// loop rodar fora da tela.
    extension_setup: Vec<(String, String)>,
    /// O `config.json` do workspace, onde as configurações são salvas
    /// (`None` nos testes).
    config: Option<PathBuf>,
    /// O SQLite do histórico de conversas do workspace (`None` nos testes).
    history: Option<PathBuf>,
    /// A aba Orquestrador, com o que ela lê do disco.
    orchestrator_view: OrchestratorView,
    /// Os provedores conhecidos (Config e Orquestrador), detectados ao abrir.
    providers: Vec<ProviderOption>,
    /// O diretório aberto (`None` nos testes).
    workspace: Option<Workspace>,
    /// Onde o workspace é salvo, se o usuário pedir ao sair.
    db: Option<Db>,
    /// Abrir a interface original do provedor (na Interface "Original do
    /// provedor": ao iniciar e no `Enter` da aba Chat).
    open_provider: bool,
    /// O comando da interface original sendo montado fora da thread da tela
    /// (o lançador das extensões pode demorar).
    provider_pending: Option<std::sync::mpsc::Receiver<Result<std::process::Command, String>>>,
    /// Como terminou a última interface original, para a aba Chat mostrar.
    provider_result: Option<Result<(), String>>,
    /// A interface original rodando na área de conteúdo da aba Chat.
    term: Option<Term>,
    /// As teclas vão para o terminal (até o `Ctrl+Q`).
    term_focus: bool,
    /// Os terminais da aba Terminal.
    terminals: Terminals,
    /// Este terra no daemon orquestrador (`None` nos testes ou sem o hub).
    hub: Option<Reporter>,
    /// A lista do orquestrador, assinada ao abrir a aba Orquestrador.
    hub_monitor: Option<Monitor>,
    /// O que a vasculha dos terras de versão anterior parados no limite de
    /// uso fez (ver [`limit_sweep`]), para o chat principal mostrar.
    limit_sweep: Option<std::sync::mpsc::Receiver<String>>,
}

impl App {
    /// Tela principal com o chat ligado ao provedor disponível e as
    /// configurações do workspace `name`, em `dir`, lidas dos arquivos
    /// `files` (sem eles, o padrão do router) e salvas neles.
    pub fn new(db: Db, dir: PathBuf, name: String, files: ConfigFiles) -> Self {
        let config = files.workspace;
        let mut settings = AgentSettings::load_file(&config).unwrap_or_default();
        let saved = db.workspace_name(&dir).ok().flatten().is_some();
        let hub = Reporter::start(
            name,
            dir.to_string_lossy().into_owned(),
            hub::protocol::Status {
                chats: 1,
                ..Default::default()
            },
        );
        if let Some(hub) = &hub {
            super::terminals::set_window(hub.id());
        }
        let limit_sweep = hub
            .as_ref()
            .and_then(|hub| limit_sweep::start(hub.id().to_string()));
        let adapter = crate::engine::agent::adapters::select(settings.provider.as_deref());
        // Uma conta salva que é a Default com outro nome passa a ser a Default.
        settings.account = adapter.normalize_account(settings.account.take());
        let mut chat = Chat::with_adapter(adapter, &settings);
        chat.set_history_file(files.history.clone());
        chat.set_team(settings.team_chat);
        let mut app = Self {
            chat,
            chat_id: hub::protocol::new_id(),
            providers: crate::engine::agent::adapters::options(),
            open_provider: settings.interface == Interface::Provider,
            settings,
            registry: Registry::detect(),
            config: Some(config),
            history: Some(files.history),
            orchestrator_view: OrchestratorView::new(orchestrator_tab::Data::new(
                hub::endpoint::Endpoint::current().ok().map(|e| e.home),
            )),
            workspace: Some(Workspace { dir, saved }),
            db: Some(db),
            hub,
            limit_sweep,
            ..Self::default()
        };
        // Um terra aberto de dentro de um agente (ex.: o QA testando a tela)
        // não pega nem grava a fila do Teams do terra que o abriu.
        if let Some(file) = &app.history
            && std::env::var_os(crate::orchestrator::AGENT_ENV).is_none()
        {
            app.teams.set_history_file(file.clone());
        }
        app.load_extensions();
        app.update_view.check();
        app.migrate_orchestrator(&files.global);
        app
    }

    /// As antigas configurações do orquestrador saem do `config.json`
    /// global uma vez; o "Ao abrir: mostrar o chat" vai para o
    /// `orchestrator.toml` (`aba_em_primeiro_plano`).
    fn migrate_orchestrator(&mut self, global: &std::path::Path) {
        let focus = crate::settings::take_legacy_orchestrator(global);
        let path = self.orchestrator_view.data.path();
        if let (Some(true), Some(path)) = (focus, path)
            && let Ok(mut editor) = crate::orchestrator::edit::Editor::open(&path)
        {
            editor.set_global("aba_em_primeiro_plano", true);
            let _ = editor.save();
        }
    }

    /// O chat que aparece na aba Chat.
    fn current_chat(&self) -> &Chat {
        match self.active_chat {
            0 => &self.chat,
            i => &self.chats[i - 1].chat,
        }
    }

    fn current_chat_mut(&mut self) -> &mut Chat {
        match self.active_chat {
            0 => &mut self.chat,
            i => &mut self.chats[i - 1].chat,
        }
    }

    /// Abre um chat novo e vazio neste terra, com as configurações do
    /// workspace, e passa para ele.
    fn new_chat(&mut self) {
        let mut chat = Chat::connect(&self.settings);
        chat.set_extensions(self.chat.extensions().clone());
        chat.set_session_usage(self.session_usage.window().cloned());
        if let Some(file) = &self.history {
            chat.set_history_file(file.clone());
        }
        let title = format!("Chat {}", self.chats.len() + 2);
        self.chats.push(ChatTab {
            id: hub::protocol::new_id(),
            run: None,
            title,
            chat,
        });
        self.active_chat = self.chats.len();
    }

    /// Fecha o chat além do principal que está na aba Chat (o do terra
    /// não fecha).
    fn close_chat(&mut self) {
        if self.active_chat > 0 {
            let mut tab = self.chats.remove(self.active_chat - 1);
            tab.chat.save_history();
            self.closed_tokens += tab.chat.tokens_used();
            self.active_chat -= 1;
        }
    }

    /// Grava o que falta dos chats no histórico do workspace, ao sair.
    pub fn save_history(&mut self) {
        self.chat.save_history();
        for tab in &mut self.chats {
            tab.chat.save_history();
        }
    }

    /// Um problema ao abrir (ex.: sem o banco), mostrado no chat.
    pub fn warn(&mut self, message: String) {
        self.chat.warn(message);
    }

    /// Ao sair, pergunta se salva o workspace: só quando ele não está salvo e
    /// ninguém escolheu "não perguntar novamente".
    fn asks_to_save(&self) -> bool {
        self.workspace.as_ref().is_some_and(|w| !w.saved)
            && self
                .config
                .as_deref()
                .is_none_or(crate::settings::asks_to_save)
    }

    /// Aplica a resposta da pergunta de salvar. Saindo, um erro não tem onde
    /// aparecer: o terra sai do mesmo jeito.
    fn answer_save(&mut self, choice: SaveChoice) {
        match choice {
            SaveChoice::Yes => {
                if let (Some(db), Some(workspace)) = (&self.db, &mut self.workspace) {
                    workspace.saved = db.save_workspace(&workspace.dir, None).is_ok();
                }
            }
            SaveChoice::No => {}
            SaveChoice::NeverAsk => {
                if let Some(config) = &self.config {
                    let _ = crate::settings::stop_asking_to_save(config);
                }
            }
        }
    }

    /// As teclas vão para o terminal: o `Ctrl+C` também é dele.
    pub fn captures_keys(&self) -> bool {
        self.focus == Focus::Tabs
            && match self.tab {
                Tab::Chat => self.term_focus && self.term.is_some(),
                Tab::Terminal => self.terminals.focused(),
                _ => false,
            }
    }

    /// O Ctrl+C comum, quando o terminal não distingue do Ctrl+Shift+C: copia
    /// o trecho selecionado do chat em vez de sair, se houver um.
    pub fn copy_ambient_selection(&mut self) -> bool {
        match self.tab {
            Tab::Chat => self.current_chat_mut().copy_ambient_selection(),
            Tab::Teams => self.teams.current_mut().copy_ambient_selection(),
            _ => false,
        }
    }

    /// O chat na tela é o principal falando com o time da aba Teams.
    fn shows_team(&self) -> bool {
        self.tab == Tab::Chat
            && self.focus == Focus::Tabs
            && self.active_chat == 0
            && self.settings.team_chat
            && !self.uses_provider()
    }

    fn uses_provider(&self) -> bool {
        self.settings.interface == Interface::Provider
    }

    /// Perguntas paradas em qualquer chat da instância (veja
    /// [`AutoAnswer`]).
    fn tick_auto_answer(&mut self) {
        let mut chats: Vec<&mut Chat> = std::iter::once(&mut self.chat)
            .chain(self.chats.iter_mut().map(|c| &mut c.chat))
            .chain(self.teams.askers())
            .collect();
        let extensions = chats[0].extensions().clone();
        let settings = &self.settings;
        let wait = std::time::Duration::from_secs(60 * u64::from(settings.auto_answer_minutes()));
        let tick = self
            .auto_answer
            .tick(std::time::Instant::now(), wait, &mut chats, || {
                crate::cli::teams::decider(settings, &extensions)
            });
        for (chat, note) in chats.into_iter().zip(tick.notes) {
            chat.auto_note = note;
        }
        self.auto_tokens += tick.spent;
        self.teams.set_auto_note(tick.summary);
    }

    /// Avança as animações; chamado a cada tick do loop.
    pub fn tick(&mut self) {
        for reason in crate::engine::agent::guard::take_panics() {
            self.chat.provider_failed(&reason);
        }
        let caps_lock = keyboard::caps_lock().unwrap_or(false);
        self.chat.set_caps_lock(caps_lock);
        self.chat.tick();
        if self.tab == Tab::Config {
            if let Some(page) = self.config_view.page_mut() {
                page.tick();
            }
            let providers: Vec<String> = self
                .team_providers()
                .chain(self.subagent_provider())
                .map(str::to_string)
                .collect();
            // O tick sem provedor só recebe os catálogos que chegaram.
            self.team_models.tick(None);
            for provider in &providers {
                self.team_models.tick(Some(provider));
            }
        }
        if self.tab == Tab::Teams {
            self.teams.open(&self.settings, self.chat.extensions());
        }
        // O time no chat principal: a mensagem dele vai aos bots.
        if self.chat.take_cleared() {
            self.teams.end_sessions();
        }
        if let Some(message) = self.chat.take_relayed() {
            self.teams.open(&self.settings, self.chat.extensions());
            self.teams.ask(&message);
        }
        let mut turn_finished = self.chat.take_turn_finished() | self.teams.tick();
        // E o que entra no Geral volta a ele.
        for entry in self.teams.take_posts() {
            if self.settings.team_chat {
                self.chat.post(entry);
            }
        }
        for tab in &mut self.chats {
            tab.chat.tick();
            turn_finished |= tab.chat.take_turn_finished();
        }
        self.tick_auto_answer();
        let total = self.closed_tokens
            + self.auto_tokens
            + self.auto_answer.tokens_used()
            + self.chat.tokens_used()
            + self.teams.tokens_used()
            + self.chats.iter().map(|c| c.chat.tokens_used()).sum::<u64>();
        let total = self.settings.usage.total_visible.then_some(total);
        self.chat.workspace_tokens = total;
        for tab in &mut self.chats {
            tab.chat.workspace_tokens = total;
        }
        // O consumo só é carregado com a aba aberta.
        if self.tab == Tab::Consumo {
            self.usage
                .refresh_if_stale(self.chat.adapter(), self.settings.account.as_deref());
        }
        self.usage.tick();
        // O consumo da sessão só é consultado quando uma resposta termina;
        // fora isso, vale o salvo no banco.
        if turn_finished {
            self.session_usage.invalidate();
        }
        let key = self.extension_account();
        self.session_usage.update(
            self.chat.adapter(),
            self.settings.account.as_deref(),
            &key,
            self.db.as_ref(),
        );
        if self.session_usage.tick(self.db.as_ref()) {
            let window = self.session_usage.window().cloned();
            self.chat.set_session_usage(window.clone());
            for tab in &mut self.chats {
                tab.chat.set_session_usage(window.clone());
            }
        }
        self.teams
            .set_session_usage(self.session_usage.window().cloned());
        self.update_view.tick();
        self.report_to_hub();
        self.receive_from_hub();
        if let Some(sweep) = &self.limit_sweep {
            for note in sweep.try_iter() {
                self.chat.note(note);
            }
        }
        // No Orquestrador, a aba assina a lista do hub (só
        // com o hub ligado: não nos testes) e relê o arquivo e as execuções.
        if self.tab == Tab::Orquestrador && self.hub.is_some() && self.hub_monitor.is_none() {
            self.hub_monitor = Monitor::start();
        }
        if self.tab == Tab::Orquestrador {
            self.orchestrator_view.data.refresh_if_stale();
        }
    }
}
