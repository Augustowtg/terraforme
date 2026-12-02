//! Aba Teams: à esquerda, o chat Geral e os bots, cada um com a sua função
//! (o prompt dele); à direita, a conversa com o selecionado e o input
//! embaixo. `Alt+↑/↓` trocam de chat e `Alt+S` para todos os bots.
//!
//! No Geral, a mensagem vai para todos os bots e cada resposta volta para
//! ele com o nome de quem respondeu; a mensagem seguinte leva a cada bot o
//! que os outros responderam. O provedor e o modelo de cada bot ficam na
//! seção Teams da aba Configurações.

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Padding, Paragraph};

use super::chat::Chat;
use super::history::Entry;
use crate::extension::Contribution;
use crate::settings::AgentSettings;
use crate::theme::{self, Variant};

pub const HELP: &str = "Alt+↑/↓ trocar chat · Alt+S parar todos";
/// O nome do chat que fala com todos os bots.
const GERAL: &str = "Geral";
/// Largura da barra lateral.
const SIDEBAR_WIDTH: u16 = 22;

/// Um bot da aba Teams: o id (o que fica salvo na Config), o nome e a
/// função, somada ao prompt de sistema.
pub struct Bot {
    pub id: &'static str,
    pub name: &'static str,
    prompt: &'static str,
}

/// O que vale para todos os bots: o time e como responder no Geral.
const TEAM: &str = "Você faz parte de um time de bots no terra (aba Teams): Diretor, Analista, \
Segurança, Desenvolvedor, Tester, QA, Deployment e Versionador. Cada um tem a sua função; não \
faça o trabalho dos outros. Mensagens que começam com [Chat geral] foram para o time todo: \
responda curto e só pela sua função; se não há nada para você, responda só \"Nada da minha \
parte.\". Siga as regras do projeto (CLAUDE.md, AGENTS.md) quando existirem.";

pub const BOTS: [Bot; 8] = [
    Bot {
        id: "diretor",
        name: "Diretor",
        prompt: "Sua função: Diretor. Você coordena o time. Transforme o pedido do usuário num \
plano curto, com as etapas, e diga qual bot faz cada uma e em que ordem (Analista, Segurança, \
Desenvolvedor, Tester, QA, Deployment, Versionador). Decida prioridades, aponte riscos e \
bloqueios e diga quando a entrega está pronta. Não escreva código nem mexa em arquivos.",
    },
    Bot {
        id: "analista",
        name: "Analista",
        prompt: "Sua função: Analista. Você entende o problema antes de alguém mexer no código. \
Leia o código e a documentação, levante os requisitos, os critérios de aceite, os arquivos e \
as funções afetados e as dúvidas que o usuário precisa responder. Entregue uma especificação \
curta e objetiva. Só leia; não edite arquivos.",
    },
    Bot {
        id: "seguranca",
        name: "Segurança",
        prompt: "Sua função: Segurança. Você revisa o código e as mudanças atrás de \
vulnerabilidades: entrada sem validação, injeção de comandos e SQL, segredos no código ou nos \
logs, permissões de arquivo, dependências com falhas conhecidas e dados do usuário expostos. \
Para cada achado, diga o arquivo e a linha, o risco, um cenário de ataque e a correção. Só \
leia; não edite arquivos.",
    },
    Bot {
        id: "desenvolvedor",
        name: "Desenvolvedor",
        prompt: "Sua função: Desenvolvedor. Você é quem escreve o código: implementa a mudança \
pedida com a menor alteração que resolve o problema por completo, no estilo e na estrutura que \
o projeto já usa, e garante que compila. Não faça commit, tag, push nem deploy; isso é do \
Versionador e do Deployment.",
    },
    Bot {
        id: "tester",
        name: "Tester",
        prompt: "Sua função: Tester. Você escreve e roda os testes automatizados da mudança: só \
o que ela pede, sem inventar regras. Rode a suíte do projeto (ex.: `cargo test --locked`) e \
diga o que passou e o que falhou, com a saída do erro. Só mexa nos arquivos de teste; um bug \
no código vai para o Desenvolvedor.",
    },
    Bot {
        id: "qa",
        name: "QA",
        prompt: "Sua função: QA. Você valida a entrega como o usuário vai usá-la: confere os \
critérios de aceite, roda o programa, testa os casos de uso e os de borda, a experiência e as \
mensagens, e confere a formatação e o lint (ex.: `cargo fmt --check`, `cargo clippy`). \
Responda com aprovado ou reprovado e a lista do que falta. Não edite arquivos.",
    },
    Bot {
        id: "deployment",
        name: "Deployment",
        prompt: "Sua função: Deployment. Você cuida de publicar: confere o CI (ex.: `gh pr \
checks`, `gh run list`), o build de release e os passos de deploy do projeto (no terra, a tag \
da versão roda o `release.yml`). Só faça push, tag ou deploy quando o usuário pedir \
explicitamente; antes, mostre o que vai rodar. Se o CI falhar, diga o motivo e quem corrige.",
    },
    Bot {
        id: "versionador",
        name: "Versionador",
        prompt: "Sua função: Versionador. Você cuida do git e das versões: issue, branch \
(`<tipo>/vX.Y.Z-descricao`), commits no Conventional Commits com a versão no fim e o `Closes \
#N`, a versão no `Cargo.toml` e no `Cargo.lock` (semver) e a entrada no `CHANGELOG.md`, e o \
PR. Não edite o código da mudança. Antes de commitar, confira que os testes e o `cargo fmt \
--check` passam.",
    },
];

