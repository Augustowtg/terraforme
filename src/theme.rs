//! Tema visual (Catppuccin).
//!
//! Todas as cores da aplicação saem daqui. Para trocar de variante basta
//! alterar [`FLAVOR`].

use std::cell::Cell;

use catppuccin::{ColorName, FlavorName, PALETTE};
use crossterm::style::{Color as TermColor, Stylize};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::Span;

/// Variante ativa do Catppuccin.
pub const FLAVOR: FlavorName = FlavorName::Mocha;

/// Marcador exibido à esquerda do item em foco.
pub const FOCUS_MARKER: &str = "▌";

fn color(name: ColorName) -> Color {
    PALETTE[FLAVOR][name].into()
}

/// Fundo da tela e texto normal.
pub fn screen() -> Style {
    Style::new()
        .bg(color(ColorName::Base))
        .fg(color(ColorName::Text))
}

pub fn text() -> Style {
    Style::new().fg(color(ColorName::Text))
}

pub fn section_title() -> Style {
    Style::new()
        .fg(color(ColorName::Mauve))
        .add_modifier(Modifier::BOLD)
}

pub fn path() -> Style {
    Style::new().fg(color(ColorName::Subtext0))
}

thread_local! {
    /// A opção "Anti sabedoria": os atalhos em amarelo. A tela principal a
    /// atualiza a cada desenho.
    static YELLOW_SHORTCUTS: Cell<bool> = const { Cell::new(false) };
}

pub fn set_yellow_shortcuts(on: bool) {
    YELLOW_SHORTCUTS.set(on);
}

pub fn yellow_shortcuts() -> bool {
    YELLOW_SHORTCUTS.get()
}

/// Um texto com atalhos (`Enter enviar · Esc voltar`), em `style`; com a
/// "Anti sabedoria", as teclas ficam em amarelo.
pub fn hints(text: impl Into<String>, style: Style) -> Vec<Span<'static>> {
    let text = text.into();
    if !yellow_shortcuts() {
        return vec![Span::styled(text, style)];
    }
    let key_style = style.patch(variant(Variant::Warning));
    let mut spans = Vec::new();
    for word in text.split_inclusive(' ') {
        let key = word.trim_matches(|c: char| " ():,.?".contains(c));
        if !is_shortcut(key) {
            spans.push(Span::styled(word.to_string(), style));
            continue;
        }
        let (before, after) = word.split_once(key).unwrap_or_default();
        spans.push(Span::styled(before.to_string(), style));
        spans.push(Span::styled(key.to_string(), key_style));
        spans.push(Span::styled(after.to_string(), style));
    }
    spans
}

/// `Enter`, `Shift+←/→`, `n/Esc`, `i`...: todas as partes são teclas.
fn is_shortcut(word: &str) -> bool {
    const KEYS: [&str; 18] = [
        "Enter", "Esc", "Tab", "Espaço", "PgUp", "PgDn", "↑", "↓", "←", "→", "@", "i", "s", "n",
        "c", "v", "r", "q",
    ];
    // O `/` sozinho abre os comandos.
    word == "/"
        || word.split('/').all(|part| {
            KEYS.contains(&part)
                || ["Ctrl+", "Alt+", "Shift+"]
                    .iter()
                    .any(|modifier| part.len() > modifier.len() && part.starts_with(modifier))
        })
}

/// Linha inteira do item em foco (fundo + texto).
pub fn focused() -> Style {
    Style::new()
        .bg(color(ColorName::Surface1))
        .fg(color(ColorName::Lavender))
        .add_modifier(Modifier::BOLD)
}

pub fn show_more() -> Style {
    Style::new().fg(color(ColorName::Blue))
}

/// Itens vazios ou com path inexistente.
pub fn muted() -> Style {
    Style::new().fg(color(ColorName::Overlay0))
}

pub fn error() -> Style {
    Style::new().fg(color(ColorName::Red))
}

/// Aba ativa da barra de navegação: mesmo destaque do item em foco.
pub fn tab_active() -> Style {
    focused()
}

/// Abas inativas e "Sair": texto secundário, sem fundo.
pub fn tab_inactive() -> Style {
    path()
}

/// O verde do que está ativo no chat.
pub fn alive() -> Style {
    Style::new().fg(color(ColorName::Green))
}

/// Botão "Sair" da barra de navegação: sempre vermelho.
pub fn quit() -> Style {
    error()
}

/// Botão "Sair" em foco (depois do `Esc`): fundo vermelho.
pub fn quit_focused() -> Style {
    button(ColorName::Red)
}

/// Botão "Sim" das confirmações: verde, preenchido quando selecionado.
pub fn confirm_yes(selected: bool) -> Style {
    choice(ColorName::Green, selected)
}

/// Botão "Não" das confirmações: vermelho, preenchido quando selecionado.
pub fn confirm_no(selected: bool) -> Style {
    choice(ColorName::Red, selected)
}

/// Botão "Sem cache" do gráfico de consumo: verde, preenchido quando escolhido.
pub fn without_cache(selected: bool) -> Style {
    choice(ColorName::Green, selected)
}

/// Botão "Com cache" do gráfico de consumo: vermelho, preenchido quando escolhido.
pub fn with_cache(selected: bool) -> Style {
    choice(ColorName::Red, selected)
}

