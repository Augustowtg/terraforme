//! Um turno da conversa: envio da mensagem, pedidos de permissão, eventos do
//! agente e a auto compactação ao fim.

use super::permission::{self, Kind};
use super::{Chat, DEFAULT_CONTEXT_WINDOW};
use crate::cli::chat::chat_input::commands;
use crate::cli::chat::chat_input::extensions::AgentStatus;
use crate::cli::chat::history::Entry;
use crate::engine::agent::{
    AgentEvent, CommandRoute, PermissionMode, ReportedMode, Request, limit,
};

impl Chat {
    /// Envia o texto do input ao agente. Ignora texto vazio e, enquanto o
    /// agente ainda responde, mantém o texto para enviar depois. Um comando
    /// com `/` e argumentos (ex.: `/config model=opus`) vai como está: é o
    /// padrão do router; sem argumentos, um comando com interface no terra
    /// (ex.: `/clear`) roda a interface.
    pub(super) fn send(&mut self) {
        let prompt = self.input.text().trim().to_string();
        if self.read_only && !prompt.is_empty() {
            self.input.clear();
            self.history.push(Entry::Info(
                "Esta aba só mostra uma execução do orquestrador: ela roda sozinha.".into(),
            ));
            self.history.follow();
            return;
        }
        // O /btw é a pergunta lateral: responde aqui mesmo com o agente
        // respondendo, numa cópia da sessão.
        if let Some(question) = prompt.strip_prefix("/btw ").map(str::trim)
            && !question.is_empty()
            && self
                .available_adapter()
                .is_some_and(|a| a.command_route("btw") == CommandRoute::Original)
        {
            self.remember_sent(&prompt);
            self.input.clear();
            self.ask_side(question);
            self.history.follow();
            return;
        }
        if prompt.is_empty() || self.run.is_some() {
            return;
        }
        if self.relay || (self.team && !prompt.starts_with('/')) {
            self.remember_sent(&prompt);
            self.input.clear();
            self.history.push(Entry::User(prompt.clone()));
            self.history.follow();
            self.relayed = Some(prompt);
            return;
        }
        // O usuário seguiu a conversa: o `continue` marcado não vai mais.
        self.resume_at = None;
        // O `/agente <nome>` é o único comando do terra com argumento.
        if let Some(arg) = prompt.strip_prefix("/agente ") {
            self.remember_sent(&prompt);
            self.input.clear();
            self.agent_command(arg.trim());
            self.history.follow();
            return;
        }
        if let Some(name) = prompt.strip_prefix('/')
            && commands::has_interface(name)
        {
            self.remember_sent(&prompt);
            self.input.clear();
            self.run_command(name);
            return;
        }
        if prompt.starts_with('/') && self.route_to_provider(&prompt) {
            self.remember_sent(&prompt);
            self.input.clear();
            self.history.follow();
            return;
        }
        if self.start(&prompt, Entry::User(prompt.clone())) {
            self.remember_sent(&prompt);
            self.input.clear();
            // A auto compactação é para as mensagens, não para os comandos.
            self.auto_compact_armed = !prompt.starts_with('/');
        }
    }

    /// Texto digitado de fora (o app remoto): entra no input e vai como um
    /// Enter. Com o agente respondendo, fica no input, como no teclado.
    // shortcut: junta com o rascunho do input, se houver; separar se incomodar.
    pub fn remote_input(&mut self, text: &str) {
        self.input.paste(text);
        self.send();
    }

    /// Guarda a mensagem enviada para o ↑, nesta execução e no workspace.
    fn remember_sent(&mut self, prompt: &str) {
        self.input.remember();
        if let Some(recorder) = &mut self.recorder
            && let Err(err) = recorder.remember_sent(prompt)
        {
            self.recording_failed(err);
        }
    }

    /// Manda `prompt` ao agente como uma mensagem do usuário (nos testes e
    /// do chat Geral da aba Teams); com o agente respondendo, não manda.
    pub fn submit(&mut self, prompt: &str) {
        if self.run.is_none() && self.start(prompt, Entry::User(prompt.to_string())) {
            self.auto_compact_armed = true;
        }
    }

