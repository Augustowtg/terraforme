//! A página de provedor, aberta pela linha Provedor da Config (`Esc` volta):
//! à esquerda, as contas de cada provedor com o status (verde ok, amarelo
//! precisa de login, cinza desconectado) e "Adicionar nova conta"; à
//! direita, o provedor em uso, o modo inicial, o modelo e a interface.
//!
//! Na esquerda, `Enter` usa a conta (e entra nela, se precisa de login) ou
//! adiciona uma conta nova (`v` adiciona várias); `→` ou `Shift+Tab` vão
//! para a direita, onde `←`/`→` trocam o valor e `Shift+Tab` volta.

use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::mpsc::Receiver;

use crossterm::event::{KeyCode, KeyEvent};
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Position, Rect};
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Padding, Paragraph};

use super::{Choices, Field, Outcome, agent_scroll, change, field_label, field_row, value_label};
use crate::engine::agent::{AccountOption, AccountState, AccountStatus};
use crate::settings::AgentSettings;
use crate::theme::{self, Variant};

const HELP_ACCOUNTS: &str = "↑/↓ escolher · Enter usar/entrar · v várias contas · → configurações · Tab trocar aba · Esc voltar";
const HELP_SETTINGS: &str =
    "↑/↓ escolher · ←/→ ou Enter alterar · Shift+Tab contas · Tab trocar aba · Esc voltar";
/// As configurações da direita.
const SETTINGS: [Field; 4] = [
    Field::Provider,
    Field::StartMode,
    Field::Model,
    Field::Interface,
];
/// Largura mínima da direita ao lado das contas; com menos, ela fica embaixo.
const SETTINGS_MIN_WIDTH: u16 = 44;
const DOT: &str = "●";

/// Um provedor e as contas dele.
#[derive(Debug, Clone)]
pub struct ProviderAccounts {
    pub id: String,
    pub name: String,
    pub installed: bool,
    /// Aceita contas novas pelo terra.
    pub adds: bool,
    /// A Default primeiro; nunca vazio.
    pub accounts: Vec<AccountOption>,
}

/// O status de uma conta que chegou da verificação em segundo plano.
pub type Checked = (String, Option<String>, AccountStatus);

/// Uma linha que pode ser escolhida na esquerda.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Row {
    Account(usize, usize),
    Add(usize),
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
enum Side {
    #[default]
    Accounts,
    Settings,
}

/// O que há numa área da tela, para o clique.
#[derive(Debug, Clone, Copy)]
enum Hit {
    Row(usize),
    Setting(usize),
}

#[derive(Default)]
pub struct ProviderPage {
    groups: Vec<ProviderAccounts>,
    statuses: HashMap<(String, Option<String>), AccountStatus>,
    checking: Option<Receiver<Checked>>,
    side: Side,
    /// Posição em [`Self::rows`].
    row: usize,
    /// Posição em [`SETTINGS`].
    setting: usize,
    /// Como terminou o último login.
    notice: Option<String>,
    /// As áreas do último desenho.
    hits: RefCell<Vec<(Rect, Hit)>>,
}

impl ProviderPage {
    pub fn new(groups: Vec<ProviderAccounts>) -> Self {
        Self {
            groups,
            ..Self::default()
        }
    }

    /// Recebe de `checking` o status das contas.
    pub fn check(&mut self, checking: Receiver<Checked>) {
        self.checking = Some(checking);
    }

    /// As contas mudaram (ex.: depois de um login): os status antigos ficam
    /// até os novos chegarem.
    pub fn reload(&mut self, groups: Vec<ProviderAccounts>) {
        self.groups = groups;
        self.row = self.row.min(self.rows().len().saturating_sub(1));
    }

    pub fn groups(&self) -> &[ProviderAccounts] {
        &self.groups
    }

    pub fn set_notice(&mut self, notice: String) {
        self.notice = Some(notice);
    }

    /// Guarda os status que já chegaram.
    pub fn tick(&mut self) {
        let Some(checking) = &self.checking else {
            return;
        };
        for (provider, account, status) in checking.try_iter() {
            self.statuses.insert((provider, account), status);
        }
    }

