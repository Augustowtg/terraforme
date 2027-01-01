//! A página do Agente, aberta pela linha Agente da Config (`Esc` volta): com
//! quem o chat fala (o agente ou o time da aba Teams), em quanto tempo o
//! Analista responde uma pergunta parada, a seção Sub agentes (o provedor e o
//! modelo deles; o `Enter` no Modelo abre o menu do `/model`, que é da
//! [`super::ConfigView`]), a seção Teams, uma tabela com um bot por linha e,
//! lado a lado, se ele está ativo, o provedor, a conta, o modelo e quantas
//! instâncias dele podem trabalhar ao mesmo tempo, e a seção Execuções, dos
//! agentes despachados ([`Executions`]). Em telas baixas, a página rola até a
//! linha em foco.
//!
//! Na tabela, as setas andam pelos valores; o `Enter` abre a modificação do
//! que está em foco, em que `←`/`→` trocam o valor e `Enter` ou `Esc`
//! terminam. No Ativo, o `Enter` (ou um clique) já troca o valor.

use std::cell::{Cell, RefCell};
use std::path::PathBuf;

use crossterm::event::{KeyCode, KeyEvent};
use ratatui::Frame;
use ratatui::layout::{Position, Rect};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;

use super::executions::{Executions, Key};
use super::teams::BOTS;
use super::{
    Choices, Field, Outcome, ProviderAccounts, TeamModels, change, cycle, cycle_model, field_label,
    field_row, model_label, shorten, value_label, with_list_state,
};
use crate::settings::{AgentSettings, TeamBot};
use crate::theme;

const HELP: &str =
    "↑/↓ escolher · ←/→ coluna ou alterar · Enter modificar · Shift+←/→ aba · Esc voltar";
const HELP_EDIT: &str = "←/→ trocar o valor · Enter/Esc terminar";
const HELP_NUMBER: &str = "Enter salvar · Esc cancelar";
/// As configurações acima da tabela.
const SETTINGS: [Field; 4] = [
    Field::TeamChat,
    Field::AutoAnswer,
    Field::SubagentProvider,
    Field::SubagentModel,
];
/// Onde começam as linhas da seção Execuções, depois dos bots.
const EXECUTIONS_START: usize = SETTINGS.len() + BOTS.len();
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
    executions: Executions,
    /// A linha em foco: as [`SETTINGS`], os [`BOTS`] e as [`Key::ALL`].
    row: usize,
    /// Posição em [`COLUMNS`].
    column: usize,
    /// O valor em foco na tabela está sendo modificado.
    editing: bool,
    /// A primeira linha da página à vista.
    scroll: Cell<usize>,
    /// As linhas (e, na tabela, as colunas) do último desenho, para o clique.
    hits: RefCell<Vec<(Rect, usize, usize)>>,
}

impl AgentPage {
    /// `orchestrator` é o `orchestrator.toml`, que a seção Execuções edita.
    pub fn new(accounts: Vec<ProviderAccounts>, orchestrator: Option<PathBuf>) -> Self {
        Self {
            accounts,
            executions: Executions::new(orchestrator),
            ..Self::default()
        }
    }

