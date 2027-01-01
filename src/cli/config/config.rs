//! Aba Config: as configurações do terra, em seções (como as seções Recentes
//! e Salvos do navegador de workspaces). Há a seção Agente e, dentro dela,
//! separadas por uma linha, a do Contexto e a do Consumo; embaixo, separada
//! do Agente, a seção Sub agentes (o provedor e o modelo deles, com os modelos
//! do provedor escolhido na hora), a seção Teams (o provedor e o modelo de
//! cada bot da aba Teams, com `←`/`→` no Bot trocando de bot) e a seção
//! Skills (as skills instaladas no agente); à direita
//! (embaixo, em telas estreitas), a seção Extensões.
//!
//! `↑`/`↓` escolhem a configuração e `←`/`→` ou `Enter` trocam o valor (nas
//! skills, passam de uma para outra, com os detalhes
//! embaixo; nos Sub agentes, o `Enter` abre o menu do `/model`; na Nova
//! conta, o `Enter` faz o login numa conta nova, como o `/new-login`, e em
//! Várias contas, um login atrás do outro); a tela principal salva e aplica
//! a mudança. `Shift+Tab` alterna entre o Agente e as Extensões. Nas
//! Extensões, a lista é paginada (como a dos modelos do `/model`, mas com
//! páginas): `↑`/`↓` escolhem, `←`/`→` trocam de página, `Espaço` (ou
//! `Enter`) liga ou desliga a extensão e o `c` instala e configura as
//! marcadas que faltam. Embaixo delas, a versão do terra.

use crossterm::event::{KeyCode, KeyEvent};
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::Modifier;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Padding, Paragraph};

use super::chat::compact_count;
use super::chat::model_menu::{self, ModelMenu};
use super::teams;
use crate::engine::agent::adapters::ProviderOption;
use crate::engine::agent::{AccountOption, Catalog, ModelInfo, ModelOption};
use crate::extension::Status;
use crate::settings::{
    AgentSettings, ContextSettings, DOCS_TAB, ExtensionMode, ExtensionSettings, Interface,
    StartMode, TeamBot,
};
use crate::theme::{self, Variant};

const HELP: &str =
    "↑/↓ escolher · ←/→ ou Enter alterar · Shift+Tab extensões · Tab trocar aba · Esc ir para Sair";
const HELP_MODEL: &str = "↑/↓ escolher · Enter selecionar · Esc fechar";
const HELP_EXTENSIONS: &str = "↑/↓ escolher · Espaço ativar/usar sempre/desativar · c configurar as marcadas · ←/→ página · Shift+Tab agente · Tab trocar aba · Esc ir para Sair";
/// Largura da coluna dos nomes das configurações.
const LABEL_WIDTH: usize = 18;
/// Extensões em cada página.
const PAGE: usize = 5;
/// Largura mínima da seção Extensões ao lado do Agente; com menos, ela fica
/// embaixo.
const EXTENSIONS_MIN_WIDTH: u16 = 40;
/// Largura máxima da descrição de uma skill.
const DETAIL_WIDTH: usize = 36;

/// Uma configuração que pode ser alterada.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Field {
    Provider,
    Account,
    AddAccount,
    AddAccounts,
    StartMode,
    Model,
    Interface,
    ContextDisplay,
    AutoCompact,
    Limit,
    CompactAt,
    UsageDisplay,
    TotalUsageDisplay,
    SubagentProvider,
    SubagentModel,
    /// O bot da aba Teams cujo provedor e modelo aparecem embaixo.
    TeamBot,
    TeamActive,
    TeamProvider,
    TeamModel,
    /// Em quantos minutos o Analista responde uma pergunta parada.
    AutoAnswer,
    /// A aba Docs aparece ou não.
    DocsTab,
    Skills,
}

const FIELDS: [Field; 22] = [
    Field::Provider,
    Field::Account,
    Field::AddAccount,
    Field::AddAccounts,
    Field::StartMode,
    Field::Model,
    Field::Interface,
    Field::ContextDisplay,
    Field::AutoCompact,
    Field::Limit,
    Field::CompactAt,
    Field::UsageDisplay,
    Field::TotalUsageDisplay,
    Field::SubagentProvider,
    Field::SubagentModel,
    Field::TeamBot,
    Field::TeamActive,
    Field::TeamProvider,
    Field::TeamModel,
    Field::AutoAnswer,
    Field::DocsTab,
    Field::Skills,
];
/// Onde começa a seção Contexto em [`FIELDS`].
const CONTEXT_START: usize = 7;
/// Onde começa a seção Consumo em [`FIELDS`].
const USAGE_START: usize = 11;
/// Onde começa a seção Sub agentes em [`FIELDS`].
const SUBAGENTS_START: usize = 13;
/// Onde começa a seção Teams em [`FIELDS`].
const TEAMS_START: usize = 15;
/// Onde começa a seção Skills em [`FIELDS`].
const SKILLS_START: usize = 21;

/// As opções que vêm do provedor: os provedores conhecidos (e o `id` do que
/// o chat usa), contas e modelos (e o catálogo, para o menu do `/model`), e
/// o limite de contexto do modelo (para mostrar em tokens o ponto de
/// compactar). E as extensões do registro e as skills.
#[derive(Debug, Default, Clone)]
pub struct Choices {
    pub providers: Vec<ProviderOption>,
    pub provider: Option<String>,
    pub accounts: Vec<AccountOption>,
    pub models: Vec<ModelOption>,
    /// O provedor dos sub agentes não é o do chat: `subagent_models` são os
    /// modelos dele (senão valem os `models` e o catálogo do chat).
    pub subagent_other: bool,
    pub subagent_models: Vec<ModelOption>,
    /// Os modelos deles ainda estão carregando, ou não deu para lê-los.
    pub subagent_loading: bool,
    pub subagent_failed: bool,
    /// O bot da seção Teams em foco (em [`teams::BOTS`]) e os modelos do
    /// provedor dele.
    pub team_bot: usize,
    pub team_models: Vec<ModelOption>,
    /// Os modelos do bot ainda estão carregando, ou não deu para lê-los.
    pub team_loading: bool,
    pub team_failed: bool,
    pub catalog: Option<Catalog>,
    pub context_window: u64,
    pub extensions: Vec<ExtensionOption>,
    pub skills: Vec<SkillInfo>,
    /// A versão nova do terra, quando há uma release mais nova que a atual.
    pub update: Option<String>,
}

/// Uma skill instalada no agente: de onde vem (ex.: `Claude · plugin`) e o
/// que ela faz.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkillInfo {
    pub name: String,
    pub origin: String,
    pub description: String,
}

/// Uma extensão que pode ser ativada na seção Extensões.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExtensionOption {
    pub id: String,
    pub name: String,
    pub description: String,
    pub homepage: String,
    pub status: Status,
}

/// O que a Config fez com uma tecla.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Ignored,
    Moved,
    /// Um valor do Agente mudou: salvar e aplicar.
    Changed,
    /// Uma extensão foi ligada ou desligada: salvar e aplicar.
    ExtensionsChanged,
    /// Pediu para adicionar uma conta ao provedor (o `/new-login`).
    AddAccount,
    /// Pediu para adicionar várias contas, um login atrás do outro.
    AddAccounts,
    /// Pediu para instalar e configurar as extensões marcadas que faltam.
    SetupExtensions,
}

/// A seção em foco.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
enum Section {
    #[default]
    Agent,
    Extensions,
}

#[derive(Default)]
pub struct ConfigView {
    section: Section,
    /// Posição em [`FIELDS`].
    focus: usize,
    /// Posição na lista das extensões.
    extension: usize,
    /// A skill em foco.
    skill: usize,
    /// O bot da seção Teams em foco (em [`teams::BOTS`]).
    team_bot: usize,
    /// O menu do `/model` dos sub agentes, quando aberto.
    model_menu: Option<ModelMenu>,
    /// Como terminou o último pedido de configurar as extensões.
    notice: Option<String>,
}