    /// Manda `prompt` ao agente na sessão atual e, se ele começou, põe
    /// `entry` no histórico. Retorna se a resposta começou.
    pub(super) fn start(&mut self, prompt: &str, entry: Entry) -> bool {
        self.auth_failed = false;
        if self.sudo.is_none() {
            self.sudo = crate::sudo::Askpass::open().ok();
        }
        let Some(adapter) = self.available_adapter() else {
            self.history.push(Entry::Error(self.unavailable_hint()));
            return false;
        };
        let extensions = self.agent_extensions();
        let delegation = match (crate::orchestrator::delegation_prompt(), &self.role_prompt) {
            (Some(delegation), Some(role)) => Some(format!("{role}\n\n{delegation}")),
            (delegation, role) => delegation.or_else(|| role.clone()),
        };
        let delegation = match (delegation, crate::cli::terminals::prompt()) {
            (Some(prompt), Some(terms)) => Some(format!("{prompt}\n\n{terms}")),
            (prompt, terms) => prompt.or_else(|| terms.map(str::to_string)),
        };
        let started = adapter.start(Request {
            prompt,
            mode: self.permission_mode,
            session_id: self.session_id.as_deref(),
            fork: false,
            model: self
                .session_model
                .as_deref()
                .or(self.chosen_model.as_deref()),
            account: self.account.as_deref(),
            effort: self
                .session_effort
                .as_deref()
                .or(self.default_effort.as_deref()),
            subagent_model: self.subagent_model.as_deref(),
            extensions: &extensions,
            allowed_tools: &self.allowed,
            system_prompt: delegation.as_deref(),
        });
        drop(extensions);
        self.allowed.clear();
        let ok = started.is_ok();
        match started {
            Ok(run) => {
                self.run = Some(run);
                self.requested_mode = Some(self.permission_mode);
                self.history.push(entry);
                self.subagents.clear();
                self.agent_status = AgentStatus::Pensando;
                self.agent_activity = Some("Pensando...".to_string());
            }
            Err(err) => {
                self.history.push(Entry::Error(err));
                self.agent_status = AgentStatus::Erro;
            }
        }
        self.history.follow();
        ok
    }

    /// A pergunta lateral do `/btw`: roda ao lado da resposta em andamento,
    /// numa cópia da sessão (que não ganha a pergunta), no modo Plano.
    fn ask_side(&mut self, question: &str) {
        let Some(adapter) = self.available_adapter() else {
            return;
        };
        let extensions = self.agent_extensions();
        let started = adapter.start(Request {
            prompt: question,
            mode: PermissionMode::Plan,
            session_id: self.session_id.as_deref(),
            fork: true,
            model: self
                .session_model
                .as_deref()
                .or(self.chosen_model.as_deref()),
            account: self.account.as_deref(),
            effort: self
                .session_effort
                .as_deref()
                .or(self.default_effort.as_deref()),
            subagent_model: self.subagent_model.as_deref(),
            extensions: &extensions,
            allowed_tools: &[],
            system_prompt: None,
        });
        drop(extensions);
        self.history.push(Entry::User(format!("/btw {question}")));
        match started {
            Ok(run) => self.side = Some((run, String::new())),
            Err(err) => self.history.push(Entry::Error(err)),
        }
    }

    /// Os eventos da pergunta lateral: só o texto conta (as ferramentas que
    /// pedem permissão são negadas); ao fim, a resposta entra no histórico,
    /// antes do texto que a resposta principal ainda está mandando.
    pub(super) fn poll_side(&mut self) {
        let Some((run, answer)) = &mut self.side else {
            return;
        };
        let mut end = None;
        for event in run.poll() {
            match event {
                AgentEvent::TextStart if !answer.is_empty() => answer.push_str("\n\n"),
                AgentEvent::TextDelta(text) | AgentEvent::Text(text) => answer.push_str(&text),
                AgentEvent::PermissionRequest { id, .. } => run.respond(&id, false),
                AgentEvent::Done { message, .. } => end = Some(message),
                AgentEvent::Failed(err) => end = Some(Some(err)),
                _ => {}
            }
        }
        let Some(error) = end else {
            return;
        };
        let answer = std::mem::take(answer);
        self.side = None;
        let entry = match error {
            Some(err) if answer.trim().is_empty() => Entry::Error(err),
            _ => Entry::Assistant(answer),
        };
        let streaming = self.run.is_some()
            && matches!(self.history.entries().last(), Some(Entry::Assistant(_)));
        let at = self.history.entries().len() - usize::from(streaming);
        self.history.insert(at, entry);
        self.history.follow();
    }