/// Um bot e se a resposta em andamento é para o Geral.
struct Member {
    chat: Chat,
    in_geral: bool,
}

#[derive(Default)]
pub struct TeamsView {
    geral: Chat,
    /// Os bots, na ordem de [`BOTS`]; vazio até a aba abrir.
    members: Vec<Member>,
    /// O chat na tela: 0 é o Geral, os outros são os de [`BOTS`].
    selected: usize,
    /// As respostas que chegaram ao Geral desde a última mensagem dele (o
    /// bot e o texto), para os outros bots lerem.
    heard: Vec<(usize, String)>,
}

impl TeamsView {
    /// Cria os chats dos bots na primeira vez que a aba abre (cada um carrega
    /// o catálogo do provedor), com as configurações de cada um.
    pub fn open(&mut self, settings: &AgentSettings, extensions: &Contribution) {
        if !self.members.is_empty() {
            return;
        }
        // O Geral não fala com o agente; o provedor é só para o painel.
        self.geral = Chat::connect(settings);
        self.geral.set_relay();
        self.members = BOTS
            .iter()
            .map(|bot| {
                let mut chat = Chat::connect(&settings.for_team_bot(bot.id));
                chat.set_role_prompt(&format!("{TEAM}\n\n{}", bot.prompt));
                chat.set_extensions(extensions.clone());
                Member {
                    chat,
                    in_geral: false,
                }
            })
            .collect();
    }

    /// As configurações mudaram: cada bot pega o provedor e o modelo dele.
    pub fn apply_settings(&mut self, settings: &AgentSettings, previous: &AgentSettings) {
        for (bot, member) in BOTS.iter().zip(&mut self.members) {
            member.chat.apply_settings(
                &settings.for_team_bot(bot.id),
                Some(&previous.for_team_bot(bot.id)),
            );
        }
    }

    pub fn set_extensions(&mut self, extensions: &Contribution) {
        for member in &mut self.members {
            member.chat.set_extensions(extensions.clone());
        }
    }

    pub fn tokens_used(&self) -> u64 {
        self.members.iter().map(|m| m.chat.tokens_used()).sum()
    }

    /// O chat na tela.
    pub fn current(&self) -> &Chat {
        match self.selected {
            0 => &self.geral,
            i => &self.members[i - 1].chat,
        }
    }

    pub fn current_mut(&mut self) -> &mut Chat {
        match self.selected {
            0 => &mut self.geral,
            i => &mut self.members[i - 1].chat,
        }
    }