impl ConfigView {
    pub fn help(&self) -> &'static str {
        if self.model_menu.is_some() {
            return HELP_MODEL;
        }
        match self.section {
            Section::Agent => HELP,
            Section::Extensions => HELP_EXTENSIONS,
        }
    }

    pub fn team_bot(&self) -> usize {
        self.team_bot
    }

    pub fn set_notice(&mut self, notice: String) {
        self.notice = Some(notice);
    }

    pub fn handle_key(
        &mut self,
        key: KeyEvent,
        settings: &mut AgentSettings,
        extensions: &mut ExtensionSettings,
        choices: &Choices,
    ) -> Outcome {
        self.notice = None;
        // O menu, aberto, fica com todas as teclas.
        if let Some(menu) = &mut self.model_menu {
            return match menu.handle_key(key, choices.catalog.as_ref()) {
                model_menu::Outcome::Handled => Outcome::Moved,
                model_menu::Outcome::Close => {
                    self.model_menu = None;
                    Outcome::Moved
                }
                model_menu::Outcome::Chosen { model, .. } => {
                    self.model_menu = None;
                    settings.subagent_model = Some(model);
                    Outcome::Changed
                }
                model_menu::Outcome::Unset(_) => {
                    self.model_menu = None;
                    settings.subagent_model = None;
                    Outcome::Changed
                }
            };
        }
        if key.code == KeyCode::BackTab {
            self.section = match self.section {
                Section::Agent => Section::Extensions,
                Section::Extensions => Section::Agent,
            };
            return Outcome::Moved;
        }
        if self.section == Section::Extensions {
            return self.handle_extension_key(key, extensions, &choices.extensions);
        }
        let last = FIELDS.len() - 1;
        let changes = matches!(
            key.code,
            KeyCode::Right
                | KeyCode::Left
                | KeyCode::Enter
                | KeyCode::Char('l')
                | KeyCode::Char('h')
        );
        if FIELDS[self.focus] == Field::Skills && changes {
            let len = choices.skills.len().max(1);
            let step = if matches!(key.code, KeyCode::Left | KeyCode::Char('h')) {
                -1
            } else {
                1
            };
            self.skill = cycle(self.skill.min(len - 1), len, step);
            return Outcome::Moved;
        }
        if FIELDS[self.focus] == Field::TeamBot && changes {
            let step = if matches!(key.code, KeyCode::Left | KeyCode::Char('h')) {
                -1
            } else {
                1
            };
            self.team_bot = cycle(self.team_bot, teams::BOTS.len(), step);
            return Outcome::Moved;
        }
        let add = match FIELDS[self.focus] {
            Field::AddAccount => Some(Outcome::AddAccount),
            Field::AddAccounts => Some(Outcome::AddAccounts),
            _ => None,
        };
        if let Some(add) = add.filter(|_| changes) {
            // Só o Enter (ou →) faz o login; o ← não faz nada.
            let adds = !matches!(key.code, KeyCode::Left | KeyCode::Char('h'));
            return if adds && can_add_account(choices) {
                add
            } else {
                Outcome::Moved
            };
        }
        if FIELDS[self.focus] == Field::SubagentModel
            && key.code == KeyCode::Enter
            && !choices.subagent_other
        {
            let mut menu =
                ModelMenu::subagents(settings.subagent_model.clone(), choices.catalog.as_ref());
            menu.sync(choices.catalog.as_ref());
            self.model_menu = Some(menu);
            return Outcome::Moved;
        }
        match key.code {
            KeyCode::Up | KeyCode::Char('k') => self.focus = self.focus.saturating_sub(1),
            KeyCode::Down | KeyCode::Char('j') => self.focus = (self.focus + 1).min(last),
            KeyCode::Right | KeyCode::Enter | KeyCode::Char('l') => {
                change(FIELDS[self.focus], settings, choices, 1);
                return Outcome::Changed;
            }
            KeyCode::Left | KeyCode::Char('h') => {
                change(FIELDS[self.focus], settings, choices, -1);
                return Outcome::Changed;
            }
            _ => return Outcome::Ignored,
        }
        Outcome::Moved
    }

    /// `↑`/`↓` andam pela lista (trocando de página), `←`/`→` trocam de
    /// página e `Espaço`/`Enter` passam de inativa para ativa nesta conta,
    /// usar sempre e inativa de novo. Uma extensão que não está instalada
    /// também é marcada: ela só vale depois de instalada, o que o `c` faz
    /// com todas as marcadas que faltam.
    fn handle_extension_key(
        &mut self,
        key: KeyEvent,
        settings: &mut ExtensionSettings,
        options: &[ExtensionOption],
    ) -> Outcome {
        let Some(last) = options.len().checked_sub(1) else {
            return match key.code {
                KeyCode::Tab | KeyCode::Esc => Outcome::Ignored,
                _ => Outcome::Moved,
            };
        };
        self.extension = self.extension.min(last);
        let page = self.extension / PAGE;
        let pages = last / PAGE;
        match key.code {
            KeyCode::Up | KeyCode::Char('k') => self.extension = self.extension.saturating_sub(1),
            KeyCode::Down | KeyCode::Char('j') => self.extension = (self.extension + 1).min(last),
            KeyCode::Left | KeyCode::Char('h') => {
                self.extension = page.saturating_sub(1) * PAGE;
            }
            KeyCode::Right | KeyCode::Char('l') => {
                self.extension = ((page + 1).min(pages) * PAGE).min(last);
            }
            KeyCode::Char(' ') | KeyCode::Enter => {
                settings.toggle(&options[self.extension].id);
                return Outcome::ExtensionsChanged;
            }
            KeyCode::Char('c') => return Outcome::SetupExtensions,
            _ => return Outcome::Ignored,
        }
        Outcome::Moved
    }

    pub fn draw(
        &self,
        frame: &mut Frame,
        area: Rect,
        settings: &AgentSettings,
        extensions: &ExtensionSettings,
        choices: &Choices,
    ) {
        let mut lines = vec![Line::styled(" Agente", theme::section_title())];
        let agent_focus = self.section == Section::Agent;
        let row = |i: usize, field: Field| {
            let value = value_label(field, settings, choices);
            field_row(field_label(field), value, agent_focus && i == self.focus)
        };
        let rows = |range: std::ops::Range<usize>| -> Vec<Line> {
            range.map(|i| row(i, FIELDS[i])).collect()
        };
        lines.extend(rows(0..CONTEXT_START));
        let context = rows(CONTEXT_START..USAGE_START);
        let usage = rows(USAGE_START..SUBAGENTS_START);
        let subagents = rows(SUBAGENTS_START..TEAMS_START);
        let team = rows(TEAMS_START..SKILLS_START);
        // A linha vai só até onde vai a seção, e não a tela inteira.
        let width = lines
            .iter()
            .chain(&context)
            .chain(&usage)
            .chain(&subagents)
            .chain(&team)
            .map(Line::width)
            .max();
        lines.push(separator(width.unwrap_or(0)));
        lines.push(Line::styled(" Contexto", theme::section_title()));
        lines.extend(context);
        lines.push(separator(width.unwrap_or(0)));
        lines.push(Line::styled(" Consumo", theme::section_title()));
        lines.extend(usage);
        lines.push(separator(width.unwrap_or(0)));
        lines.push(Line::styled(" Sub agentes", theme::section_title()));
        lines.extend(subagents);
        lines.push(separator(width.unwrap_or(0)));
        lines.push(Line::styled(" Teams", theme::section_title()));
        lines.extend(team);

        let skill_lines = self.skill_lines(
            &choices.skills,
            agent_focus && FIELDS[self.focus] == Field::Skills,
        );
        let width = width.max(skill_lines.iter().map(Line::width).max());
        lines.push(Line::default());
        lines.extend(skill_lines);

        let mut extension_lines = self.extension_lines(extensions, &choices.extensions);
        extension_lines.push(Line::default());
        extension_lines.extend(version_lines(choices.update.as_deref()));
        // A seção Agente com o recuo (1) e a folga (2) do bloco.
        let agent_width = width.unwrap_or(0) as u16 + 3;
        let (agent_area, extensions_area) = if area.width >= agent_width + EXTENSIONS_MIN_WIDTH {
            let [left, right] =
                Layout::horizontal([Constraint::Length(agent_width), Constraint::Fill(1)])
                    .areas(area);
            (left, right)
        } else {
            let [top, bottom] = Layout::vertical([
                Constraint::Length(lines.len() as u16 + 1),
                Constraint::Fill(1),
            ])
            .areas(area);
            (top, bottom)
        };
        // Em telas baixas, a seção rola até a configuração em foco (ex.: as
        // Skills, a última), que senão ficaria fora da tela.
        let scroll = agent_scroll(&lines, agent_area.height.saturating_sub(1));
        frame.render_widget(
            Paragraph::new(lines)
                .scroll((scroll, 0))
                .block(Block::new().padding(Padding::new(1, 2, 1, 0))),
            agent_area,
        );
        frame.render_widget(
            Paragraph::new(extension_lines).block(Block::new().padding(Padding::new(1, 2, 1, 0))),
            extensions_area,
        );
        if let Some(menu) = &self.model_menu {
            // Como o do chat, mas acima do pé da aba.
            let bottom = Rect {
                y: area.bottom(),
                height: 0,
                ..area
            };
            let label = |m: &ModelInfo| {
                choices
                    .models
                    .iter()
                    .find(|o| o.id == m.id)
                    .map_or_else(|| m.label.clone(), |o| o.label.clone())
            };
            menu.draw(frame, bottom, choices.catalog.as_ref(), &label);
        }
    }

    /// A seção Skills: a skill em foco, `‹ nome · 1/3 ›`, com de onde vem e
    /// o que ela faz.
    fn skill_lines(&self, skills: &[SkillInfo], focused: bool) -> Vec<Line<'static>> {
        let mut lines = vec![Line::styled(" Skills", theme::section_title())];
        let label = field_label(Field::Skills);
        let Some(last) = skills.len().checked_sub(1) else {
            lines.push(field_row(label, "Nenhuma".to_string(), focused));
            return lines;
        };
        let current = self.skill.min(last);
        let skill = &skills[current];
        let position = format!("{} · {}/{}", skill.name, current + 1, skills.len());
        lines.extend([
            field_row(label, position, focused),
            info_row("Origem", Span::styled(skill.origin.clone(), theme::text())),
            info_row(
                "Descrição",
                Span::styled(shorten(&skill.description, DETAIL_WIDTH), theme::muted()),
            ),
        ]);
        lines
    }

    /// A seção Extensões: a página da extensão em foco, como a lista do
    /// `/model` (`1. RTK - descrição`), com `[x]` nas ativas nesta conta e
    /// `[*]` nas de usar sempre, os detalhes da
    /// que está em foco e a página.
    fn extension_lines(
        &self,
        settings: &ExtensionSettings,
        options: &[ExtensionOption],
    ) -> Vec<Line<'static>> {
        let mut lines = vec![Line::styled(" Extensões", theme::section_title())];
        if options.is_empty() {
            lines.push(Line::styled(
                "  Nenhuma extensão disponível.",
                theme::muted(),
            ));
            return lines;
        }
        let focused = self.section == Section::Extensions;
        let current = self.extension.min(options.len() - 1);
        let page = current / PAGE;
        let pages = options.len().div_ceil(PAGE);
        for (i, option) in options.iter().enumerate().skip(page * PAGE).take(PAGE) {
            let enabled = settings.is_enabled(&option.id);
            let check = match settings.mode(&option.id) {
                ExtensionMode::Off => "[ ]",
                ExtensionMode::Account => "[x]",
                ExtensionMode::Always => "[*]",
            };
            let mut text = format!("{}. {} - {}", i + 1, option.name, option.description);
            if !option.status.is_installed() {
                text.push_str(" (indisponível)");
            }
            lines.push(if focused && i == current {
                Line::from(vec![
                    Span::raw(format!("{} ", theme::FOCUS_MARKER)),
                    Span::raw(format!("{check} {text}")),
                ])
                .style(theme::variant(Variant::Success).add_modifier(Modifier::BOLD))
            } else {
                let check_style = if enabled {
                    theme::variant(Variant::Success)
                } else {
                    theme::muted()
                };
                let text_style = if option.status.is_installed() {
                    theme::text()
                } else {
                    theme::muted()
                };
                Line::from(vec![
                    Span::raw("  "),
                    Span::styled(check, check_style),
                    Span::styled(format!(" {text}"), text_style),
                ])
            });
        }
        lines.push(Line::styled(
            format!("  ‹ Página {}/{pages} ›", page + 1),
            theme::muted(),
        ));
        lines.push(Line::default());

        let option = &options[current];
        let state = match settings.mode(&option.id) {
            ExtensionMode::Off => Span::styled("inativa", theme::muted()),
            ExtensionMode::Account => {
                Span::styled("ativa nesta conta", theme::variant(Variant::Success))
            }
            ExtensionMode::Always => Span::styled(
                "usar sempre (em todas as contas)",
                theme::variant(Variant::Success),
            ),
        };
        let status = match &option.status {
            Status::Installed { version: Some(v) } => {
                Span::styled(format!("{} {v} · ", option.name), theme::text())
            }
            Status::Installed { version: None } => {
                Span::styled(format!("{} · ", option.name), theme::text())
            }
            Status::Missing => Span::styled(
                format!("{} indisponível (não instalada) · ", option.name),
                theme::error(),
            ),
        };
        lines.push(Line::from(vec![Span::raw("  "), status, state]));
        lines.push(Line::styled(
            format!("  {}", option.homepage),
            theme::path(),
        ));
        let hint = match &self.notice {
            Some(notice) => notice.as_str(),
            None => "c instala e configura as marcadas que faltam",
        };
        lines.push(Line::styled(format!("  {hint}"), theme::muted()));
        lines
    }
}

