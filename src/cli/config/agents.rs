//! A página do Agente, aberta pela linha Agente da Config (`Esc` volta): com
//! quem o chat fala (o agente ou o time da aba Teams), em quanto tempo o
//! Analista responde uma pergunta parada, a seção Sub agentes (o provedor e o
//! modelo deles; o `Enter` no Modelo abre o menu do `/model`, que é da
//! [`super::ConfigView`]) e a seção Teams, uma tabela com um bot por linha e,
//! lado a lado, se ele está ativo, o provedor, a conta, o modelo e quantas
//! instâncias dele podem trabalhar ao mesmo tempo.
//!
//! Na tabela, as setas andam pelos valores; o `Enter` abre a modificação do
//! que está em foco, em que `←`/`→` trocam o valor e `Enter` ou `Esc`
//! terminam. No Ativo, o `Enter` (ou um clique) já troca o valor.

use std::cell::RefCell;

use crossterm::event::{KeyCode, KeyEvent};
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Position, Rect};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Padding, Paragraph};

use super::teams::BOTS;
use super::{
    Choices, Field, Outcome, ProviderAccounts, TeamModels, change, cycle, cycle_model, field_label,
    field_row, model_label, shorten, value_label, with_list_state,
};
use crate::settings::{AgentSettings, TeamBot};
use crate::theme;

const HELP: &str = "↑/↓ escolher · ←/→ coluna (em cima, altera) · Enter modificar (no Ativo, troca) · Tab trocar aba · Esc voltar";
const HELP_EDIT: &str = "←/→ trocar o valor · Enter/Esc terminar";
/// As configurações acima da tabela.
const SETTINGS: [Field; 4] = [
    Field::TeamChat,
    Field::AutoAnswer,
    Field::SubagentProvider,
    Field::SubagentModel,
];
/// Largura máxima de um valor da tabela.
const CELL_WIDTH: usize = 26;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Column {
    Active,
    Provider,
    Account,
    Model,
    Simultaneous,
}

const COLUMNS: [(Column, &str); 5] = [
    (Column::Active, "Ativo"),
    (Column::Provider, "Provedor"),
    (Column::Account, "Conta"),
    (Column::Model, "Modelo"),
    (Column::Simultaneous, "Simultâneos"),
];

#[derive(Default)]
pub struct AgentPage {
    /// As contas de cada provedor, lidas ao abrir a página.
    accounts: Vec<ProviderAccounts>,
    /// A linha em foco: as [`SETTINGS`] e depois os [`BOTS`].
    row: usize,
    /// Posição em [`COLUMNS`].
    column: usize,
    /// O valor em foco na tabela está sendo modificado.
    editing: bool,
    /// As linhas (e, na tabela, as colunas) do último desenho, para o clique.
    hits: RefCell<Vec<(Rect, usize, usize)>>,
}

impl AgentPage {
    pub fn new(accounts: Vec<ProviderAccounts>) -> Self {
        Self {
            accounts,
            ..Self::default()
        }
    }