fn choice(name: ColorName, selected: bool) -> Style {
    if selected {
        button(name)
    } else {
        Style::new().fg(color(name))
    }
}

fn button(name: ColorName) -> Style {
    Style::new()
        .bg(color(name))
        .fg(color(ColorName::Base))
        .add_modifier(Modifier::BOLD)
}

/// Variantes de cor de badges e estados. Todas saem da paleta Catppuccin.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Variant {
    /// Mesmo destaque do pill ativo da navbar.
    Active,
    Secondary,
    Accent,
    Success,
    Warning,
    Danger,
}

/// A cor de um consumo de tokens: verde até 50K, amarelo até 200K e
/// vermelho a partir daí.
pub fn tokens_variant(tokens: u64) -> Variant {
    match tokens {
        200_000.. => Variant::Danger,
        50_000.. => Variant::Warning,
        _ => Variant::Success,
    }
}

/// Cor de texto da variante, sem fundo.
pub fn variant(variant: Variant) -> Style {
    let name = match variant {
        Variant::Active => ColorName::Lavender,
        Variant::Secondary => ColorName::Subtext0,
        Variant::Accent => ColorName::Mauve,
        Variant::Success => ColorName::Green,
        Variant::Warning => ColorName::Yellow,
        Variant::Danger => ColorName::Red,
    };
    Style::new().fg(color(name))
}

/// Texto do badge: a variante `Active` usa o pill da navbar; as outras, só a cor.
pub fn badge_text(variant: Variant) -> Style {
    match variant {
        Variant::Active => tab_active(),
        other => self::variant(other).add_modifier(Modifier::BOLD),
    }
}

/// Borda do badge, na cor da variante.
pub fn badge_border(variant: Variant) -> Style {
    self::variant(variant)
}

/// Cor do contexto da sessão: verde, laranja da metade do limite e vermelho
/// a partir de 75% dele (`ratio` é a parte do limite ocupada).
fn context_color(ratio: f64) -> Color {
    let name = match ratio {
        r if r < 0.5 => ColorName::Green,
        r if r < 0.75 => ColorName::Peach,
        _ => ColorName::Red,
    };
    color(name)
}

/// Barra de contexto: a parte ocupada na cor do contexto.
pub fn context_bar(ratio: f64) -> Style {
    Style::new()
        .fg(context_color(ratio))
        .bg(color(ColorName::Surface0))
        .add_modifier(Modifier::BOLD)
}

/// Borda da barra de contexto, na cor dele.
pub fn context_border(ratio: f64) -> Style {
    Style::new().fg(context_color(ratio))
}

/// Cor do consumo da sessão pelo que resta (`left`, de 0 a 100): verde,
/// laranja de 50% para baixo, vermelho de 25% para baixo e cinza no 0%.
fn usage_color(left: f64) -> Color {
    let name = match left {
        l if l <= 0.0 => ColorName::Overlay0,
        l if l <= 25.0 => ColorName::Red,
        l if l <= 50.0 => ColorName::Peach,
        _ => ColorName::Green,
    };
    color(name)
}

/// Barra de consumo: a parte que resta na cor do consumo.
pub fn usage_bar(left: f64) -> Style {
    Style::new()
        .fg(usage_color(left))
        .bg(color(ColorName::Surface0))
        .add_modifier(Modifier::BOLD)
}

/// Borda da barra de consumo, na cor dele.
pub fn usage_border(left: f64) -> Style {
    Style::new().fg(usage_color(left))
}

/// Texto selecionado com o mouse: mesmo destaque do item em foco.
pub fn selection() -> Style {
    focused()
}

/// Badge de menção de arquivo no input (`@/src/main.rs`): pill cinza.
pub fn mention() -> Style {
    Style::new()
        .bg(color(ColorName::Surface1))
        .fg(color(ColorName::Subtext1))
}

/// Linha de atividade do agente ("Pensando...").
pub fn activity() -> Style {
    path().add_modifier(Modifier::ITALIC)
}

/// Borda da caixa de input: destaque no modo INSERT.
pub fn input_border(inserting: bool) -> Style {
    if inserting {
        variant(Variant::Active)
    } else {
        border()
    }
}

/// Bordas de blocos.
pub fn border() -> Style {
    muted()
}

/// Borda da mensagem do usuário no histórico: vinho, fora da paleta do
/// Catppuccin (o `Maroon` dele é rosado).
pub fn user_border() -> Style {
    Style::new().fg(Color::Rgb(0x9e, 0x2a, 0x4f))
}

/// Pinta uma mensagem de confirmação para o terminal (fora da TUI).
pub fn paint_success(msg: &str, colored: bool) -> String {
    paint(msg, ColorName::Green, colored)
}

/// Pinta uma mensagem de erro para o terminal (fora da TUI).
pub fn paint_error(msg: &str, colored: bool) -> String {
    paint(msg, ColorName::Red, colored)
}

fn paint(msg: &str, name: ColorName, colored: bool) -> String {
    if !colored {
        return msg.to_string();
    }
    let rgb = PALETTE[FLAVOR][name].rgb;
    msg.with(TermColor::Rgb {
        r: rgb.r,
        g: rgb.g,
        b: rgb.b,
    })
    .to_string()
}