    pub fn help(&self) -> &'static str {
        if self.executions.editing() {
            HELP_NUMBER
        } else if self.editing {
            HELP_EDIT
        } else {
            HELP
        }
    }

    pub fn is_editing(&self) -> bool {
        self.editing || self.executions.editing()
    }

    /// Termina a modificação em andamento; `false` se não havia uma.
    pub fn stop_editing(&mut self) -> bool {
        self.executions.cancel() || std::mem::take(&mut self.editing)
    }

    /// O Modelo dos sub agentes está em foco.
    pub fn on_subagent_model(&self) -> bool {
        SETTINGS.get(self.row) == Some(&Field::SubagentModel)
    }

    /// O bot em foco (em [`BOTS`]); `None` fora da tabela.
    fn bot(&self) -> Option<usize> {
        self.row
            .checked_sub(SETTINGS.len())
            .filter(|bot| *bot < BOTS.len())
    }

    /// A configuração das Execuções em foco.
    fn execution(&self) -> Option<Key> {
        let i = self.row.checked_sub(EXECUTIONS_START)?;
        Key::ALL.get(i).copied()
    }

    pub fn handle_key(
        &mut self,
        key: KeyEvent,
        settings: &mut AgentSettings,
        choices: &Choices,
    ) -> Outcome {
        // O número em edição fica com as teclas, menos o Tab.
        if self.executions.editing() && key.code != KeyCode::Tab {
            self.executions.edit_key(key);
            return Outcome::Moved;
        }
        let step = match key.code {
            // A aba continua trocando com o Tab.
            KeyCode::Tab => {
                self.stop_editing();
                return Outcome::Ignored;
            }
            KeyCode::Up | KeyCode::Char('k') => {
                self.editing = false;
                self.row = self.row.saturating_sub(1);
                return Outcome::Moved;
            }
            KeyCode::Down | KeyCode::Char('j') => {
                self.editing = false;
                self.row = (self.row + 1).min(EXECUTIONS_START + Key::ALL.len() - 1);
                return Outcome::Moved;
            }
            KeyCode::Right | KeyCode::Char('l') => 1,
            KeyCode::Left | KeyCode::Char('h') => -1,
            KeyCode::Enter => 0,
            _ => return Outcome::Moved,
        };
        // As Execuções já ficam salvas no arquivo delas.
        if let Some(execution) = self.execution() {
            match step {
                0 => self.executions.activate(execution),
                _ => self.executions.change(execution, step as i64),
            }
            return Outcome::Moved;
        }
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

    /// Um clique numa configuração de cima troca o valor; numa das Execuções,
    /// é o `Enter`; num valor da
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
        let editing_number = self.executions.editing() && self.row == row;
        self.row = row;
        if editing_number {
            return Outcome::Moved;
        }
        self.executions.cancel();
        if let Some(execution) = self.execution() {
            self.editing = false;
            self.executions.activate(execution);
            return Outcome::Moved;
        }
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
            setting_lines.push(top.len());
            let value = value_label(*field, settings, choices);
            top.push(field_row(field_label(*field), value, i == self.row));
        }
        top.push(Line::default());
        top.push(Line::styled(" Teams", theme::section_title()));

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

        let mut title = Line::styled(" Execuções", theme::section_title());
        if let Some(error) = self.executions.error() {
            // Na linha do título, o erro não empurra as opções.
            title.push_span(Span::styled(format!("  {error}"), theme::error()));
        }
        let mut bottom = vec![Line::default(), title];
        let executions_line = bottom.len();
        bottom.extend(Key::ALL.iter().map(|key| {
            let focused = self.execution() == Some(*key);
            field_row(key.label(), self.executions.value(*key), focused)
        }));

        // Onde cada parte começa na página, depois de uma linha vazia.
        let table_start = 1 + top.len();
        let bottom_start = table_start + lines.len();
        let executions_start = bottom_start + executions_line;
        // Em telas pequenas, a página rola até a linha em foco e a tabela,
        // para o lado, até o valor em foco.
        let focus = match (self.bot(), self.row.checked_sub(EXECUTIONS_START)) {
            (Some(bot), _) => table_start + 1 + bot,
            (_, Some(i)) => executions_start + i,
            _ => 1 + setting_lines[self.row],
        };
        let height = usize::from(area.height);
        // Só rola quando a linha em foco sai da tela: um clique não move o que
        // está embaixo do mouse. Subindo, o título da parte também aparece.
        let end = bottom_start + bottom.len();
        let down = (self.scroll.get())
            .min(end.saturating_sub(height))
            .min(focus.saturating_sub(2))
            .max((focus + 1).saturating_sub(height));
        self.scroll.set(down);
        let start = |c: usize| first + widths[..c].iter().sum::<usize>();
        // O recuo (1) e a folga (2) da página.
        let inner = (area.width as usize).saturating_sub(3);
        let right = match self.bot() {
            Some(_) => start(self.column + 1)
                .saturating_sub(inner)
                .min(start(self.column)),
            None => 0,
        };

        // A linha `line` da página na tela, se está à vista.
        let y = |line: usize| {
            let y = line.checked_sub(down).filter(|y| *y < height)?;
            Some(area.y + y as u16)
        };
        let row_at = |line: usize| y(line).map(|y| Rect::new(area.x, y, area.width, 1));
        let mut hits = self.hits.borrow_mut();
        hits.clear();
        for (i, line) in setting_lines.iter().enumerate() {
            hits.extend(row_at(1 + line).map(|rect| (rect, i, 0)));
        }
        for i in 0..Key::ALL.len() {
            hits.extend(row_at(executions_start + i).map(|rect| (rect, EXECUTIONS_START + i, 0)));
        }
        for bot in 0..BOTS.len() {
            let Some(y) = y(table_start + 1 + bot) else {
                continue;
            };
            for (c, width) in widths.iter().enumerate() {
                let from = (start(c) + 1).saturating_sub(right).max(1);
                let to = (start(c) + 1 + width).saturating_sub(right);
                let cell = Rect::new(area.x + from as u16, y, to.saturating_sub(from) as u16, 1);
                hits.push((cell.intersection(area), SETTINGS.len() + bot, c));
            }
        }

        for (start, lines, right) in [
            (1, top, 0),
            (table_start, lines, right),
            (bottom_start, bottom, 0),
        ] {
            // Só as linhas da parte que estão à vista.
            let from = start.max(down);
            let to = (start + lines.len()).min(down + height);
            if from >= to {
                continue;
            }
            let part = Rect::new(
                area.x + 1,
                area.y + (from - down) as u16,
                inner as u16,
                (to - from) as u16,
            );
            let scroll = ((from - start) as u16, right as u16);
            frame.render_widget(Paragraph::new(lines).scroll(scroll), part);
        }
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
        view_with(None)
    }

    fn view_with(orchestrator: Option<PathBuf>) -> ConfigView {
        let account = |id: Option<&str>, label: &str| AccountOption {
            id: id.map(str::to_string),
            label: label.into(),
        };
        let mut view = ConfigView::default();
        let accounts = vec![ProviderAccounts {
            id: "claude".into(),
            name: "Claude".into(),
            installed: true,
            adds: true,
            accounts: vec![
                account(None, "Default · a@a.com"),
                account(Some(".claude-b"), "Pessoal · b@b.com"),
            ],
        }];
        view.open_agents(AgentPage::new(accounts, orchestrator));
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
    fn an_execution_setting_changes_and_is_saved_from_the_page() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("orchestrator.toml");
        std::fs::write(&path, "[global]\nmax_hops = 5 # cuidado com laços\n").unwrap();
        let (mut view, mut settings) = (view_with(Some(path.clone())), AgentSettings::default());
        let hops = Key::ALL.iter().position(|k| *k == Key::MaxHops).unwrap();
        for _ in 0..EXECUTIONS_START + hops {
            press(&mut view, &mut settings, KeyCode::Down);
        }
        press(&mut view, &mut settings, KeyCode::Right);
        let saved = || std::fs::read_to_string(&path).unwrap();
        assert!(saved().contains("max_hops = 6 # cuidado com laços"));

        // O Enter edita o número.
        for code in [KeyCode::Enter, KeyCode::Backspace, KeyCode::Char('8')] {
            press(&mut view, &mut settings, code);
        }
        press(&mut view, &mut settings, KeyCode::Enter);
        assert!(saved().contains("max_hops = 8 # cuidado com laços"));

        // Num terminal de 80x24 (20 linhas de conteúdo), a página rola até
        // a linha em foco.
        let mut terminal = Terminal::new(TestBackend::new(80, 20)).unwrap();
        terminal
            .draw(|frame| {
                let extensions = ExtensionSettings::default();
                view.draw(frame, frame.area(), &settings, &extensions, &choices())
            })
            .unwrap();
        let buffer = terminal.backend().buffer();
        let last: String = (0..80).map(|x| buffer[(x, 19)].symbol()).collect();
        assert!(last.contains("Máximo de saltos  ‹ 8 ›"), "{last}");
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