/// A seção Terraforme: a versão do terra, a release nova (quando há uma) e o
/// executável que está rodando.
fn version_lines(update: Option<&str>) -> Vec<Line<'static>> {
    let mut lines = vec![
        Line::styled(" Terraforme", theme::section_title()),
        info_row(
            "Versão",
            Span::styled(crate::upgrade::current(), theme::text()),
        ),
    ];
    if let Some(version) = update {
        lines.push(info_row(
            "Nova versão",
            Span::styled(
                format!("{version} · aba Atualização ou terra upgrade"),
                theme::variant(Variant::Success),
            ),
        ));
    }
    if let Ok(exe) = std::env::current_exe() {
        lines.push(info_row(
            "Executável",
            Span::styled(exe.display().to_string(), theme::path()),
        ));
    }
    lines
}

fn field_label(field: Field) -> &'static str {
    match field {
        Field::Provider => "Provedor",
        Field::Account => "Conta",
        Field::AddAccount => "Nova conta",
        Field::AddAccounts => "Várias contas",
        Field::StartMode => "Modo inicial",
        Field::Model => "Modelo",
        Field::SubagentProvider => "Provedor",
        Field::SubagentModel => "Modelo",
        Field::TeamBot => "Bot",
        Field::TeamActive => "Ativo",
        Field::TeamProvider => "Provedor",
        Field::TeamModel => "Modelo",
        Field::AutoAnswer => "Analista responde",
        Field::DocsTab => "Aba Docs",
        Field::Interface => "Interface",
        Field::ContextDisplay => "Display",
        Field::AutoCompact => "Auto compactação",
        Field::Limit => "Limite de tokens",
        Field::CompactAt => "Compactar em",
        Field::UsageDisplay => "Display",
        Field::TotalUsageDisplay => "Consumo geral",
        Field::Skills => "Instaladas",
    }
}