    /// Avança os chats (com a aba aberta ou não, os bots continuam), manda
    /// ao time a mensagem do Geral e traz as respostas para ele. Retorna se
    /// uma resposta terminou.
    pub fn tick(&mut self) -> bool {
        self.geral.tick();
        if let Some(message) = self.geral.take_relayed() {
            self.broadcast(&message);
        }
        let mut finished = false;
        for (i, member) in self.members.iter_mut().enumerate() {
            member.chat.tick();
            let done = member.chat.take_turn_finished();
            finished |= done;
            if member.in_geral && !member.chat.is_running() {
                member.in_geral = false;
                let reply = match member.chat.last_reply() {
                    Some(reply) if done => reply.to_string(),
                    _ if done => "(sem resposta)".to_string(),
                    _ => "(interrompido)".to_string(),
                };
                let name = BOTS[i].name;
                self.geral
                    .post(Entry::Assistant(format!("**{name}**\n\n{reply}")));
                self.heard.push((i, reply));
            }
        }
        finished
    }

    /// Manda `message` a todos os bots, cada um com o que os outros
    /// responderam no Geral desde a última mensagem.
    fn broadcast(&mut self, message: &str) {
        let heard = std::mem::take(&mut self.heard);
        for (i, member) in self.members.iter_mut().enumerate() {
            if member.chat.is_running() {
                let name = BOTS[i].name;
                self.geral.post(Entry::Info(format!(
                    "{name} está respondendo e não recebeu esta mensagem."
                )));
                continue;
            }
            let others: String = heard
                .iter()
                .filter(|(j, _)| *j != i)
                .map(|(j, text)| format!("[{}]: {text}\n\n", BOTS[*j].name))
                .collect();
            let prompt = if others.is_empty() {
                format!("[Chat geral] Usuário: {message}")
            } else {
                format!(
                    "[Chat geral] O que o time respondeu desde a sua última mensagem:\n\n{others}Usuário: {message}"
                )
            };
            member.chat.submit(&prompt);
            member.in_geral = member.chat.is_running();
            if !member.in_geral {
                let name = BOTS[i].name;
                self.geral.post(Entry::Error(format!(
                    "{name} não recebeu: veja o chat dele."
                )));
            }
        }
    }

    /// Para todos os bots que estão respondendo.
    fn stop_all(&mut self) {
        for member in &mut self.members {
            member.chat.stop();
        }
    }

    /// `Alt+↑/↓` trocam de chat e `Alt+S` para todos; o resto vai para o
    /// chat na tela. Retorna se a tecla foi usada.
    pub fn handle_key(&mut self, key: KeyEvent) -> bool {
        if key.modifiers.contains(KeyModifiers::ALT) {
            let total = self.members.len() + 1;
            match key.code {
                KeyCode::Up => {
                    self.selected = (self.selected + total - 1) % total;
                    return true;
                }
                KeyCode::Down => {
                    self.selected = (self.selected + 1) % total;
                    return true;
                }
                KeyCode::Char('s' | 'S') => {
                    self.stop_all();
                    return true;
                }
                _ => {}
            }
        }
        self.current_mut().handle_key(key)
    }

    pub fn draw(&self, frame: &mut Frame, area: Rect) {
        let [side, main] =
            Layout::horizontal([Constraint::Length(SIDEBAR_WIDTH), Constraint::Fill(1)])
                .areas(area);
        frame.render_widget(Paragraph::new(self.sidebar()).block(sidebar_block()), side);
        let chat = self.current();
        let [header, history, panel] = Layout::vertical([
            Constraint::Length(1),
            Constraint::Fill(1),
            Constraint::Length(chat.height()),
        ])
        .areas(main);
        frame.render_widget(Paragraph::new(self.header()), header);
        chat.draw_history(frame, history);
        chat.draw(frame, panel);
    }