    pub fn help(&self) -> &'static str {
        match self.side {
            Side::Accounts => HELP_ACCOUNTS,
            Side::Settings => HELP_SETTINGS,
        }
    }

    fn rows(&self) -> Vec<Row> {
        self.groups
            .iter()
            .enumerate()
            .flat_map(|(g, group)| {
                (0..group.accounts.len())
                    .map(move |a| Row::Account(g, a))
                    .chain(group.adds.then_some(Row::Add(g)))
            })
            .collect()
    }

    /// `true` se a conta é a que o chat usa.
    fn in_use(
        group: &ProviderAccounts,
        account: &AccountOption,
        settings: &AgentSettings,
        choices: &Choices,
    ) -> bool {
        let provider = settings.provider.as_ref().or(choices.provider.as_ref());
        provider == Some(&group.id) && account.id == settings.account
    }

    /// O status da conta; `None` enquanto é verificado. Na conta em uso, um
    /// erro de login do chat vale mais que as credenciais do disco.
    fn state(
        &self,
        group: &ProviderAccounts,
        account: &AccountOption,
        settings: &AgentSettings,
        choices: &Choices,
    ) -> Option<AccountState> {
        if !group.installed {
            return Some(AccountState::Disconnected);
        }
        if choices.auth_failed && Self::in_use(group, account, settings, choices) {
            return Some(AccountState::NeedsLogin);
        }
        self.statuses
            .get(&(group.id.clone(), account.id.clone()))
            .map(|status| status.state)
    }

    pub fn handle_key(
        &mut self,
        key: KeyEvent,
        settings: &mut AgentSettings,
        choices: &Choices,
    ) -> Outcome {
        self.notice = None;
        match key.code {
            // A aba continua trocando com o Tab.
            KeyCode::Tab => return Outcome::Ignored,
            KeyCode::BackTab => {
                self.side = match self.side {
                    Side::Accounts => Side::Settings,
                    Side::Settings => Side::Accounts,
                };
                return Outcome::Moved;
            }
            _ => {}
        }
        match self.side {
            Side::Accounts => {
                let last = self.rows().len().saturating_sub(1);
                match key.code {
                    KeyCode::Up | KeyCode::Char('k') => self.row = self.row.saturating_sub(1),
                    KeyCode::Down | KeyCode::Char('j') => self.row = (self.row + 1).min(last),
                    KeyCode::Right | KeyCode::Char('l') => self.side = Side::Settings,
                    KeyCode::Enter => return self.activate(settings, choices),
                    KeyCode::Char('v') => {
                        if let Some(Row::Add(g)) = self.rows().get(self.row) {
                            return Outcome::AddAccount {
                                provider: self.groups[*g].id.clone(),
                                many: true,
                            };
                        }
                    }
                    _ => {}
                }
                Outcome::Moved
            }
            Side::Settings => {
                let step = match key.code {
                    KeyCode::Up | KeyCode::Char('k') => {
                        self.setting = self.setting.saturating_sub(1);
                        return Outcome::Moved;
                    }
                    KeyCode::Down | KeyCode::Char('j') => {
                        self.setting = (self.setting + 1).min(SETTINGS.len() - 1);
                        return Outcome::Moved;
                    }
                    KeyCode::Right | KeyCode::Enter | KeyCode::Char('l') => 1,
                    KeyCode::Left | KeyCode::Char('h') => -1,
                    _ => return Outcome::Moved,
                };
                change(SETTINGS[self.setting], settings, choices, step);
                Outcome::Changed
            }
        }
    }

    /// O `Enter` (ou o clique) na linha em foco da esquerda.
    fn activate(&self, settings: &AgentSettings, choices: &Choices) -> Outcome {
        match self.rows().get(self.row) {
            Some(Row::Account(g, a)) => {
                let group = &self.groups[*g];
                let account = &group.accounts[*a];
                let state = self.state(group, account, settings, choices);
                Outcome::UseAccount {
                    provider: group.id.clone(),
                    account: account.id.clone(),
                    login: group.installed && state.is_some_and(|s| s != AccountState::Ok),
                }
            }
            Some(Row::Add(g)) => Outcome::AddAccount {
                provider: self.groups[*g].id.clone(),
                many: false,
            },
            None => Outcome::Moved,
        }
    }

    /// Um clique numa conta é o `Enter` nela; numa configuração, troca o
    /// valor.
    pub fn click(
        &mut self,
        column: u16,
        row: u16,
        settings: &mut AgentSettings,
        choices: &Choices,
    ) -> Outcome {
        let hit = self
            .hits
            .borrow()
            .iter()
            .find(|(area, _)| area.contains(Position::new(column, row)))
            .map(|(_, hit)| *hit);
        match hit {
            Some(Hit::Row(i)) => {
                self.side = Side::Accounts;
                self.row = i;
                self.activate(settings, choices)
            }
            Some(Hit::Setting(i)) => {
                self.side = Side::Settings;
                self.setting = i;
                change(SETTINGS[i], settings, choices, 1);
                Outcome::Changed
            }
            None => Outcome::Ignored,
        }
    }

    /// As linhas da esquerda e, para cada uma que pode ser escolhida, a
    /// posição dela.
    fn account_lines(
        &self,
        settings: &AgentSettings,
        choices: &Choices,
    ) -> (Vec<Line<'static>>, Vec<(usize, usize)>) {
        let focused = (self.side == Side::Accounts).then_some(self.row);
        let mut lines = Vec::new();
        let mut at = Vec::new();
        let mut row = 0;
        let mut push = |lines: &mut Vec<Line<'static>>, spans: Vec<Span<'static>>| {
            at.push((lines.len(), row));
            lines.push(if focused == Some(row) {
                let mut all = vec![Span::raw(format!("{} ", theme::FOCUS_MARKER))];
                all.extend(spans);
                Line::from(all).style(theme::focused())
            } else {
                let mut all = vec![Span::raw("  ")];
                all.extend(spans);
                Line::from(all)
            });
            row += 1;
        };
        for group in &self.groups {
            if !lines.is_empty() {
                lines.push(Line::default());
            }
            let mut title = format!(" {}", group.name);
            if !group.installed {
                title.push_str(" (não instalado)");
            }
            lines.push(Line::styled(title, theme::section_title()));
            for account in &group.accounts {
                let state = self.state(group, account, settings, choices);
                let mut label = account.label.trim().to_string();
                let email = self
                    .statuses
                    .get(&(group.id.clone(), account.id.clone()))
                    .and_then(|s| s.email.as_deref());
                if let Some(email) = email.filter(|e| !label.contains(e)) {
                    label = format!("{label} · {email}");
                }
                let (style, word) = dot(state);
                let mut spans = vec![Span::raw(label), Span::raw(" "), Span::styled(DOT, style)];
                if let Some(word) = word {
                    spans.push(Span::styled(format!(" {word}"), style));
                }
                if Self::in_use(group, account, settings, choices) {
                    spans.push(Span::styled(" · em uso", theme::muted()));
                }
                push(&mut lines, spans);
            }
            if group.adds {
                push(&mut lines, vec![Span::raw("+ Adicionar nova conta")]);
            }
        }
        (lines, at)
    }

    pub fn draw(&self, frame: &mut Frame, area: Rect, settings: &AgentSettings, choices: &Choices) {
        let (accounts, rows) = self.account_lines(settings, choices);
        let mut right = vec![Line::styled(
            " Configurações do provedor",
            theme::section_title(),
        )];
        let first_setting = right.len();
        right.extend(SETTINGS.iter().enumerate().map(|(i, field)| {
            field_row(
                field_label(*field),
                value_label(*field, settings, choices),
                self.side == Side::Settings && i == self.setting,
            )
        }));
        right.push(Line::default());
        right.push(Line::from(vec![
            Span::raw("  "),
            Span::styled(DOT, dot(Some(AccountState::Ok)).0),
            Span::styled(" ok   ", theme::muted()),
            Span::styled(DOT, dot(Some(AccountState::NeedsLogin)).0),
            Span::styled(" precisa de login   ", theme::muted()),
            Span::styled(DOT, dot(Some(AccountState::Disconnected)).0),
            Span::styled(" desconectado", theme::muted()),
        ]));
        if let Some(notice) = &self.notice {
            right.push(Line::styled(format!("  {notice}"), theme::muted()));
        }

        // O recuo (1) e a folga (3) do bloco.
        let width = accounts.iter().map(Line::width).max().unwrap_or(0) as u16 + 4;
        let (left_area, right_area) = if area.width >= width + SETTINGS_MIN_WIDTH {
            let [left, right] =
                Layout::horizontal([Constraint::Length(width), Constraint::Fill(1)]).areas(area);
            (left, right)
        } else {
            let [top, bottom] = Layout::vertical([
                Constraint::Fill(1),
                Constraint::Length(right.len() as u16 + 1),
            ])
            .areas(area);
            (top, bottom)
        };
        // Com muitas contas, a lista rola até a que está em foco.
        let scroll = agent_scroll(&accounts, left_area.height.saturating_sub(1));

        let mut hits = self.hits.borrow_mut();
        hits.clear();
        let line_area = |area: Rect, line: usize, scroll: u16| {
            let y = (line as u16).checked_sub(scroll)? + area.y + 1;
            (y < area.bottom()).then(|| Rect::new(area.x, y, area.width, 1))
        };
        hits.extend(rows.iter().filter_map(|(line, row)| {
            line_area(left_area, *line, scroll).map(|a| (a, Hit::Row(*row)))
        }));
        hits.extend((0..SETTINGS.len()).filter_map(|i| {
            line_area(right_area, first_setting + i, 0).map(|a| (a, Hit::Setting(i)))
        }));

        frame.render_widget(
            Paragraph::new(accounts)
                .scroll((scroll, 0))
                .block(Block::new().padding(Padding::new(1, 2, 1, 0))),
            left_area,
        );
        frame.render_widget(
            Paragraph::new(right).block(Block::new().padding(Padding::new(1, 2, 1, 0))),
            right_area,
        );
    }
}