fn value_label(field: Field, settings: &AgentSettings, choices: &Choices) -> String {
    let models = &choices.models;
    match field {
        Field::Provider => {
            let id = settings.provider.as_ref().or(choices.provider.as_ref());
            match choices.providers.iter().find(|p| Some(&p.id) == id) {
                Some(p) if p.available => format!("{} · disponível", p.name),
                Some(p) => format!("{} · não encontrado", p.name),
                None => id.cloned().unwrap_or_else(|| "Nenhum".to_string()),
            }
        }
        Field::Account => choices
            .accounts
            .iter()
            .find(|a| a.id == settings.account)
            .map_or_else(
                || {
                    settings
                        .account
                        .clone()
                        .unwrap_or_else(|| "Default".to_string())
                },
                |a| a.label.clone(),
            ),
        Field::AddAccount => if can_add_account(choices) {
            "+ Adicionar conta (Enter)"
        } else {
            "Este provedor não tem outras contas"
        }
        .to_string(),
        Field::AddAccounts => if can_add_account(choices) {
            "+ Adicionar várias (Enter)"
        } else {
            "Este provedor não tem outras contas"
        }
        .to_string(),
        Field::StartMode => settings.start_mode.label().to_string(),
        Field::Interface => settings.interface.label().to_string(),
        Field::ContextDisplay => if settings.context.visible {
            "Visível"
        } else {
            "Oculto"
        }
        .to_string(),
        Field::UsageDisplay => if settings.usage.visible {
            "Visível"
        } else {
            "Oculto"
        }
        .to_string(),
        Field::TotalUsageDisplay => if settings.usage.total_visible {
            "Visível"
        } else {
            "Oculto"
        }
        .to_string(),
        Field::AutoCompact => if settings.context.auto_compact {
            "Sim"
        } else {
            "Não"
        }
        .to_string(),
        Field::Limit => match settings.context.limit {
            None => format!("Do modelo · {}", compact_count(choices.context_window)),
            Some(limit) => compact_count(limit),
        },
        Field::CompactAt => {
            let context = settings.context;
            let tokens = context.compact_tokens(choices.context_window);
            format!("{}% · {} tokens", context.compact_at, compact_count(tokens))
        }
        Field::Skills => String::new(),
        Field::Model => model_label(&settings.model, models),
        Field::SubagentProvider => {
            let id = settings
                .subagent_provider
                .as_ref()
                .or(choices.provider.as_ref());
            choices
                .providers
                .iter()
                .find(|p| Some(&p.id) == id)
                .map_or_else(|| "Padrão".to_string(), |p| p.name.clone())
        }
        Field::SubagentModel => with_list_state(
            model_label(&settings.subagent_model, subagent_models(choices)),
            choices.subagent_loading,
            choices.subagent_failed,
        ),
        Field::TeamBot => teams::BOTS[choices.team_bot].name.to_string(),
        Field::TeamActive => if team_bot(settings, choices).disabled {
            "Não"
        } else {
            "Sim"
        }
        .to_string(),
        Field::AutoAnswer => match settings.auto_answer_minutes() {
            0 => "Nunca".to_string(),
            m => format!("{m} min"),
        },
        Field::DocsTab => if settings.docs_tab_off() {
            "Não"
        } else {
            "Sim"
        }
        .to_string(),
        Field::TeamProvider => {
            let bot = team_bot(settings, choices);
            choices
                .providers
                .iter()
                .find(|p| bot.provider.as_ref() == Some(&p.id))
                .map_or_else(|| "Do chat".to_string(), |p| p.name.clone())
        }
        Field::TeamModel => {
            let bot = team_bot(settings, choices);
            let claude = bot.provider.as_ref().or(choices.provider.as_ref());
            let default = teams::BOTS[choices.team_bot]
                .model
                .filter(|_| claude.is_some_and(|p| p == "claude"))
                .map(str::to_string);
            with_list_state(
                model_label(&bot.model.or(default), &choices.team_models),
                choices.team_loading,
                choices.team_failed,
            )
        }
    }
}

/// O nome do modelo, com o aviso de que a lista está carregando ou falhou.
fn with_list_state(label: String, loading: bool, failed: bool) -> String {
    if loading {
        format!("{label} · carregando os modelos…")
    } else if failed {
        format!("{label} · sem a lista de modelos (entrou na conta?)")
    } else {
        label
    }
}

/// Os modelos que os sub agentes podem usar: os do provedor deles.
fn subagent_models(choices: &Choices) -> &[ModelOption] {
    if choices.subagent_other {
        &choices.subagent_models
    } else {
        &choices.models
    }
}

/// O provedor e o modelo do bot da seção Teams em foco.
fn team_bot(settings: &AgentSettings, choices: &Choices) -> TeamBot {
    settings.team_bot(teams::BOTS[choices.team_bot].id)
}

/// O provedor tem contas (e, então, o `/new-login`).
fn can_add_account(choices: &Choices) -> bool {
    !choices.accounts.is_empty()
}

/// O nome do modelo escolhido; `None` é o Padrão.
fn model_label(model: &Option<String>, models: &[ModelOption]) -> String {
    match model {
        None => "Padrão".to_string(),
        Some(id) => models
            .iter()
            .find(|m| &m.id == id)
            .map_or_else(|| id.clone(), |m| m.label.clone()),
    }
}

/// Avança (`step = 1`) ou volta (`-1`) o valor, dando a volta no fim.
fn change(field: Field, settings: &mut AgentSettings, choices: &Choices, step: isize) {
    let models = &choices.models;
    match field {
        Field::Provider => {
            let ids: Vec<&String> = choices.providers.iter().map(|p| &p.id).collect();
            if ids.is_empty() {
                return;
            }
            let current = settings.provider.as_ref().or(choices.provider.as_ref());
            let i = ids.iter().position(|id| Some(*id) == current).unwrap_or(0);
            let next = ids[cycle(i, ids.len(), step)].clone();
            if Some(&next) != current {
                // A conta, os modelos e o esforço são ids do provedor
                // anterior: voltam para o padrão do novo.
                settings.account = None;
                settings.model = None;
                settings.effort = None;
                settings.subagent_model = None;
            }
            settings.provider = Some(next);
        }
        Field::SubagentProvider => {
            let ids: Vec<&String> = choices.providers.iter().map(|p| &p.id).collect();
            if ids.is_empty() {
                return;
            }
            let current = settings
                .subagent_provider
                .as_ref()
                .or(choices.provider.as_ref());
            let i = ids.iter().position(|id| Some(*id) == current).unwrap_or(0);
            let next = ids[cycle(i, ids.len(), step)].clone();
            if Some(&next) != current {
                // O modelo é um id do provedor anterior.
                settings.subagent_model = None;
            }
            settings.subagent_provider = Some(next);
        }
        Field::TeamProvider => {
            // "Do chat" (None) e depois os provedores.
            let options: Vec<Option<String>> = std::iter::once(None)
                .chain(choices.providers.iter().map(|p| Some(p.id.clone())))
                .collect();
            let id = teams::BOTS[choices.team_bot].id;
            let bot = settings
                .teams
                .entry(id.to_string())
                .or_insert_with(|| TeamBot::default_for(id));
            let i = options.iter().position(|p| *p == bot.provider).unwrap_or(0);
            bot.provider = options[cycle(i, options.len(), step)].clone();
            // O modelo é um id do provedor anterior.
            bot.model = None;
        }
        // Sem a lista, trocar só apagaria o modelo salvo.
        Field::TeamModel if choices.team_loading => {}
        Field::TeamModel => {
            let id = teams::BOTS[choices.team_bot].id;
            let bot = settings
                .teams
                .entry(id.to_string())
                .or_insert_with(|| TeamBot::default_for(id));
            cycle_model(&mut bot.model, &choices.team_models, step);
        }
        Field::TeamActive => {
            let id = teams::BOTS[choices.team_bot].id;
            let bot = settings
                .teams
                .entry(id.to_string())
                .or_insert_with(|| TeamBot::default_for(id));
            bot.disabled = !bot.disabled;
        }
        Field::AutoAnswer => {
            let all = AgentSettings::AUTO_ANSWER;
            let at = settings.auto_answer_minutes();
            let i = all.iter().position(|m| *m == at).unwrap_or(0);
            settings.auto_answer = Some(all[cycle(i, all.len(), step)]);
        }
        Field::DocsTab => {
            let bot = settings.teams.entry(DOCS_TAB.to_string()).or_default();
            bot.disabled = !bot.disabled;
        }
        Field::TeamBot => {}
        Field::Account => {
            // Sem contas do provedor, só a Default.
            let mut options: Vec<Option<String>> =
                choices.accounts.iter().map(|a| a.id.clone()).collect();
            if options.is_empty() {
                options.push(None);
            }
            let i = options
                .iter()
                .position(|a| *a == settings.account)
                .unwrap_or(0);
            settings.account = options[cycle(i, options.len(), step)].clone();
        }
        Field::AddAccount | Field::AddAccounts => {}
        Field::StartMode => {
            let all = StartMode::ALL;
            let i = all
                .iter()
                .position(|m| *m == settings.start_mode)
                .unwrap_or(0);
            settings.start_mode = all[cycle(i, all.len(), step)];
        }
        Field::Interface => {
            let all = Interface::ALL;
            let i = all
                .iter()
                .position(|m| *m == settings.interface)
                .unwrap_or(0);
            settings.interface = all[cycle(i, all.len(), step)];
        }
        Field::ContextDisplay => settings.context.visible = !settings.context.visible,
        Field::UsageDisplay => settings.usage.visible = !settings.usage.visible,
        Field::TotalUsageDisplay => {
            settings.usage.total_visible = !settings.usage.total_visible;
        }
        Field::AutoCompact => settings.context.auto_compact = !settings.context.auto_compact,
        Field::Limit => {
            // Do modelo (None) e depois os limites fixos. Um valor do arquivo
            // fora da lista volta para o do modelo.
            let options: Vec<Option<u64>> = std::iter::once(None)
                .chain(ContextSettings::LIMITS.map(Some))
                .collect();
            let limit = &mut settings.context.limit;
            let i = options.iter().position(|l| l == limit).unwrap_or(0);
            *limit = options[cycle(i, options.len(), step)];
        }
        Field::CompactAt => {
            let all = ContextSettings::COMPACT_AT;
            let at = &mut settings.context.compact_at;
            let i = all.iter().position(|p| p == at).unwrap_or(0);
            *at = all[cycle(i, all.len(), step)];
        }
        Field::Model => cycle_model(&mut settings.model, models, step),
        // Sem a lista, trocar só apagaria o modelo salvo.
        Field::SubagentModel if choices.subagent_loading => {}
        Field::SubagentModel => {
            cycle_model(&mut settings.subagent_model, subagent_models(choices), step);
        }
        // Fica com a Config, que passa de uma skill para outra.
        Field::Skills => {}
    }
}

