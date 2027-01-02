//! Desenho da tela principal: barra de abas, barra de chats, conteúdo da aba e
//! as caixas de confirmação.

use std::borrow::Cow;

use ratatui::Frame;
use ratatui::layout::{Alignment, Constraint, Flex, Layout, Rect};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Clear, Padding, Paragraph};

use super::{App, Focus, MAIN_CHAT_TITLE, SaveChoice, Tab};
use crate::cli::update;
use crate::platform::host::Host;
use crate::theme;

const QUIT_LABEL: &str = " Sair ";
const TAB_GAP: &str = " ";
/// Largura do painel dos agentes ao lado do chat com o time, e a mínima do
/// histórico para ele aparecer.
const TEAM_WIDTH: u16 = 34;
const TEAM_CHAT_MIN_WIDTH: u16 = 44;
const HELP_QUIT: &str = "Enter sair · Tab/Esc voltar às abas";
const HELP_PROVIDER: &str = "Enter entrar no terminal · Shift+←/→ aba · Esc ir para Sair";
const HELP_TABS: &str = "Shift+←/→ aba";
const HELP_CHATS: &str = "Ctrl+←/→ chat";
const HELP_NEW_CHAT: &str = "Alt+N novo chat";
const HELP_CLOSE_CHAT: &str = "Alt+W fechar chat";
const HELP_CONFIRM: &str = "←/→ escolher · Enter confirmar · Esc cancelar";
const CONFIRM_TITLE: &str = " Sair ";
pub(super) const CONFIRM_TEXT: &str = "Deseja sair do terraforme?";
const YES_LABEL: &str = "  Sim  ";
const NO_LABEL: &str = "  Não  ";
const SAVE_TITLE: &str = " Salvar workspace ";
pub(super) const SAVE_TEXT: &str = "Este workspace não está salvo. Deseja salvar?";
/// As opções da pergunta de salvar, na ordem de [`SaveChoice`].
const SAVE_LABELS: [&str; 3] = ["  Sim  ", "  Não  ", "  Não (não perguntar novamente)  "];