    pub fn help(&self) -> &'static str {
        if self.editing { HELP_EDIT } else { HELP }
    }

    /// Termina a modificação em andamento; `false` se não havia uma.
    pub fn stop_editing(&mut self) -> bool {
        std::mem::take(&mut self.editing)
    }

    /// O Modelo dos sub agentes está em foco.
    pub fn on_subagent_model(&self) -> bool {
        SETTINGS.get(self.row) == Some(&Field::SubagentModel)
    }

    /// O bot em foco (em [`BOTS`]); `None` nas configurações de cima.
    fn bot(&self) -> Option<usize> {
        self.row.checked_sub(SETTINGS.len())
    }

    pub fn handle_key(
        &mut self,
        key: KeyEvent,
        settings: &mut AgentSettings,
        choices: &Choices,
    ) -> Outcome {
        let step = match key.code {
            // A aba continua trocando com o Tab.
            KeyCode::Tab => {
                self.editing = false;
                return Outcome::Ignored;
            }
            KeyCode::Up | KeyCode::Char('k') => {
                self.editing = false;
                self.row = self.row.saturating_sub(1);
                return Outcome::Moved;
            }
            KeyCode::Down | KeyCode::Char('j') => {
                self.editing = false;
                self.row = (self.row + 1).min(SETTINGS.len() + BOTS.len() - 1);
                return Outcome::Moved;
            }
            KeyCode::Right | KeyCode::Char('l') => 1,
            KeyCode::Left | KeyCode::Char('h') => -1,
            KeyCode::Enter => 0,
            _ => return Outcome::Moved,
        };
        let Some(bot) = self.bot() else {
            let step = if step == 0 { 1 } else { step };
            change(SETTINGS[self.row], settings, choices, step);
            return Outcome::Changed;
        };
        if step == 0 {
            if COLUMNS[self.column].0 == Column::Active {
                self.change(bot, settings, choices, 1);
                return Outcome::Changed;
            }
            self.editing = !self.editing;
            return Outcome::Moved;
        }
        if !self.editing {
            self.column = self
                .column
                .saturating_add_signed(step)
                .min(COLUMNS.len() - 1);
            return Outcome::Moved;
        }
        self.change(bot, settings, choices, step);
        Outcome::Changed
    }

    /// Um clique numa configuração de cima troca o valor; num valor da
    /// tabela, começa a modificá-lo (e, já começada, troca). O Ativo troca no
    /// primeiro clique.
    pub fn click(
        &mut self,
        column: u16,
        row: u16,
        settings: &mut AgentSettings,
        choices: &Choices,
    ) -> Outcome {
        let at = Position::new(column, row);
        let hit = self
            .hits
            .borrow()
            .iter()
            .find(|(area, ..)| area.contains(at))
            .map(|(_, row, column)| (*row, *column));
        let Some((row, column)) = hit else {
            return Outcome::Ignored;
        };
        let again = self.editing && (self.row, self.column) == (row, column);
        self.row = row;
        match self.bot() {
            None => {
                self.editing = false;
                change(SETTINGS[row], settings, choices, 1);
                Outcome::Changed
            }
            Some(bot) if again => {
                self.change(bot, settings, choices, 1);
                Outcome::Changed
            }
            Some(bot) => {
                self.column = column;
                self.editing = COLUMNS[column].0 != Column::Active;
                if !self.editing {
                    self.change(bot, settings, choices, 1);
                    return Outcome::Changed;
                }
                Outcome::Moved
            }
        }
    }

    /// As contas que o bot pode usar: a Default (`None`, a do chat quando o
    /// provedor é o dele) e as do provedor, com o id de [`TeamBot::account`].
    fn account_options(&self, bot: &TeamBot, choices: &Choices) -> Vec<(Option<String>, String)> {
        let provider = bot.provider.as_ref().or(choices.provider.as_ref());
        // Com outro provedor, a Default já é a conta Default dele.
        let own = provider == choices.provider.as_ref();
        let accounts = self
            .accounts
            .iter()
            .find(|group| Some(&group.id) == provider)
            .map_or(&[][..], |group| &group.accounts);
        std::iter::once((None, "Default".to_string()))
            .chain(
                accounts
                    .iter()
                    .filter(|a| own || a.id.is_some())
                    .map(|a| (Some(a.id.clone().unwrap_or_default()), a.label.clone())),
            )
            .collect()
    }

    /// Avança (`step = 1`) ou volta (`-1`) o valor em foco do bot `bot`.
    fn change(&self, bot: usize, settings: &mut AgentSettings, choices: &Choices, step: isize) {
        let id = BOTS[bot].id;
        let mut new = settings.team_bot(id);
        match COLUMNS[self.column].0 {
            Column::Active => new.disabled = !new.disabled,
            Column::Provider => {
                // A Default (None, o do chat) e depois os provedores.
                let options: Vec<Option<String>> = std::iter::once(None)
                    .chain(choices.providers.iter().map(|p| Some(p.id.clone())))
                    .collect();
                let i = options.iter().position(|p| *p == new.provider).unwrap_or(0);
                new.provider = options[cycle(i, options.len(), step)].clone();
                // A conta e o modelo são ids do provedor anterior.
                new.account = None;
                new.model = None;
            }
            Column::Account => {
                let options = self.account_options(&new, choices);
                let i = options
                    .iter()
                    .position(|(id, _)| *id == new.account)
                    .unwrap_or(0);
                new.account = options[cycle(i, options.len(), step)].0.clone();
            }
            Column::Model => match models(&new, choices) {
                // Sem a lista, trocar só apagaria o modelo salvo.
                Some(models) if !models.loading => {
                    cycle_model(&mut new.model, &models.options, step)
                }
                _ => return,
            },
            // O Diretor coordena os outros: é sempre um.
            Column::Simultaneous if id == "diretor" => return,
            Column::Simultaneous => {
                let max = usize::from(TeamBot::SIMULTANEOUS_MAX);
                let i = usize::from(new.simultaneous.max(1)) - 1;
                new.simultaneous = cycle(i.min(max - 1), max, step) as u8 + 1;
            }
        }
        settings.teams.insert(id.to_string(), new);
    }

    /// O valor da coluna `column` do bot `index`.
    fn cell(
        &self,
        index: usize,
        column: Column,
        settings: &AgentSettings,
        choices: &Choices,
    ) -> String {
        let bot = settings.team_bot(BOTS[index].id);
        let provider_name = |id: Option<&String>| {
            choices
                .providers
                .iter()
                .find(|p| Some(&p.id) == id)
                .map(|p| p.name.clone())
        };
        let value = match column {
            Column::Active => if bot.disabled { "Não" } else { "Sim" }.to_string(),
            Column::Provider => match &bot.provider {
                Some(id) => provider_name(Some(id)).unwrap_or_else(|| id.clone()),
                None => provider_name(choices.provider.as_ref())
                    .map_or_else(|| "Default".to_string(), |name| format!("Default ({name})")),
            },
            Column::Account => self
                .account_options(&bot, choices)
                .into_iter()
                .find(|(id, _)| *id == bot.account)
                .map(|(_, label)| label)
                .or(bot.account)
                .unwrap_or_default(),
            Column::Model => {
                let provider = bot.provider.as_ref().or(choices.provider.as_ref());
                let default = BOTS[index]
                    .model
                    .filter(|_| provider.is_some_and(|p| p == "claude"))
                    .map(str::to_string);
                let options = models(&bot, choices).map_or(&[][..], |m| &m.options);
                model_label(&bot.model.or(default), options)
            }
            Column::Simultaneous if BOTS[index].id == "diretor" => "1".to_string(),
            Column::Simultaneous => bot.simultaneous.to_string(),
        };
        shorten(&value, CELL_WIDTH)
    }

    pub fn draw(&self, frame: &mut Frame, area: Rect, settings: &AgentSettings, choices: &Choices) {
        let mut top = vec![Line::styled(" Agente", theme::section_title())];
        // A linha de cada configuração em `top`, para o clique.
        let mut setting_lines = Vec::new();
        for (i, field) in SETTINGS.iter().enumerate() {
            if *field == Field::SubagentProvider {
                top.push(Line::default());
                top.push(Line::styled(" Sub agentes", theme::section_title()));
            }
            setting_lines.push(top.len() as u16);
            let value = value_label(*field, settings, choices);
            top.push(field_row(field_label(*field), value, i == self.row));
        }
        top.push(Line::default());
        top.push(Line::styled(" Teams", theme::section_title()));
        let [top_area, table_area] = Layout::vertical([
            Constraint::Length(top.len() as u16 + 1),
            Constraint::Fill(1),
        ])
        .areas(area);

        let cells: Vec<Vec<String>> = (0..BOTS.len())
            .map(|bot| {
                COLUMNS
                    .iter()
                    .map(|(column, _)| self.cell(bot, *column, settings, choices))
                    .collect()
            })
            .collect();
        // Cada coluna com lugar para o `‹ ›` da modificação e um espaço.
        let widths: Vec<usize> = COLUMNS
            .iter()
            .enumerate()
            .map(|(c, (_, title))| {
                let values = cells.iter().map(|row| row[c].chars().count() + 4);
                values.max().unwrap_or(0).max(title.chars().count() + 2) + 1
            })
            .collect();
        let names = BOTS.iter().map(|b| b.name.chars().count()).max();
        // O marcador do foco (2) e um espaço depois do nome.
        let first = names.unwrap_or(0) + 3;

        let header = std::iter::once(Span::raw(" ".repeat(first)))
            .chain(COLUMNS.iter().zip(&widths).map(|((_, title), width)| {
                let title = format!("  {title}");
                Span::styled(format!("{title:<width$}"), theme::muted())
            }))
            .collect::<Vec<_>>();
        let mut lines = vec![Line::from(header)];
        for (bot, row) in cells.iter().enumerate() {
            let focused = self.bot() == Some(bot);
            let marker = if focused { theme::FOCUS_MARKER } else { " " };
            let name = format!("{marker} {:<1$}", BOTS[bot].name, first - 2);
            let disabled = settings.team_bot_off(BOTS[bot].id);
            let style = if disabled {
                theme::muted()
            } else {
                theme::text()
            };
            let mut spans = vec![Span::styled(name, style)];
            for (c, (value, width)) in row.iter().zip(&widths).enumerate() {
                let here = focused && c == self.column;
                let value = if here && self.editing {
                    format!("‹ {value} ›")
                } else {
                    format!("  {value}  ")
                };
                let pad = " ".repeat(width.saturating_sub(value.chars().count()));
                let style = match (here, disabled) {
                    (true, _) => theme::focused(),
                    (false, true) => theme::muted(),
                    (false, false) => theme::path(),
                };
                spans.extend([Span::styled(value, style), Span::raw(pad)]);
            }
            lines.push(Line::from(spans));
        }
        if let Some(bot) = self.bot()
            && COLUMNS[self.column].0 == Column::Model
        {
            let bot = settings.team_bot(BOTS[bot].id);
            let (loading, failed) =
                models(&bot, choices).map_or((true, false), |m| (m.loading, m.failed));
            if loading || failed {
                let text = with_list_state("  Modelos".to_string(), loading, failed);
                lines.push(Line::styled(text, theme::muted()));
            }
        }

        // Em telas pequenas, a tabela rola até o valor em foco.
        let start = |c: usize| first + widths[..c].iter().sum::<usize>();
        let inner = (table_area.width as usize).saturating_sub(3);
        let (mut down, mut right) = (0, 0);
        if let Some(bot) = self.bot() {
            down = (bot + 2).saturating_sub(table_area.height.into());
            right = start(self.column + 1)
                .saturating_sub(inner)
                .min(start(self.column));
        }

        let mut hits = self.hits.borrow_mut();
        hits.clear();
        hits.extend(setting_lines.iter().enumerate().filter_map(|(i, line)| {
            // O recuo (1) do bloco.
            let y = top_area.y + 1 + line;
            (y < top_area.bottom()).then(|| (Rect::new(area.x, y, area.width, 1), i, 0))
        }));
        for bot in 0..BOTS.len() {
            let Some(y) = (bot + 1).checked_sub(down) else {
                continue;
            };
            let y = table_area.y + y as u16;
            if y >= table_area.bottom() {
                break;
            }
            for (c, width) in widths.iter().enumerate() {
                // O recuo (1) do bloco.
                let from = (start(c) + 1).saturating_sub(right).max(1);
                let to = (start(c) + 1 + width).saturating_sub(right);
                let cell = Rect::new(
                    table_area.x + from as u16,
                    y,
                    to.saturating_sub(from) as u16,
                    1,
                );
                hits.push((cell.intersection(table_area), SETTINGS.len() + bot, c));
            }
        }

        frame.render_widget(
            Paragraph::new(top).block(Block::new().padding(Padding::new(1, 2, 1, 0))),
            top_area,
        );
        frame.render_widget(
            Paragraph::new(lines)
                .scroll((down as u16, right as u16))
                .block(Block::new().padding(Padding::new(1, 2, 0, 0))),
            table_area,
        );
    }
}