/// Padrão (None) e depois os modelos do provedor.
fn cycle_model(model: &mut Option<String>, models: &[ModelOption], step: isize) {
    let options: Vec<Option<String>> = std::iter::once(None)
        .chain(models.iter().map(|m| Some(m.id.clone())))
        .collect();
    let i = options.iter().position(|m| m == model).unwrap_or(0);
    *model = options[cycle(i, options.len(), step)].clone();
}

fn cycle(index: usize, len: usize, step: isize) -> usize {
    (index as isize + step).rem_euclid(len as isize) as usize
}

/// `text` com no máximo `width` caracteres, terminando em `…` quando corta.
fn shorten(text: &str, width: usize) -> String {
    if text.chars().count() <= width {
        return text.to_string();
    }
    let mut short: String = text.chars().take(width - 1).collect();
    short.push('…');
    short
}

/// A linha que separa as seções, com `width` colunas.
/// Quanto rolar a seção Agente, com `height` linhas, para caberem a linha em
/// foco e as duas de detalhes embaixo dela (nas skills).
fn agent_scroll(lines: &[Line], height: u16) -> u16 {
    let Some(focus) = lines.iter().position(|l| l.style == theme::focused()) else {
        return 0;
    };
    let end = (focus + 3).min(lines.len());
    end.saturating_sub(height as usize).min(focus) as u16
}

fn separator(width: usize) -> Line<'static> {
    Line::styled(
        format!(" {}", "─".repeat(width.saturating_sub(1))),
        theme::border(),
    )
}

fn label_span(label: &str) -> String {
    format!("{label:<LABEL_WIDTH$}")
}