impl App {
    pub fn draw(&self, frame: &mut Frame) {
        theme::set_yellow_shortcuts(self.settings.anti_sabedoria);
        let area = frame.area();
        frame.render_widget(Block::new().style(theme::screen()), area);
        let [nav, content, footer] = layout(area);

        self.draw_nav(frame, nav);
        self.draw_content(frame, content);
        let help: Cow<'static, str> = match self.focus {
            Focus::Tabs if self.captures_keys() => {
                let leave = Host::current().leave_term();
                match self.tab {
                    Tab::Terminal => {
                        format!("{leave} voltar às abas · Shift+PgUp/PgDn rolar").into()
                    }
                    _ => format!("{leave} voltar às abas").into(),
                }
            }
            Focus::Tabs if self.tab == Tab::Chat && self.uses_provider() => HELP_PROVIDER.into(),
            Focus::Tabs => match self.tab {
                Tab::Chat => self.chat_help().into(),
                Tab::Teams => {
                    let chat = self.teams.current();
                    let tabs =
                        (!chat.is_modal() && !chat.selects_with_shift()).then_some(HELP_TABS);
                    join_help([self.teams.help().as_str()].into_iter().chain(tabs)).into()
                }
                Tab::Terminal => self.terminals.help().into(),
                Tab::Config => self.config_view.help().into(),
                Tab::Consumo => self.usage.help().into(),
                Tab::Atualizacao => update::HELP.into(),
            },
            Focus::Quit => HELP_QUIT.into(),
            Focus::Confirm(_) | Focus::SaveAsk(_) => HELP_CONFIRM.into(),
        };
        frame.render_widget(
            Paragraph::new(Line::from(theme::hints(format!(" {help}"), theme::muted()))),
            footer,
        );
        match self.focus {
            Focus::Confirm(yes) => draw_confirm(frame, area, yes),
            Focus::SaveAsk(choice) => draw_save_ask(frame, area, choice),
            _ => {}
        }
    }

    /// O rodapé da aba Chat: as teclas do chat e as das barras de abas e de
    /// chats, só as que fazem algo agora.
    pub(super) fn chat_help(&self) -> String {
        let chat = self.current_chat();
        let help = chat.help();
        // Um menu, uma lista ou um pedido aberto: só as teclas dele.
        if chat.is_modal() {
            return help.into_owned();
        }
        let hints = [
            (!chat.selects_with_shift(), HELP_TABS),
            (!self.chats.is_empty(), HELP_CHATS),
            (true, HELP_NEW_CHAT),
            (self.active_chat > 0, HELP_CLOSE_CHAT),
        ];
        let hints = hints.into_iter().filter(|(on, _)| *on).map(|(_, h)| h);
        join_help([help.as_ref()].into_iter().chain(hints))
    }

    fn draw_nav(&self, frame: &mut Frame, area: Rect) {
        let block = Block::bordered()
            .border_type(BorderType::Rounded)
            .border_style(theme::border())
            .padding(Padding::horizontal(1));
        let inner = block.inner(area);
        frame.render_widget(block, area);

        let [tabs_area, quit_area] = Layout::horizontal([
            Constraint::Min(0),
            Constraint::Length(QUIT_LABEL.len() as u16),
        ])
        .areas(inner);

        let mut spans = Vec::new();
        let tabs = Tab::ALL
            .into_iter()
            .filter(|tab| tab.visible(self.update_view.available()));
        for (i, tab) in tabs.enumerate() {
            if i > 0 {
                spans.push(Span::raw(TAB_GAP));
            }
            let style = if tab == self.tab && self.focus == Focus::Tabs {
                theme::tab_active()
            } else {
                theme::tab_inactive()
            };
            let title = match self.unread() {
                n if n > 0 && tab == Tab::Chat => format!(" {} ✉{n} ", tab.title()),
                _ => format!(" {} ", tab.title()),
            };
            spans.push(Span::styled(title, style));
        }
        frame.render_widget(Paragraph::new(Line::from(spans)), tabs_area);

        let quit_style = if self.focus == Focus::Tabs {
            theme::quit()
        } else {
            theme::quit_focused()
        };

        frame.render_widget(
            Paragraph::new(Span::styled(QUIT_LABEL, quit_style)).alignment(Alignment::Right),
            quit_area,
        );
    }

    /// A barra de chats, embaixo da barra de abas e no mesmo tema: o chat
    /// do terra e os abertos com `Alt+N`.
    fn draw_chats(&self, frame: &mut Frame, area: Rect) {
        let block = Block::bordered()
            .border_type(BorderType::Rounded)
            .border_style(theme::border())
            .padding(Padding::horizontal(1));
        let inner = block.inner(area);
        frame.render_widget(block, area);
        let titles = std::iter::once((MAIN_CHAT_TITLE, &self.chat))
            .chain(self.chats.iter().map(|c| (c.title.as_str(), &c.chat)))
            .map(|(title, chat)| match chat.unread() {
                0 => title.to_string(),
                n => format!("{title} ✉{n}"),
            });
        let mut spans = Vec::new();
        for (i, title) in titles.enumerate() {
            if i > 0 {
                spans.push(Span::raw(TAB_GAP));
            }
            let style = if i == self.active_chat && self.focus == Focus::Tabs {
                theme::tab_active()
            } else {
                theme::tab_inactive()
            };
            spans.push(Span::styled(format!(" {title} "), style));
        }
        frame.render_widget(Paragraph::new(Line::from(spans)), inner);
    }

    fn draw_content(&self, frame: &mut Frame, area: Rect) {
        if self.tab == Tab::Chat && self.uses_provider() {
            match &self.term {
                Some(term) => term.draw(frame, area, self.captures_keys()),
                None => self.draw_provider(frame, area),
            }
            return;
        }
        if self.tab == Tab::Chat {
            let bar = if self.chats.is_empty() { 0 } else { 3 };
            let chat = self.current_chat();
            let [chats, history, panel] = Layout::vertical([
                Constraint::Length(bar),
                Constraint::Fill(1),
                Constraint::Length(chat.height()),
            ])
            .areas(area);
            if bar > 0 {
                self.draw_chats(frame, chats);
            }
            // Com o time no chat, os agentes trabalhando ficam à direita do
            // histórico; em telas estreitas, ele fica com a largura toda.
            let team = self.active_chat == 0 && self.settings.team_chat;
            let width = if team && area.width >= TEAM_WIDTH + TEAM_CHAT_MIN_WIDTH {
                TEAM_WIDTH
            } else {
                0
            };
            let [history, working] =
                Layout::horizontal([Constraint::Fill(1), Constraint::Length(width)]).areas(history);
            chat.draw_history(frame, history);
            if width > 0 {
                self.teams.draw_working(frame, working);
            }
            chat.draw(frame, panel);
            return;
        }
        if self.tab == Tab::Teams {
            self.teams.draw(frame, area);
            return;
        }
        if self.tab == Tab::Terminal {
            self.terminals.draw(frame, area);
            return;
        }
        if self.tab == Tab::Config {
            self.config_view.draw(
                frame,
                area,
                &self.settings,
                &self.extensions,
                &self.choices(),
            );
            return;
        }
        if self.tab == Tab::Atualizacao {
            self.update_view.draw(frame, area);
            return;
        }
        let route = match self.chat.adapter() {
            Some(adapter) => format!("{} · {}", adapter.name(), self.chat.account_label()),
            None => String::new(),
        };
        self.usage.draw(frame, area, self.chat.adapter(), &route);
    }

    /// A aba Chat na Interface "Original do provedor" sem a interface
    /// rodando: como abrir e como a última terminou.
    fn draw_provider(&self, frame: &mut Frame, area: Rect) {
        let name = self.chat.adapter().map_or("provedor", |a| a.name());
        let mut lines = vec![
            Line::styled(" Interface original", theme::section_title()),
            Line::from(vec![
                Span::styled(format!("  {name}"), theme::text()),
                Span::styled(format!(" · {}", self.chat.account_label()), theme::muted()),
            ]),
            Line::default(),
            Line::from(theme::hints(
                format!("  Enter abre o chat do {name} neste workspace, aqui na aba Chat."),
                theme::muted(),
            )),
            Line::styled(
                "  Para usar o chat do terra, troque a Interface na aba Configurações.",
                theme::muted(),
            ),
        ];
        match &self.provider_result {
            Some(Ok(())) => {
                lines.push(Line::default());
                lines.push(Line::styled(
                    format!("  {name} encerrado."),
                    theme::variant(theme::Variant::Success),
                ));
            }
            Some(Err(message)) => {
                lines.push(Line::default());
                lines.push(Line::styled(format!("  {message}"), theme::error()));
            }
            None => {}
        }
        frame.render_widget(
            Paragraph::new(lines).block(Block::new().padding(Padding::new(1, 2, 1, 0))),
            area,
        );
    }
}