    /// Manda a resposta do usuário a um pedido de permissão e a registra no
    /// histórico.
    pub(super) fn answer(&mut self, request: permission::Request, allow: bool) {
        match &request.kind {
            Kind::Ask { id } => {
                if let Some(run) = &mut self.run {
                    run.respond(id, allow);
                }
            }
            Kind::Question { id, .. } => {
                if let Some(run) = &mut self.run {
                    if allow {
                        let answers = self.prompts.take_answers();
                        let text: Vec<String> =
                            answers.iter().map(|(q, a)| format!("{q} → {a}")).collect();
                        run.answer(id, &answers);
                        self.history
                            .push(Entry::Info(format!("Respondido: {}", text.join(" · "))));
                    } else {
                        run.respond(id, false);
                        self.history
                            .push(Entry::Info("Pergunta recusada.".to_string()));
                    }
                }
                self.history.follow();
                return;
            }
            Kind::Blocked { allow: rule, .. } => {
                if allow {
                    self.allowed.push(rule.clone());
                }
            }
            Kind::Password { id } => {
                let password = self.prompts.take_secret();
                if let Some(sudo) = &self.sudo {
                    sudo.answer(id, allow.then_some(password));
                }
            }
            // O chat não fala com o hub: a tela principal leva a resposta.
            Kind::Remote { run, id, .. } => {
                self.remote_answers.push((run.clone(), id.clone(), allow));
            }
        }
        let verdict = if allow { "Permitido" } else { "Negado" };
        let detail = if request.detail.is_empty() {
            String::new()
        } else {
            format!(" ({})", request.detail)
        };
        self.history
            .push(Entry::Info(format!("{verdict}: {}{detail}.", request.name)));
        if self.run.is_some() {
            self.agent_activity = Some(match self.prompts.current() {
                Some(next) if matches!(next.kind, Kind::Ask { .. }) => {
                    format!("Aguardando permissão para {}...", next.name)
                }
                _ => "Pensando...".to_string(),
            });
        }
        self.history.follow();
        self.resume_allowed();
    }

    /// Com a resposta terminada e os pedidos respondidos, manda o agente
    /// fazer o que o modo bloqueou e o usuário permitiu, com essas
    /// ferramentas liberadas.
    fn resume_allowed(&mut self) {
        if self.run.is_some() || self.prompts.has_local() || self.allowed.is_empty() {
            return;
        }
        let prompt = format!(
            "O usuário permitiu no terra o que o modo de permissão tinha bloqueado, e agora está liberado: {}. Faça isso agora e continue a tarefa.",
            self.allowed.join(", ")
        );
        self.start(
            &prompt,
            Entry::Info("Fazendo o que foi permitido...".to_string()),
        );
    }

    /// Interrompe a resposta em andamento, se houver uma (o "parar todos"
    /// da aba Teams).
    pub fn stop(&mut self) {
        if self.run.is_some() {
            self.cancel();
        }
    }

    /// Interrompe a resposta em andamento (soltar a sessão a encerra).
    pub(super) fn cancel(&mut self) {
        self.run = None;
        self.cancelled = true;
        self.turn_spent = (0, 0);
        self.prompts.clear();
        self.allowed.clear();
        self.auto_compact_armed = false;
        self.history.push(Entry::Info("Interrompido.".to_string()));
        self.agent_status = AgentStatus::Ocioso;
        self.agent_activity = None;
    }