/// A cor da bola e, quando não está ok, a palavra que a explica.
fn dot(state: Option<AccountState>) -> (Style, Option<&'static str>) {
    match state {
        Some(AccountState::Ok) => (theme::variant(Variant::Success), None),
        Some(AccountState::NeedsLogin) => (theme::variant(Variant::Warning), Some("login")),
        Some(AccountState::Disconnected) => (theme::muted(), Some("desconectado")),
        None => (theme::muted(), Some("verificando…")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::config::ConfigView;
    use crate::settings::ExtensionSettings;
    use crossterm::event::{KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
    use ratatui::{Terminal, backend::TestBackend};

    fn account(id: Option<&str>, label: &str) -> AccountOption {
        AccountOption {
            id: id.map(str::to_string),
            label: label.into(),
        }
    }

    fn page() -> ProviderPage {
        let mut page = ProviderPage::new(vec![ProviderAccounts {
            id: "claude".into(),
            name: "Claude".into(),
            installed: true,
            adds: true,
            accounts: vec![
                account(None, "Default · eu@gmail.com"),
                account(Some(".claude-b"), "Pessoal · b@gmail.com"),
                account(Some(".claude-c"), "Pessoal · c@gmail.com"),
            ],
        }]);
        let (tx, rx) = std::sync::mpsc::channel();
        page.check(rx);
        for (id, state) in [
            (None, AccountState::Ok),
            (Some(".claude-b"), AccountState::NeedsLogin),
            (Some(".claude-c"), AccountState::Disconnected),
        ] {
            tx.send(("claude".into(), id.map(str::to_string), state.into()))
                .unwrap();
        }
        page.tick();
        page
    }

    fn press(view: &mut ConfigView, settings: &mut AgentSettings, code: KeyCode) -> Outcome {
        view.handle_key(
            KeyEvent::new(code, KeyModifiers::NONE),
            settings,
            &mut ExtensionSettings::default(),
            &Choices::default(),
        )
    }

    #[test]
    fn enter_on_provider_opens_the_page_and_esc_goes_back() {
        let mut view = ConfigView::default();
        let mut settings = AgentSettings::default();
        assert_eq!(
            press(&mut view, &mut settings, KeyCode::Enter),
            Outcome::OpenProviders
        );
        view.open_page(page());
        assert_eq!(view.help(), HELP_ACCOUNTS);
        assert_eq!(
            press(&mut view, &mut settings, KeyCode::Esc),
            Outcome::Moved
        );
        assert!(view.page().is_none());
    }

    #[test]
    fn accounts_show_their_status_beside_the_provider_settings() {
        let page = page();
        let settings = AgentSettings::default();
        let choices = Choices {
            provider: Some("claude".into()),
            ..Choices::default()
        };
        let mut terminal = Terminal::new(TestBackend::new(110, 12)).unwrap();
        terminal
            .draw(|frame| page.draw(frame, frame.area(), &settings, &choices))
            .unwrap();
        let buffer = terminal.backend().buffer();
        let rows: Vec<String> = (0..12)
            .map(|y| (0..110).map(|x| buffer[(x, y)].symbol()).collect())
            .collect();
        assert!(rows[1].contains("Claude") && rows[1].contains("Configurações do provedor"));
        assert!(rows[2].contains("eu@gmail.com ● · em uso"), "{}", rows[2]);
        assert!(rows[3].contains("b@gmail.com ● login"), "{}", rows[3]);
        assert!(
            rows[4].contains("c@gmail.com ● desconectado"),
            "{}",
            rows[4]
        );
        assert!(rows[5].contains("+ Adicionar nova conta"), "{}", rows[5]);
        for (row, label) in [
            (2, "Provedor"),
            (3, "Modo inicial"),
            (4, "Modelo"),
            (5, "Interface"),
        ] {
            assert!(rows[row].contains(label), "{}", rows[row]);
        }
        // A cor da bola de cada status.
        let color = |y: u16| {
            let x = (0..110).find(|&x| buffer[(x, y)].symbol() == DOT).unwrap();
            buffer[(x, y)].fg
        };
        assert_eq!(color(2), theme::variant(Variant::Success).fg.unwrap());
        assert_eq!(color(3), theme::variant(Variant::Warning).fg.unwrap());
        assert_eq!(color(4), theme::muted().fg.unwrap());
    }

    #[test]
    fn enter_uses_the_account_logs_in_when_needed_and_adds_a_new_one() {
        let mut view = ConfigView::default();
        view.open_page(page());
        let mut settings = AgentSettings::default();
        let used = |account: Option<&str>, login| Outcome::UseAccount {
            provider: "claude".into(),
            account: account.map(str::to_string),
            login,
        };
        assert_eq!(
            press(&mut view, &mut settings, KeyCode::Enter),
            used(None, false)
        );
        press(&mut view, &mut settings, KeyCode::Down);
        assert_eq!(
            press(&mut view, &mut settings, KeyCode::Enter),
            used(Some(".claude-b"), true)
        );
        press(&mut view, &mut settings, KeyCode::Down);
        press(&mut view, &mut settings, KeyCode::Down);
        assert_eq!(
            press(&mut view, &mut settings, KeyCode::Enter),
            Outcome::AddAccount {
                provider: "claude".into(),
                many: false
            }
        );
    }

    #[test]
    fn clicks_open_the_page_and_choose_an_account() {
        let mut view = ConfigView::default();
        let mut settings = AgentSettings::default();
        let choices = Choices::default();
        let mut terminal = Terminal::new(TestBackend::new(110, 30)).unwrap();
        let mut click = |view: &mut ConfigView, row: u16| {
            terminal
                .draw(|frame| {
                    let extensions = ExtensionSettings::default();
                    view.draw(frame, frame.area(), &settings, &extensions, &choices)
                })
                .unwrap();
            let mouse = MouseEvent {
                kind: MouseEventKind::Down(MouseButton::Left),
                column: 5,
                row,
                modifiers: KeyModifiers::NONE,
            };
            view.handle_mouse(mouse, &mut settings, &choices)
        };
        // A linha Provedor e, na página, a segunda conta.
        assert_eq!(click(&mut view, 2), Outcome::OpenProviders);
        view.open_page(page());
        assert_eq!(
            click(&mut view, 3),
            Outcome::UseAccount {
                provider: "claude".into(),
                account: Some(".claude-b".into()),
                login: true,
            }
        );
    }
}