/// As dicas do rodapé numa linha, sem as vazias.
fn join_help<'a>(parts: impl Iterator<Item = &'a str>) -> String {
    let parts: Vec<&str> = parts.filter(|p| !p.is_empty()).collect();
    parts.join(" · ")
}

/// Barra de abas, conteúdo da aba e rodapé.
fn layout(area: Rect) -> [Rect; 3] {
    Layout::vertical([
        Constraint::Length(3),
        Constraint::Fill(1),
        Constraint::Length(1),
    ])
    .areas(area)
}

/// A área de conteúdo numa tela `screen`.
pub(super) fn content_area(screen: Rect) -> Rect {
    layout(screen)[1]
}

/// A pergunta de salvar o workspace, centralizada sobre a tela.
fn draw_save_ask(frame: &mut Frame, area: Rect, choice: SaveChoice) {
    let [area] = Layout::vertical([Constraint::Length(7)])
        .flex(Flex::Center)
        .areas(area);
    let [area] = Layout::horizontal([Constraint::Length(62)])
        .flex(Flex::Center)
        .areas(area);

    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(theme::border())
        .title(Span::styled(SAVE_TITLE, theme::section_title()))
        .style(theme::screen())
        .padding(Padding::vertical(1));
    let mut buttons = Vec::new();
    for (option, label) in SaveChoice::ALL.into_iter().zip(SAVE_LABELS) {
        if !buttons.is_empty() {
            buttons.push(Span::raw("   "));
        }
        let selected = option == choice;
        let style = match option {
            SaveChoice::Yes => theme::confirm_yes(selected),
            SaveChoice::No | SaveChoice::NeverAsk => theme::confirm_no(selected),
        };
        buttons.push(Span::styled(label, style));
    }
    let lines = vec![Line::from(SAVE_TEXT), Line::default(), Line::from(buttons)];
    frame.render_widget(Clear, area);
    frame.render_widget(
        Paragraph::new(lines)
            .alignment(Alignment::Center)
            .block(block),
        area,
    );
}

/// Caixa de confirmação de saída, centralizada sobre a tela.
fn draw_confirm(frame: &mut Frame, area: Rect, yes: bool) {
    let [area] = Layout::vertical([Constraint::Length(7)])
        .flex(Flex::Center)
        .areas(area);
    let [area] = Layout::horizontal([Constraint::Length(36)])
        .flex(Flex::Center)
        .areas(area);

    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(theme::quit())
        .title(Span::styled(CONFIRM_TITLE, theme::quit()))
        .style(theme::screen())
        .padding(Padding::vertical(1));
    let lines = vec![
        Line::from(CONFIRM_TEXT),
        Line::default(),
        Line::from(vec![
            Span::styled(YES_LABEL, theme::confirm_yes(yes)),
            Span::raw("   "),
            Span::styled(NO_LABEL, theme::confirm_no(!yes)),
        ]),
    ];
    frame.render_widget(Clear, area);
    frame.render_widget(
        Paragraph::new(lines)
            .alignment(Alignment::Center)
            .block(block),
        area,
    );
}