/// Uma informação que não muda pela Config.
fn info_row(label: &str, value: Span<'static>) -> Line<'static> {
    Line::from(vec![
        Span::raw("  "),
        Span::styled(label_span(label), theme::muted()),
        value,
    ])
}

/// Uma configuração; em foco, com o marcador, o destaque e `‹ valor ›`.
fn field_row(label: &str, value: String, focused: bool) -> Line<'static> {
    if focused {
        Line::from(vec![
            Span::raw(format!("{} ", theme::FOCUS_MARKER)),
            Span::raw(label_span(label)),
            Span::raw(format!("‹ {value} ›")),
        ])
        .style(theme::focused())
    } else {
        Line::from(vec![
            Span::raw("  "),
            Span::styled(label_span(label), theme::text()),
            Span::styled(format!("  {value}"), theme::path()),
        ])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::agent::PermissionMode;
    use crossterm::event::KeyModifiers;
    use ratatui::{Terminal, backend::TestBackend};

    fn choices() -> Choices {
        Choices {
            subagent_other: false,
            subagent_models: Vec::new(),
            subagent_loading: false,
            subagent_failed: false,
            team_bot: 0,
            team_models: Vec::new(),
            team_loading: false,
            team_failed: false,
            providers: vec![
                ProviderOption {
                    id: "claude".into(),
                    name: "Claude".into(),
                    available: true,
                },
                ProviderOption {
                    id: "antigravity".into(),
                    name: "Antigravity".into(),
                    available: false,
                },
            ],
            provider: Some("claude".into()),
            accounts: vec![
                AccountOption {
                    id: None,
                    label: "Default · eu@gmail.com".into(),
                },
                AccountOption {
                    id: Some(".claude-empresa".into()),
                    label: "Trabalho · eu@empresa.com (Empresa)".into(),
                },
            ],
            models: ["opus", "haiku"]
                .iter()
                .map(|id| ModelOption {
                    id: id.to_string(),
                    label: id.to_uppercase(),
                })
                .collect(),
            catalog: None,
            context_window: 200_000,
            extensions: Vec::new(),
            skills: Vec::new(),
            update: None,
        }
    }

    fn press(view: &mut ConfigView, settings: &mut AgentSettings, code: KeyCode) -> Outcome {
        view.handle_key(
            KeyEvent::new(code, KeyModifiers::NONE),
            settings,
            &mut ExtensionSettings::default(),
            &choices(),
        )
    }

    fn extension_options(n: usize) -> Vec<ExtensionOption> {
        (1..=n)
            .map(|i| ExtensionOption {
                id: format!("ext{i}"),
                name: format!("Ext{i}"),
                description: format!("faz {i}"),
                homepage: format!("https://ext{i}"),
                status: if i == 2 {
                    Status::Missing
                } else {
                    Status::Installed {
                        version: Some("1.0".into()),
                    }
                },
            })
            .collect()
    }

    #[test]
    fn shift_tab_moves_to_extensions_where_space_toggles_and_arrows_page() {
        let mut view = ConfigView::default();
        let mut settings = AgentSettings::default();
        let mut extensions = ExtensionSettings::default();
        let choices = Choices {
            extensions: extension_options(7),
            ..choices()
        };
        let mut press = |view: &mut ConfigView, code: KeyCode| {
            view.handle_key(
                KeyEvent::new(code, KeyModifiers::NONE),
                &mut settings,
                &mut extensions,
                &choices,
            )
        };
        assert_eq!(press(&mut view, KeyCode::BackTab), Outcome::Moved);
        assert_eq!(view.help(), HELP_EXTENSIONS);
        assert_eq!(
            press(&mut view, KeyCode::Char(' ')),
            Outcome::ExtensionsChanged
        );
        press(&mut view, KeyCode::Down);
        assert_eq!(
            press(&mut view, KeyCode::Char('c')),
            Outcome::SetupExtensions
        );
        // → vai para a próxima página; ← volta para o começo da anterior.
        press(&mut view, KeyCode::Right);
        assert_eq!(view.extension, 5);
        press(&mut view, KeyCode::Right);
        assert_eq!(view.extension, 5, "na última página fica");
        press(&mut view, KeyCode::Down);
        press(&mut view, KeyCode::Down);
        assert_eq!(view.extension, 6, "a última fica");
        press(&mut view, KeyCode::Enter);
        press(&mut view, KeyCode::Left);
        assert_eq!(view.extension, 0);
        press(&mut view, KeyCode::Char(' '));
        assert_eq!(press(&mut view, KeyCode::Tab), Outcome::Ignored);
        assert_eq!(press(&mut view, KeyCode::BackTab), Outcome::Moved);
        assert_eq!(view.help(), HELP);
        assert_eq!(extensions.enabled, ["ext7"]);
        assert_eq!(settings, AgentSettings::default());
    }

    #[test]
    fn missing_extension_can_be_marked_to_be_set_up_and_unmarked() {
        let mut view = ConfigView {
            section: Section::Extensions,
            extension: 1,
            ..ConfigView::default()
        };
        let mut extensions = ExtensionSettings::default();
        let choices = Choices {
            extensions: extension_options(2),
            ..choices()
        };
        let mut space = |extensions: &mut ExtensionSettings| {
            view.handle_key(
                KeyEvent::new(KeyCode::Char(' '), KeyModifiers::NONE),
                &mut AgentSettings::default(),
                extensions,
                &choices,
            )
        };
        assert_eq!(space(&mut extensions), Outcome::ExtensionsChanged);
        assert_eq!(extensions.enabled, ["ext2"]);
        space(&mut extensions);
        assert_eq!(space(&mut extensions), Outcome::ExtensionsChanged);
        assert!(extensions.active().is_empty());
    }

    #[test]
    fn version_section_shows_the_current_version_and_a_new_release() {
        let text = |line: &Line| {
            line.spans
                .iter()
                .map(|s| s.content.as_ref())
                .collect::<String>()
        };
        let lines = version_lines(None);
        assert_eq!(text(&lines[0]), " Terraforme");
        assert_eq!(
            text(&lines[1]),
            format!("  {}{}", label_span("Versão"), env!("CARGO_PKG_VERSION"))
        );
        assert!(!lines.iter().any(|l| text(l).contains("Nova versão")));

        let lines = version_lines(Some("99.0.0"));
        assert!(text(&lines[2]).contains("99.0.0"), "{}", text(&lines[2]));
    }

    #[test]
    fn draws_extensions_page_beside_the_agent() {
        let view = ConfigView {
            section: Section::Extensions,
            extension: 6,
            ..ConfigView::default()
        };
        let extensions = ExtensionSettings {
            enabled: vec!["ext7".into()],
            ..ExtensionSettings::default()
        };
        let choices = Choices {
            extensions: extension_options(7),
            ..choices()
        };
        let mut terminal = Terminal::new(TestBackend::new(110, 15)).unwrap();
        terminal
            .draw(|frame| {
                let settings = AgentSettings::default();
                view.draw(frame, frame.area(), &settings, &extensions, &choices)
            })
            .unwrap();
        let buffer = terminal.backend().buffer();
        let row = |y: u16| {
            (0..110)
                .map(|x| buffer[(x, y)].symbol())
                .collect::<String>()
                .trim_end()
                .to_string()
        };
        assert!(row(1).ends_with("  Extensões"), "{}", row(1));
        assert!(row(2).ends_with("[ ] 6. Ext6 - faz 6"), "{}", row(2));
        assert!(row(3).ends_with("▌ [x] 7. Ext7 - faz 7"), "{}", row(3));
        assert!(row(4).ends_with("‹ Página 2/2 ›"), "{}", row(4));
        assert!(
            row(6).ends_with("Ext7 1.0 · ativa nesta conta"),
            "{}",
            row(6)
        );
        assert!(row(7).ends_with("https://ext7"), "{}", row(7));
        // Sem foco no Agente: a Conta não tem o marcador.
        assert!(row(3).starts_with("   Conta"), "{}", row(3));
    }

    #[test]
    fn missing_extension_shows_as_unavailable() {
        let view = ConfigView {
            section: Section::Extensions,
            extension: 1,
            ..ConfigView::default()
        };
        let choices = Choices {
            extensions: extension_options(2),
            ..choices()
        };
        let lines = view.extension_lines(&ExtensionSettings::default(), &choices.extensions);
        let text = |line: &Line| {
            line.spans
                .iter()
                .map(|s| s.content.as_ref())
                .collect::<String>()
        };
        assert_eq!(text(&lines[1]), "  [ ] 1. Ext1 - faz 1");
        assert_eq!(
            text(&lines[2]),
            format!("{} [ ] 2. Ext2 - faz 2 (indisponível)", theme::FOCUS_MARKER)
        );
        assert_eq!(
            text(&lines[5]),
            "  Ext2 indisponível (não instalada) · inativa"
        );
    }

    #[test]
    fn subagent_provider_reloads_its_models_and_drops_the_old_model() {
        let choices = Choices {
            subagent_other: true,
            subagent_models: vec![ModelOption {
                id: "gemini".into(),
                label: "Gemini".into(),
            }],
            ..choices()
        };
        let mut settings = AgentSettings {
            subagent_provider: Some("claude".into()),
            subagent_model: Some("haiku".into()),
            ..AgentSettings::default()
        };
        change(Field::SubagentProvider, &mut settings, &choices, 1);
        assert_eq!(settings.subagent_provider.as_deref(), Some("antigravity"));
        assert_eq!(settings.subagent_model, None);
        change(Field::SubagentModel, &mut settings, &choices, 1);
        assert_eq!(settings.subagent_model.as_deref(), Some("gemini"));
    }

    #[test]
    fn switching_provider_drops_the_ids_of_the_previous_one() {
        let mut settings = AgentSettings {
            account: Some(".claude-empresa".into()),
            model: Some("opus".into()),
            effort: Some("high".into()),
            subagent_model: Some("haiku".into()),
            ..AgentSettings::default()
        };
        // Sem escolha salva, o atual é o do chat (claude): o próximo é o agy.
        change(Field::Provider, &mut settings, &choices(), 1);
        assert_eq!(settings.provider.as_deref(), Some("antigravity"));
        assert_eq!(settings.account, None);
        assert_eq!(settings.model, None);
        assert_eq!(settings.effort, None);
        assert_eq!(settings.subagent_model, None);
    }

    #[test]
    fn account_cycles_through_provider_accounts() {
        let mut view = ConfigView::default();
        let mut settings = AgentSettings::default();
        // A Conta vem depois do Provedor.
        press(&mut view, &mut settings, KeyCode::Down);
        assert_eq!(
            press(&mut view, &mut settings, KeyCode::Right),
            Outcome::Changed
        );
        assert_eq!(settings.account.as_deref(), Some(".claude-empresa"));
        press(&mut view, &mut settings, KeyCode::Right);
        assert_eq!(settings.account, None, "depois da última, volta à Default");
        assert_eq!(
            value_label(Field::Account, &settings, &choices()),
            "Default · eu@gmail.com"
        );
    }

    #[test]
    fn enter_on_new_account_asks_for_a_login() {
        let mut view = ConfigView::default();
        let mut settings = AgentSettings::default();
        press(&mut view, &mut settings, KeyCode::Down);
        press(&mut view, &mut settings, KeyCode::Down);
        assert_eq!(FIELDS[view.focus], Field::AddAccount);
        assert_eq!(
            press(&mut view, &mut settings, KeyCode::Enter),
            Outcome::AddAccount
        );
        assert_eq!(
            press(&mut view, &mut settings, KeyCode::Left),
            Outcome::Moved,
            "o ← não faz login"
        );
        // Embaixo, a opção de adicionar várias.
        press(&mut view, &mut settings, KeyCode::Down);
        assert_eq!(
            press(&mut view, &mut settings, KeyCode::Enter),
            Outcome::AddAccounts
        );
        assert_eq!(settings, AgentSettings::default(), "nada mudou");

        // Sem contas no provedor, não há o que adicionar.
        let none = Choices::default();
        let outcome = view.handle_key(
            KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE),
            &mut settings,
            &mut ExtensionSettings::default(),
            &none,
        );
        assert_eq!(outcome, Outcome::Moved);
        assert_eq!(
            value_label(Field::AddAccount, &settings, &none),
            "Este provedor não tem outras contas"
        );
    }

    #[test]
    fn without_accounts_only_default_exists() {
        let mut settings = AgentSettings::default();
        change(Field::Account, &mut settings, &Choices::default(), 1);
        assert_eq!(settings.account, None);
        assert_eq!(
            value_label(Field::Account, &settings, &Choices::default()),
            "Default"
        );
    }

    #[test]
    fn arrows_change_start_mode_and_model() {
        let mut view = ConfigView::default();
        let mut settings = AgentSettings::default();
        // Pula o Provedor, a Conta, a Nova conta e as Várias contas, as
        // primeiras configurações.
        press(&mut view, &mut settings, KeyCode::Down);
        press(&mut view, &mut settings, KeyCode::Down);
        press(&mut view, &mut settings, KeyCode::Down);
        assert_eq!(
            press(&mut view, &mut settings, KeyCode::Down),
            Outcome::Moved
        );

        assert_eq!(
            press(&mut view, &mut settings, KeyCode::Right),
            Outcome::Changed
        );
        assert_eq!(
            settings.start_mode,
            StartMode::Fixed(PermissionMode::Agente)
        );
        press(&mut view, &mut settings, KeyCode::Left);
        press(&mut view, &mut settings, KeyCode::Left);
        // Dá a volta: do primeiro para o último.
        assert_eq!(settings.start_mode, StartMode::Fixed(PermissionMode::Plan));

        assert_eq!(
            press(&mut view, &mut settings, KeyCode::Down),
            Outcome::Moved
        );
        press(&mut view, &mut settings, KeyCode::Enter);
        assert_eq!(settings.model.as_deref(), Some("opus"));
        press(&mut view, &mut settings, KeyCode::Right);
        press(&mut view, &mut settings, KeyCode::Right);
        assert_eq!(settings.model, None, "depois do último, volta ao Padrão");

        assert_eq!(settings.model, None);

        press(&mut view, &mut settings, KeyCode::Down);
        press(&mut view, &mut settings, KeyCode::Right);
        assert_eq!(settings.interface, Interface::Provider);
        press(&mut view, &mut settings, KeyCode::Right);
        assert_eq!(settings.interface, Interface::Terraforme, "dá a volta");

        assert_eq!(
            press(&mut view, &mut settings, KeyCode::Tab),
            Outcome::Ignored
        );
    }

    #[test]
    fn context_settings_toggle_and_cycle() {
        let mut view = ConfigView {
            focus: CONTEXT_START,
            ..ConfigView::default()
        };
        let mut settings = AgentSettings::default();
        press(&mut view, &mut settings, KeyCode::Enter);
        assert!(settings.context.visible, "Oculto → Visível");
        press(&mut view, &mut settings, KeyCode::Down);
        press(&mut view, &mut settings, KeyCode::Right);
        assert!(settings.context.auto_compact, "Não → Sim");

        press(&mut view, &mut settings, KeyCode::Down);
        assert_eq!(value_label(Field::Limit, &settings, &choices()), "200K");
        for _ in 0..4 {
            press(&mut view, &mut settings, KeyCode::Left);
        }
        assert_eq!(
            value_label(Field::Limit, &settings, &choices()),
            "Do modelo · 200K"
        );
        press(&mut view, &mut settings, KeyCode::Left);
        assert_eq!(settings.context.limit, Some(1_000_000), "dá a volta");
        press(&mut view, &mut settings, KeyCode::Right);
        press(&mut view, &mut settings, KeyCode::Right);
        assert_eq!(settings.context.limit, Some(50_000));
        press(&mut view, &mut settings, KeyCode::Right);
        assert_eq!(value_label(Field::Limit, &settings, &choices()), "100K");

        press(&mut view, &mut settings, KeyCode::Down);
        press(&mut view, &mut settings, KeyCode::Right);
        assert_eq!(settings.context.compact_at, 80);
        // O ponto de compactar é do limite escolhido, não do modelo.
        assert_eq!(
            value_label(Field::CompactAt, &settings, &choices()),
            "80% · 80K tokens"
        );
        for _ in 0..7 {
            press(&mut view, &mut settings, KeyCode::Left);
        }
        assert_eq!(settings.context.compact_at, 95, "dá a volta");

        // A seção Consumo.
        press(&mut view, &mut settings, KeyCode::Down);
        press(&mut view, &mut settings, KeyCode::Enter);
        assert!(settings.usage.visible, "Oculto → Visível");
    }

    #[test]
    fn enter_on_subagents_opens_the_model_menu() {
        let model = |id: &str| ModelInfo {
            id: id.into(),
            label: id.into(),
            description: String::new(),
            resolved: None,
            efforts: vec!["high".into()],
        };
        let choices = Choices {
            catalog: Some(Catalog {
                models: vec![model("opus"), model("haiku")],
                ..Catalog::default()
            }),
            ..choices()
        };
        let mut view = ConfigView::default();
        let mut settings = AgentSettings::default();
        let press = |view: &mut ConfigView, settings: &mut AgentSettings, code| {
            view.handle_key(
                KeyEvent::new(code, KeyModifiers::NONE),
                settings,
                &mut ExtensionSettings::default(),
                &choices,
            )
        };
        for _ in 0..14 {
            press(&mut view, &mut settings, KeyCode::Down);
        }
        assert_eq!(FIELDS[view.focus], Field::SubagentModel);
        assert_eq!(
            press(&mut view, &mut settings, KeyCode::Enter),
            Outcome::Moved
        );
        assert_eq!(view.help(), HELP_MODEL, "o menu do /model abriu");
        // Default, opus, haiku: o Tab fica com o menu.
        assert_eq!(
            press(&mut view, &mut settings, KeyCode::Tab),
            Outcome::Moved
        );
        press(&mut view, &mut settings, KeyCode::Down);
        press(&mut view, &mut settings, KeyCode::Down);
        assert_eq!(
            press(&mut view, &mut settings, KeyCode::Enter),
            Outcome::Changed
        );
        assert_eq!(settings.subagent_model.as_deref(), Some("haiku"));
        assert!(view.model_menu.is_none());
        assert_eq!(settings.model, None, "o modelo da conversa fica");

        // Reabre no haiku; o Default volta ao padrão do agente.
        press(&mut view, &mut settings, KeyCode::Enter);
        press(&mut view, &mut settings, KeyCode::Up);
        press(&mut view, &mut settings, KeyCode::Up);
        assert_eq!(
            press(&mut view, &mut settings, KeyCode::Enter),
            Outcome::Changed
        );
        assert_eq!(settings.subagent_model, None);

        // Esc fecha sem mudar.
        press(&mut view, &mut settings, KeyCode::Enter);
        assert_eq!(
            press(&mut view, &mut settings, KeyCode::Esc),
            Outcome::Moved
        );
        assert!(view.model_menu.is_none());
        assert_eq!(settings.subagent_model, None);
    }

    #[test]
    fn draws_agent_section_with_focus() {
        let view = ConfigView::default();
        let settings = AgentSettings {
            provider: None,
            start_mode: StartMode::Provider,
            model: Some("haiku".into()),
            account: None,
            effort: None,
            subagent_model: None,
            subagent_provider: None,
            interface: Interface::Provider,
            context: ContextSettings::default(),
            usage: Default::default(),
            teams: Default::default(),
            auto_answer: None,
        };
        let mut terminal = Terminal::new(TestBackend::new(60, 33)).unwrap();
        terminal
            .draw(|frame| {
                let extensions = ExtensionSettings::default();
                view.draw(frame, frame.area(), &settings, &extensions, &choices())
            })
            .unwrap();
        let buffer = terminal.backend().buffer();
        let row = |y: u16| {
            (0..60)
                .map(|x| buffer[(x, y)].symbol())
                .collect::<String>()
                .trim_end()
                .to_string()
        };
        assert_eq!(row(1), "  Agente");
        assert_eq!(row(2), " ▌ Provedor          ‹ Claude · disponível ›");
        assert_eq!(row(3), "   Conta               Default · eu@gmail.com");
        assert_eq!(row(4), "   Nova conta          + Adicionar conta (Enter)");
        assert_eq!(row(5), "   Várias contas       + Adicionar várias (Enter)");
        assert_eq!(row(6), "   Modo inicial        Do provedor");
        assert_eq!(row(7), "   Modelo              HAIKU");
        assert_eq!(row(8), "   Interface           Original do provedor");
        assert_eq!(buffer[(3, 2)].bg, theme::focused().bg.unwrap());
        // A linha que separa o Contexto vai até onde vai a seção.
        assert!(row(9).starts_with("  ─"));
        assert_eq!(row(9).chars().count(), row(5).chars().count());
        assert_eq!(row(10), "  Contexto");
        assert_eq!(row(11), "   Display             Oculto");
        assert_eq!(row(12), "   Auto compactação    Não");
        assert_eq!(row(13), "   Limite de tokens    200K");
        assert_eq!(row(14), "   Compactar em        75% · 150K tokens");
        assert!(row(15).starts_with("  ─"));
        assert_eq!(row(16), "  Consumo");
        assert_eq!(row(17), "   Display             Oculto");
        assert_eq!(row(18), "   Consumo geral       Visível");
        // Os Sub agentes, abaixo do Consumo, e as Skills, separadas.
        assert!(row(19).starts_with("  ─"));
        assert_eq!(row(20), "  Sub agentes");
        assert_eq!(row(21), "   Provedor            Claude");
        assert_eq!(row(22), "   Modelo              Padrão");
        // O Teams, com o bot em foco e o provedor e o modelo dele.
        assert!(row(23).starts_with("  ─"));
        assert_eq!(row(24), "  Teams");
        assert_eq!(row(25), "   Bot                 Diretor");
        assert_eq!(row(26), "   Ativo               Sim");
        assert_eq!(row(27), "   Provedor            Do chat");
        assert_eq!(row(28), "   Modelo              sonnet");
        assert_eq!(row(29), "   Analista responde   5 min");
        assert_eq!(row(30), "   Aba Docs            Sim");
        assert_eq!(row(31), "");
        assert_eq!(row(32), "  Skills");
    }

    #[test]
    fn teams_section_chooses_the_provider_and_model_of_each_bot() {
        let mut view = ConfigView {
            focus: TEAMS_START,
            ..ConfigView::default()
        };
        let mut settings = AgentSettings::default();
        let mut press = |view: &mut ConfigView, code: KeyCode| {
            let choices = Choices {
                team_bot: view.team_bot(),
                ..choices()
            };
            view.handle_key(
                KeyEvent::new(code, KeyModifiers::NONE),
                &mut settings,
                &mut ExtensionSettings::default(),
                &choices,
            )
        };
        // → no Bot passa para o Analista; ↓ → Ativo desliga o bot; ↓ → escolhe o 1º provedor.
        assert_eq!(press(&mut view, KeyCode::Right), Outcome::Moved);
        press(&mut view, KeyCode::Down);
        assert_eq!(press(&mut view, KeyCode::Right), Outcome::Changed);
        press(&mut view, KeyCode::Down);
        assert_eq!(press(&mut view, KeyCode::Right), Outcome::Changed);
        press(&mut view, KeyCode::Down);
        let models = Choices {
            team_models: vec![ModelOption {
                id: "opus".into(),
                label: "Opus".into(),
            }],
            team_bot: view.team_bot(),
            ..choices()
        };
        view.handle_key(
            KeyEvent::new(KeyCode::Right, KeyModifiers::NONE),
            &mut settings,
            &mut ExtensionSettings::default(),
            &models,
        );
        assert_eq!(
            settings.teams["analista"],
            TeamBot {
                provider: Some("claude".into()),
                model: Some("opus".into()),
                disabled: true,
            }
        );
        assert!(!settings.teams.contains_key("diretor"));
    }

    #[test]
    fn skills_are_the_last_setting() {
        let mut view = ConfigView::default();
        let press = |view: &mut ConfigView, code: KeyCode| {
            view.handle_key(
                KeyEvent::new(code, KeyModifiers::NONE),
                &mut AgentSettings::default(),
                &mut ExtensionSettings::default(),
                &choices(),
            )
        };
        for _ in 0..FIELDS.len() {
            press(&mut view, KeyCode::Down);
        }
        assert_eq!(view.focus, SKILLS_START, "a última fica");
        assert_eq!(FIELDS[view.focus], Field::Skills);
        assert_eq!(press(&mut view, KeyCode::Up), Outcome::Moved);
        assert_eq!(FIELDS[view.focus], Field::DocsTab);
    }

    #[test]
    fn arrows_walk_through_the_installed_skills() {
        let skill = |name: &str| SkillInfo {
            name: name.into(),
            origin: "Claude · usuário".into(),
            description: format!("{name} faz algo"),
        };
        let choices = Choices {
            skills: vec![skill("docs"), skill("postman:api-mocking")],
            ..choices()
        };
        let mut view = ConfigView {
            focus: SKILLS_START,
            ..ConfigView::default()
        };
        let text = |view: &ConfigView| -> Vec<String> {
            view.skill_lines(&choices.skills, true)
                .iter()
                .map(|l| l.spans.iter().map(|s| s.content.as_ref()).collect())
                .collect()
        };
        assert!(text(&view)[1].contains("‹ docs · 1/2 ›"));
        let outcome = view.handle_key(
            KeyEvent::new(KeyCode::Right, KeyModifiers::NONE),
            &mut AgentSettings::default(),
            &mut ExtensionSettings::default(),
            &choices,
        );
        assert_eq!(outcome, Outcome::Moved);
        assert!(text(&view)[1].contains("postman:api-mocking · 2/2"));
        assert!(text(&view)[3].contains("postman:api-mocking faz algo"));
        let empty: String = ConfigView::default().skill_lines(&[], false)[1]
            .spans
            .iter()
            .map(|s| s.content.as_ref())
            .collect();
        assert!(empty.trim_end().ends_with("Nenhuma"));
    }

    #[test]
    fn short_screens_scroll_down_to_the_skills() {
        let choices = Choices {
            skills: vec![SkillInfo {
                name: "docs".into(),
                origin: "Claude · usuário".into(),
                description: "Escreve docs".into(),
            }],
            ..choices()
        };
        let screen = |view: &ConfigView| -> Vec<String> {
            let mut terminal = Terminal::new(TestBackend::new(120, 20)).unwrap();
            terminal
                .draw(|frame| {
                    view.draw(
                        frame,
                        frame.area(),
                        &AgentSettings::default(),
                        &ExtensionSettings::default(),
                        &choices,
                    )
                })
                .unwrap();
            let buffer = terminal.backend().buffer();
            (0..20)
                .map(|y| (0..120).map(|x| buffer[(x, y)].symbol()).collect())
                .collect()
        };

        let top = screen(&ConfigView::default());
        assert!(
            top[1].starts_with("  Agente"),
            "com o foco em cima, não rola"
        );
        assert!(!top.iter().any(|row| row.contains("docs")));

        let bottom = screen(&ConfigView {
            focus: SKILLS_START,
            ..ConfigView::default()
        });
        assert!(bottom.iter().any(|row| row.contains("‹ docs · 1/1 ›")));
        assert!(bottom.iter().any(|row| row.contains("Escreve docs")));
        // O cabeçalho da seção Agente rolou para fora (o valor da Interface,
        // "Agente Terraforme", continua tendo a palavra).
        assert!(
            !bottom.iter().any(|row| row.trim_end() == "  Agente"),
            "{bottom:?}"
        );
    }
}
