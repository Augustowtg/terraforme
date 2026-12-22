//! Onde o terra foi aberto: no terminal do VS Code, num do Windows ou num do
//! Linux (e outros Unix). Cada um toma para si algumas teclas antes de elas
//! chegarem ao terra; nele, o terra aceita outra tecla e a ajuda mostra essa.

use std::sync::OnceLock;

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Host {
    /// O terminal integrado do VS Code (`TERM_PROGRAM=vscode`), em qualquer
    /// sistema: o `Ctrl+Q`, o `Ctrl+F` e o `Ctrl+Shift+C` são do editor.
    VsCode,
    /// O Windows Terminal ou o console: o `Alt+Enter` liga a tela cheia.
    Windows,
    /// Linux e outros: o GNOME Terminal fica com o `Ctrl+Shift+C`.
    Unix,
}

impl Host {
    /// O ambiente deste processo, lido uma vez.
    pub fn current() -> Host {
        static HOST: OnceLock<Host> = OnceLock::new();
        *HOST.get_or_init(|| {
            Host::detect(std::env::var("TERM_PROGRAM").ok().as_deref(), cfg!(windows))
        })
    }

    pub fn detect(term_program: Option<&str>, windows: bool) -> Host {
        match term_program {
            Some(program) if program.eq_ignore_ascii_case("vscode") => Host::VsCode,
            _ if windows => Host::Windows,
            _ => Host::Unix,
        }
    }

    /// A tecla que pula linha no input.
    pub fn newline(self) -> &'static str {
        match self {
            Host::Windows => "Shift+Enter",
            Host::VsCode | Host::Unix => "Alt+Enter",
        }
    }

    /// A tecla que sai de um terminal e volta às abas.
    pub fn leave_term(self) -> &'static str {
        match self {
            Host::VsCode => "Alt+Q",
            Host::Windows | Host::Unix => "Ctrl+Q",
        }
    }

    pub fn is_leave_term(self, key: &KeyEvent) -> bool {
        let q = matches!(key.code, KeyCode::Char('q' | 'Q'));
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        let alt = key.modifiers.contains(KeyModifiers::ALT);
        q && ((ctrl && !alt) || (self == Host::VsCode && alt && !ctrl))
    }

    /// As teclas da busca da aba Docs: pelo nome e pelo texto.
    pub fn find(self) -> (&'static str, &'static str) {
        match self {
            Host::VsCode => ("Alt+F", "Alt+Shift+F"),
            Host::Windows | Host::Unix => ("Ctrl+F", "Ctrl+Shift+F"),
        }
    }

    /// `Some(shift)` se a tecla abre a busca da aba Docs.
    pub fn is_find(self, key: &KeyEvent) -> Option<bool> {
        let f = matches!(key.code, KeyCode::Char('f' | 'F'));
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        let alt = key.modifiers.contains(KeyModifiers::ALT);
        let shift = key.modifiers.contains(KeyModifiers::SHIFT);
        (f && ((ctrl && !alt) || (self == Host::VsCode && alt && !ctrl))).then_some(shift)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(c: char, modifiers: KeyModifiers) -> KeyEvent {
        KeyEvent::new(KeyCode::Char(c), modifiers)
    }

    #[test]
    fn the_host_comes_from_where_the_terra_was_opened() {
        assert_eq!(Host::detect(Some("vscode"), true), Host::VsCode);
        assert_eq!(Host::detect(Some("vscode"), false), Host::VsCode);
        assert_eq!(Host::detect(None, true), Host::Windows);
        assert_eq!(Host::detect(Some("gnome-terminal"), false), Host::Unix);
    }

    #[test]
    fn on_windows_the_newline_is_shift_enter() {
        assert_eq!(Host::Windows.newline(), "Shift+Enter");
        assert_eq!(Host::Unix.newline(), "Alt+Enter");
    }

    #[test]
    fn in_vscode_alt_q_leaves_the_terminal_and_alt_f_finds() {
        let alt = KeyModifiers::ALT;
        assert_eq!(Host::VsCode.leave_term(), "Alt+Q");
        assert!(Host::VsCode.is_leave_term(&key('q', alt)));
        assert!(!Host::Unix.is_leave_term(&key('q', alt)));
        assert!(Host::Unix.is_leave_term(&key('q', KeyModifiers::CONTROL)));

        assert_eq!(Host::VsCode.find(), ("Alt+F", "Alt+Shift+F"));
        assert_eq!(Host::VsCode.is_find(&key('f', alt)), Some(false));
        assert_eq!(
            Host::VsCode.is_find(&key('F', alt | KeyModifiers::SHIFT)),
            Some(true)
        );
        assert_eq!(Host::Unix.is_find(&key('f', alt)), None);
    }
}