    /// Aplica um evento do agente ao histórico e ao status.
    pub(super) fn apply(&mut self, event: AgentEvent) {
        match event {
            AgentEvent::Init {
                session_id,
                model,
                permission_mode,
            } => {
                self.session_id = Some(session_id);
                self.model = Some(model).filter(|m| !m.is_empty());
                if self.read_only {
                    // A execução não segue o modo deste terminal: só mostra.
                    self.viewer_mode = match permission_mode {
                        ReportedMode::Known(mode) => Some(mode.label().to_string()),
                        ReportedMode::Unknown(name) => Some(name),
                        ReportedMode::Missing => None,
                    };
                } else {
                    self.sync_mode(permission_mode);
                }
            }
            AgentEvent::TextStart => {
                self.history.start_text();
                self.agent_activity = Some("Respondendo...".to_string());
            }
            AgentEvent::TextDelta(text) => self.history.append_text(&text),
            AgentEvent::Text(text) => self.history.push(Entry::Assistant(text)),
            AgentEvent::Step(text) => {
                self.agent_activity = Some(text.clone());
                self.history.push(Entry::Step(text));
            }
            AgentEvent::Subagent { id, note, status } => {
                match self.subagents.iter_mut().find(|s| s.0 == id) {
                    Some(sub) => (sub.1, sub.2) = (note, status),
                    None => self.subagents.push((id, note, status)),
                }
            }
            AgentEvent::ToolUse { name, detail } => {
                self.agent_activity = Some(format!("Usando {name}..."));
                self.history.push(Entry::Tool { name, detail });
            }
            AgentEvent::PermissionRequest { id, name, detail } => {
                self.agent_activity = Some(format!("Aguardando permissão para {name}..."));
                self.prompts.push(permission::Request {
                    name,
                    detail,
                    kind: Kind::Ask { id },
                });
            }
            AgentEvent::Question { id, questions } => {
                self.agent_activity = Some("Aguardando sua resposta...".to_string());
                self.prompts.push(permission::Request {
                    name: "AskUserQuestion".to_string(),
                    detail: String::new(),
                    kind: Kind::Question { id, questions },
                });
            }
            AgentEvent::Blocked {
                name,
                detail,
                reason,
                allow,
            } => {
                self.prompts.push(permission::Request {
                    name,
                    detail,
                    kind: Kind::Blocked { reason, allow },
                });
            }
            AgentEvent::ToolResult { is_error, summary } => {
                self.agent_activity = Some("Pensando...".to_string());
                self.history.push(Entry::ToolResult { is_error, summary });
            }
            AgentEvent::Context { tokens, window } => {
                self.context = Some(tokens);
                // O limite só vem no fim da resposta: fica o último informado.
                if window.is_some() {
                    self.context_window = window;
                }
            }
            AgentEvent::Compacted { tokens } => {
                // O tamanho depois da compactação mantém a barra; sem ele, o
                // novo vem na próxima chamada ao modelo. A mensagem já foi
                // compactada (pelo próprio agente): não compacta de novo.
                self.context = tokens;
                self.auto_compact_armed = false;
                self.history
                    .push(Entry::Info("Conversa compactada.".to_string()));
            }
            AgentEvent::Usage {
                tokens,
                cache_tokens,
            } => self.count_turn(tokens, cache_tokens),
            AgentEvent::Done {
                is_error,
                message,
                tokens,
                cache_tokens,
                denied,
            } => {
                // Sem o uso no fim, fica o que o turno informou até aqui.
                if tokens > 0 || cache_tokens > 0 {
                    self.count_turn(tokens, cache_tokens);
                }
                if denied > 0 {
                    self.history.push(Entry::Info(format!(
                        "{denied} ferramenta(s) negada(s) no modo de permissão {}.",
                        self.permission_mode.label()
                    )));
                }
                if let Some(message) = message {
                    self.history.push(Entry::Error(message.clone()));
                    self.hint_login(&message);
                }
                let armed = std::mem::take(&mut self.auto_compact_armed);
                self.finish(is_error);
                if !is_error && armed {
                    self.auto_compact();
                }
                self.resume_allowed();
            }
            AgentEvent::Failed(message) => {
                self.history.push(Entry::Error(message.clone()));
                self.hint_login(&message);
                self.finish(true);
            }
            AgentEvent::LimitReached { resets_at } if !self.read_only => {
                let at = limit::resume_at(resets_at, limit::now());
                self.resume_at = Some(at);
                self.history.push(Entry::Info(limit::notice(at)));
            }
            AgentEvent::LimitReached { .. } => {}
        }
    }