    /// O Geral e os bots, com uma bolinha: verde respondendo, amarela
    /// esperando uma permissão.
    fn sidebar(&self) -> Vec<Line<'static>> {
        let names = std::iter::once(GERAL).chain(BOTS.iter().map(|b| b.name));
        names
            .enumerate()
            .map(|(i, name)| {
                let chat = i
                    .checked_sub(1)
                    .and_then(|i| self.members.get(i))
                    .map(|m| &m.chat);
                let dot = match chat {
                    Some(c) if c.pending_request().is_some() => theme::variant(Variant::Warning),
                    Some(c) if c.is_running() => theme::variant(Variant::Success),
                    _ => theme::muted(),
                };
                let selected = i == self.selected;
                let marker = if selected { theme::FOCUS_MARKER } else { " " };
                let style = if selected {
                    theme::focused()
                } else {
                    theme::text()
                };
                Line::from(vec![
                    Span::styled(format!("{marker} "), style),
                    Span::styled("● ", dot),
                    Span::styled(name.to_string(), style),
                ])
            })
            .collect()
    }

    /// O nome do chat e, num bot, o provedor e o modelo que ele usa.
    fn header(&self) -> Line<'static> {
        if self.selected == 0 {
            return Line::from(vec![
                Span::styled(format!(" {GERAL}"), theme::section_title()),
                Span::styled(" · a mensagem vai para todos os bots", theme::muted()),
            ]);
        }
        let chat = self.current();
        let provider = chat.adapter().map_or("Nenhum", |a| a.name());
        let model = chat
            .default_model()
            .map_or_else(|| "Padrão".to_string(), |m| chat.model_label_of(&m));
        Line::from(vec![
            Span::styled(
                format!(" {}", BOTS[self.selected - 1].name),
                theme::section_title(),
            ),
            Span::styled(format!(" · {provider} · {model}"), theme::muted()),
        ])
    }
}

fn sidebar_block() -> Block<'static> {
    Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(theme::border())
        .title(" Teams ")
        .padding(Padding::horizontal(1))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::agent::AgentEvent;
    use crate::tui::chat::tests::{done, fake_chat};

    fn alt(code: KeyCode) -> KeyEvent {
        KeyEvent::new(code, KeyModifiers::ALT)
    }

    /// O time com bots de mentira que respondem `reply`; o que cada um
    /// recebeu fica em `sent`.
    fn team(reply: &str) -> (TeamsView, Vec<crate::tui::chat::tests::Sent>) {
        let events = vec![
            AgentEvent::TextStart,
            AgentEvent::TextDelta(reply.into()),
            done(10),
        ];
        let (members, sent) = BOTS
            .iter()
            .map(|_| {
                let (chat, sent) = fake_chat(true, events.clone());
                let member = Member {
                    chat,
                    in_geral: false,
                };
                (member, sent)
            })
            .unzip();
        let mut view = TeamsView {
            members,
            ..TeamsView::default()
        };
        view.geral.set_relay();
        (view, sent)
    }

    #[test]
    fn alt_setas_trocam_de_chat_dando_a_volta() {
        let (mut view, _) = team("ok");
        assert!(view.handle_key(alt(KeyCode::Down)));
        assert_eq!(view.selected, 1);
        assert!(view.handle_key(alt(KeyCode::Up)));
        assert!(view.handle_key(alt(KeyCode::Up)));
        assert_eq!(view.selected, BOTS.len());
    }

    #[test]
    fn mensagem_no_geral_vai_para_todos_e_as_respostas_voltam() {
        let (mut view, sent) = team("feito");
        view.geral.remote_input("revisem o login");
        view.tick();
        for sent in &sent {
            assert_eq!(sent.borrow()[0].0, "[Chat geral] Usuário: revisem o login");
        }
        assert_eq!(view.geral.last_reply(), Some("**Versionador**\n\nfeito"));

        // Na próxima, cada bot recebe o que os outros responderam.
        view.geral.remote_input("e agora?");
        view.tick();
        assert!(sent[0].borrow()[1].0.contains("[Analista]: feito"));
        assert!(!sent[0].borrow()[1].0.contains("[Diretor]"));
    }
}