/// Os modelos do provedor do bot; `None` antes de a leitura começar.
fn models<'a>(bot: &TeamBot, choices: &'a Choices) -> Option<&'a TeamModels> {
    let provider = bot.provider.as_ref().or(choices.provider.as_ref())?;
    choices.team_models.get(provider)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::config::ConfigView;
    use crate::engine::agent::adapters::ProviderOption;
    use crate::engine::agent::{AccountOption, ModelOption};
    use crate::settings::ExtensionSettings;
    use crossterm::event::KeyModifiers;
    use ratatui::{Terminal, backend::TestBackend};

    fn choices() -> Choices {
        let models = TeamModels {
            options: vec![ModelOption {
                id: "opus".into(),
                label: "Opus".into(),
            }],
            ..TeamModels::default()
        };
        Choices {
            providers: vec![ProviderOption {
                id: "claude".into(),
                name: "Claude".into(),
                available: true,
            }],
            provider: Some("claude".into()),
            team_models: [("claude".to_string(), models)].into(),
            ..Choices::default()
        }
    }

    fn view() -> ConfigView {
        let account = |id: Option<&str>, label: &str| AccountOption {
            id: id.map(str::to_string),
            label: label.into(),
        };
        let mut view = ConfigView::default();
        view.open_agents(AgentPage::new(vec![ProviderAccounts {
            id: "claude".into(),
            name: "Claude".into(),
            installed: true,
            adds: true,
            accounts: vec![
                account(None, "Default · a@a.com"),
                account(Some(".claude-b"), "Pessoal · b@b.com"),
            ],
        }]));
        view
    }

    fn press(view: &mut ConfigView, settings: &mut AgentSettings, code: KeyCode) -> Outcome {
        view.handle_key(
            KeyEvent::new(code, KeyModifiers::NONE),
            settings,
            &mut ExtensionSettings::default(),
            &choices(),
        )
    }

    #[test]
    fn chat_switches_between_the_agent_and_the_team() {
        let (mut view, mut settings) = (view(), AgentSettings::default());
        assert_eq!(
            press(&mut view, &mut settings, KeyCode::Right),
            Outcome::Changed
        );
        assert!(settings.team_chat);
    }

    #[test]
    fn enter_modifies_the_provider_account_model_and_limit_of_a_bot() {
        let (mut view, mut settings) = (view(), AgentSettings::default());
        // O Analista, a segunda linha da tabela.
        for _ in 0..SETTINGS.len() + 1 {
            press(&mut view, &mut settings, KeyCode::Down);
        }
        // Sem o Enter, a seta só anda pelas colunas.
        press(&mut view, &mut settings, KeyCode::Right);
        assert!(settings.teams.is_empty());
        // Na Conta, o segundo passo é a depois da Default do provedor.
        for steps in [1, 2, 1, 2] {
            press(&mut view, &mut settings, KeyCode::Enter);
            for _ in 0..steps {
                assert_eq!(
                    press(&mut view, &mut settings, KeyCode::Right),
                    Outcome::Changed
                );
            }
            // O Esc termina a modificação, sem fechar a página.
            press(&mut view, &mut settings, KeyCode::Esc);
            press(&mut view, &mut settings, KeyCode::Right);
        }
        assert_eq!(
            settings.teams["analista"],
            TeamBot {
                provider: Some("claude".into()),
                account: Some(".claude-b".into()),
                model: Some("opus".into()),
                disabled: false,
                simultaneous: 3,
            }
        );
    }

    #[test]
    fn one_enter_on_active_turns_the_bot_off_and_on() {
        let (mut view, mut settings) = (view(), AgentSettings::default());
        for _ in 0..SETTINGS.len() {
            press(&mut view, &mut settings, KeyCode::Down);
        }
        for off in [true, false] {
            assert_eq!(
                press(&mut view, &mut settings, KeyCode::Enter),
                Outcome::Changed
            );
            assert_eq!(settings.team_bot(BOTS[0].id).disabled, off);
        }
    }

    #[test]
    fn each_bot_shows_its_options_side_by_side() {
        let view = view();
        let mut terminal = Terminal::new(TestBackend::new(110, 20)).unwrap();
        terminal
            .draw(|frame| {
                let (settings, extensions) = Default::default();
                view.draw(frame, frame.area(), &settings, &extensions, &choices())
            })
            .unwrap();
        let buffer = terminal.backend().buffer();
        let rows: Vec<String> = (0..20)
            .map(|y| (0..110).map(|x| buffer[(x, y)].symbol()).collect())
            .collect();
        assert!(rows[2].contains("Chat") && rows[2].contains("‹ Default ›"));
        assert!(rows[5].contains("Sub agentes") && rows[9].contains("Teams"));
        let words: Vec<&str> = rows[12].split_whitespace().collect();
        assert_eq!(
            words,
            [
                "Analista", "Sim", "Default", "(Claude)", "Default", "Opus", "1"
            ],
            "{rows:?}"
        );
    }
}