    /// Chegou a hora marcada depois do limite de uso: manda o `continue`, se
    /// o agente não está respondendo.
    pub(super) fn resume_after_limit(&mut self, now: i64) {
        if self.run.is_some() || self.resume_at.is_none_or(|at| now < at) {
            return;
        }
        self.resume_at = None;
        let prompt = limit::RESUME_PROMPT;
        self.start(prompt, Entry::User(prompt.to_string()));
    }

    /// Sincroniza com o modo em que o agente disse estar. Se ele não for o
    /// pedido (o provedor recusou ou trocou), o terminal passa a mostrar o
    /// modo real; uma troca feita com Shift+Tab durante a resposta é mantida
    /// para a próxima mensagem.
    /// O Yolo não é sincronizado: o agente roda pedindo permissão e o terra
    /// segue em Yolo, aprovando tudo.
    fn sync_mode(&mut self, reported: ReportedMode) {
        if self.requested_mode == Some(PermissionMode::Yolo) {
            self.agent_mode = Some(PermissionMode::Yolo);
            return;
        }
        let mode = match reported {
            ReportedMode::Known(mode) if mode != PermissionMode::Yolo => mode,
            ReportedMode::Unknown(name) => {
                self.history.push(Entry::Info(format!(
                    "O agente está no modo \"{name}\", que este terminal não conhece."
                )));
                self.agent_mode = None;
                return;
            }
            _ => {
                self.agent_mode = None;
                return;
            }
        };
        self.agent_mode = Some(mode);
        if self
            .requested_mode
            .is_some_and(|requested| requested != mode)
        {
            self.permission_mode = mode;
            self.history.push(Entry::Info(format!(
                "O agente está no modo {}.",
                mode.label()
            )));
        }
    }

    /// Troca o gasto do turno em andamento no consumo do chat.
    fn count_turn(&mut self, tokens: u64, cache_tokens: u64) {
        let (spent, cache_spent) = self.turn_spent;
        self.tokens_used = self.tokens_used + tokens - spent;
        self.cache_tokens_used = self.cache_tokens_used + cache_tokens - cache_spent;
        self.turn_spent = (tokens, cache_tokens);
    }

    fn finish(&mut self, is_error: bool) {
        self.run = None;
        self.turn_finished = true;
        self.turn_spent = (0, 0);
        self.prompts.clear_asks();
        self.auto_compact_armed = false;
        self.agent_activity = None;
        self.agent_status = if is_error {
            AgentStatus::Erro
        } else {
            AgentStatus::Ocioso
        };
    }

    /// Limite de contexto do modelo: o informado pelo agente ou o padrão.
    pub fn context_window(&self) -> u64 {
        self.context_window.unwrap_or(DEFAULT_CONTEXT_WINDOW)
    }

    /// Tokens em que a conversa deve ser compactada (o ponto da Config).
    pub(super) fn compact_tokens(&self) -> u64 {
        self.context_settings
            .compact_tokens(self.context_window())
            .max(1)
    }

    /// Com a auto compactação ligada, limpa a conversa quando o contexto chega
    /// no ponto de compactar, como o `/clear`, mas a resposta que acabou de
    /// chegar fica na tela. Só no fim da resposta a uma mensagem do usuário, e
    /// nunca com uma permissão pendente, que ainda precisa da sessão.
    fn auto_compact(&mut self) {
        let full = self.context.is_some_and(|t| t >= self.compact_tokens());
        let pending = self.prompts.has_local() || !self.allowed.is_empty();
        if self.context_settings.auto_compact && full && !pending {
            self.end_session();
            self.history.push(Entry::Info(format!(
                "O contexto chegou em {}% do limite: a próxima mensagem começa uma conversa nova.",
                self.context_settings.compact_at
            )));
        }
    }
}
