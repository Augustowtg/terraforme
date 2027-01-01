//! Processos do provedor fora da tela: login, interface original, instalação da
//! atualização e o terminal embutido.

use std::process::Command;
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::thread;

use ratatui::layout::Rect;

use super::App;
use super::draw::content_area;
use crate::cli::term::Term;
use crate::engine::agent::{Interactive, LoginCommand};
use crate::extension::Registry;
use crate::settings::StartMode;

impl App {
    /// O comando do `/login`, para o loop rodar fora da tela.
    /// Com o nome da conta, para o login mostrar.
    pub fn take_login(&mut self) -> Option<(LoginCommand, String)> {
        self.chat.take_login()
    }

    /// O login que terminou é um dos de Várias contas: depois dele, o loop
    /// pergunta se há outra.
    pub fn adds_many_accounts(&self) -> bool {
        self.chat.adds_many_accounts()
    }

    /// O usuário quer adicionar mais uma: começa o login da próxima.
    pub fn add_another_account(&mut self) {
        self.chat.start_new_logins();
    }

    /// O `Enter` da aba Atualização, para o loop instalar fora da tela.
    pub fn take_update_install(&mut self) -> bool {
        self.update_view.take_install()
    }

    pub fn update_finished(&mut self, result: Result<(), String>) {
        self.update_view.finish_install(result);
    }

    /// O `c` das Extensões da Config, para o loop instalar fora da tela.
    pub fn take_extension_setup(&mut self) -> Vec<(String, String)> {
        std::mem::take(&mut self.extension_setup)
    }

    /// Volta dos instaladores: as extensões são detectadas de novo, e as que
    /// agora estão instaladas passam a valer no agente.
    pub fn extension_setup_finished(&mut self) {
        self.registry = Registry::detect();
        self.apply_extensions();
        let missing = self.registry.pending_setup(&self.extensions.active());
        let names: Vec<&str> = missing.iter().map(|(name, _)| name.as_str()).collect();
        self.config_view.set_notice(if names.is_empty() {
            "Extensões instaladas e configuradas.".to_string()
        } else {
            // Um instalador que só muda o PATH dos terminais novos.
            format!(
                "Não foi instalada: {}. Se o instalador terminou bem, abra o terra de novo.",
                names.join(", ")
            )
        });
    }

    /// A interface original pedida por um comando da `/` do chat.
    /// O `.md` que a aba Docs pediu para abrir no editor.
    pub fn take_doc_edit(&mut self) -> Option<std::path::PathBuf> {
        self.docs.take_edit()
    }

    pub fn doc_edited(
        &mut self,
        path: &std::path::Path,
        result: std::io::Result<std::process::ExitStatus>,
    ) {
        self.docs.edited(path, result);
    }

    pub fn take_original(&mut self) -> Option<(Command, String)> {
        self.current_chat_mut().take_original()
    }

    /// Volta da interface original: o chat avisa e o consumo é recarregado.
    pub fn original_finished(&mut self, command: &str, result: Result<(), String>) {
        self.current_chat_mut().finish_original(command, result);
        self.usage.invalidate();
        self.session_usage.invalidate();
    }

    /// Volta do login: o chat avisa e o consumo é recarregado com o novo
    /// login.
    pub fn login_finished(&mut self, result: Result<(), String>) {
        self.chat.finish_login(result);
        self.usage.invalidate();
        self.session_usage.invalidate();
    }

    /// Começa a montar, em outra thread, o comando da interface original do
    /// provedor com as configurações do workspace: o lançador das extensões
    /// (ex.: o `ai-memory` num projeto novo) pode levar segundos, e a tela
    /// não espera por ele.
    fn provider_command(&self) -> Result<Receiver<Result<Command, String>>, String> {
        let dir = self
            .workspace
            .as_ref()
            .map(|w| w.dir.clone())
            .ok_or("Nenhum workspace aberto.")?;
        let id = self
            .chat
            .provider_id()
            .ok_or_else(|| self.unavailable_provider())?
            .to_string();
        let unavailable = self.unavailable_provider();
        let settings = self.settings.clone();
        let subagent_model = settings.own_subagent_model(Some(&id)).map(str::to_string);
        let extensions = self.chat.extensions().clone();
        let (tx, rx) = mpsc::channel();
        thread::spawn(move || {
            let options = Interactive {
                account: settings.account.as_deref(),
                model: settings.model.as_deref(),
                effort: settings.effort.as_deref(),
                subagent_model: subagent_model.as_deref(),
                mode: match settings.start_mode {
                    StartMode::Provider => None,
                    StartMode::Fixed(mode) => Some(mode),
                },
                extensions: Some(&extensions),
                ..Interactive::default()
            };
            let command = crate::engine::agent::adapters::select(Some(&id))
                .interactive(&dir, options)
                .ok_or(unavailable);
            let _ = tx.send(command);
        });
        Ok(rx)
    }

    fn unavailable_provider(&self) -> String {
        match self.chat.adapter() {
            Some(a) if !a.is_available() => a.unavailable_hint(),
            Some(a) => format!("{} não tem uma interface original.", a.name()),
            None => "Nenhum provedor disponível.".to_string(),
        }
    }

    /// Mantém a interface original em dia com a tela de tamanho `screen`:
    /// abre quando pedido, acompanha o tamanho da área de conteúdo e nota
    /// quando ela sai. Quando a Interface volta ao Agente Terraforme, ela só
    /// é fechada se o cliente ainda não enviou nenhuma mensagem; com uma
    /// sessão, continua rodando e reaparece ao voltar a Interface.
    pub fn sync_term(&mut self, screen: Rect) {
        let area = content_area(screen);
        self.terminals.sync(area);
        if let Some(term) = &mut self.term
            && let Some(result) = term.finished()
        {
            self.term = None;
            self.term_focus = false;
            self.provider_result = Some(result);
            self.usage.invalidate();
            self.session_usage.invalidate();
        }
        if !self.uses_provider() {
            if self.term.as_ref().is_some_and(|t| !t.has_session()) {
                self.term = None;
            }
            self.term_focus = false;
            self.open_provider = false;
            self.provider_pending = None;
            return;
        }
        // Um `Enter` enquanto o comando é montado não começa outro.
        if std::mem::take(&mut self.open_provider) && self.provider_pending.is_none() {
            match self.provider_command() {
                Ok(pending) => self.provider_pending = Some(pending),
                Err(message) => self.provider_result = Some(Err(message)),
            }
        }
        let ready = match self.provider_pending.as_ref().map(Receiver::try_recv) {
            None | Some(Err(TryRecvError::Empty)) => None,
            Some(Ok(command)) => Some(command),
            Some(Err(TryRecvError::Disconnected)) => Some(Err(
                "Não foi possível abrir a interface do provedor.".to_string(),
            )),
        };
        if let Some(command) = ready {
            self.provider_pending = None;
            match command.and_then(|cmd| Term::spawn(&cmd, area.height, area.width)) {
                Ok(term) => {
                    self.term = Some(term);
                    self.term_focus = true;
                    self.provider_result = None;
                }
                Err(message) => self.provider_result = Some(Err(message)),
            }
        }
        let Some(term) = &mut self.term else {
            return;
        };
        term.resize(area.height, area.width);
    }
}
