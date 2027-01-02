//! A aba Terminal: shells do usuário numa lista ao lado, como os bots do
//! Teams. O agente do chat lê e escreve neles pelo `terra term` (pelo hub,
//! só os desta janela).

use std::path::Path;
use std::process::Command;
use std::sync::OnceLock;

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Padding, Paragraph};

use super::term::Term;
use crate::platform::host::Host;
use crate::theme;

const HELP: &str = "Enter entrar no terminal · Alt+N novo terminal";
const HELP_EMPTY: &str = "Enter/Alt+N novo terminal";
const HELP_SWITCH: &str = "Alt+↑/↓ trocar terminal";
const HELP_TABS: &str = "Shift+←/→ aba · Esc ir para Sair";
/// As linhas que a roda do mouse rola por vez.
const WHEEL_LINES: isize = 3;
const SIDEBAR_WIDTH: u16 = 22;

/// O id desta janela no hub: vai ao ambiente dos agentes, e o `terra term`
/// de dentro deles só alcança os terminais dela.
static WINDOW: OnceLock<String> = OnceLock::new();

pub fn set_window(id: &str) {
    let _ = WINDOW.set(id.to_string());
}

/// A variável de ambiente com o id da janela, para os agentes.
pub fn window_env() -> Option<(String, String)> {
    let id = WINDOW.get()?;
    Some((crate::orchestrator::WINDOW_ENV.to_string(), id.clone()))
}

/// O trecho do prompt do agente sobre os terminais da aba Terminal.
pub fn prompt() -> Option<&'static str> {
    WINDOW.get().is_some().then_some(
        "O terra tem uma aba Terminal com terminais do usuário. `terra term open` abre um e \
         mostra o nome, `terra term list` lista os nomes, `terra term read <nome>` mostra a \
         tela do terminal e `terra term send <nome> <texto>` digita o texto nele e aperta Enter.",
    )
}

#[derive(Default)]
pub struct Terminals {
    list: Vec<(String, Term)>,
    selected: usize,
    /// O número do próximo terminal (o nome dele).
    next: usize,
    /// As teclas vão para o terminal selecionado (até o `Ctrl+Q`).
    focus: bool,
    /// Onde o terminal é desenhado, para abrir já no tamanho certo.
    area: Rect,
    error: Option<String>,
}

impl Terminals {
    pub fn focused(&self) -> bool {
        self.focus && !self.list.is_empty()
    }

    /// As teclas de fora do terminal, para o rodapé.
    pub fn help(&self) -> String {
        match self.list.len() {
            0 => format!("{HELP_EMPTY} · {HELP_TABS}"),
            1 => format!("{HELP} · {HELP_TABS}"),
            _ => format!("{HELP} · {HELP_SWITCH} · {HELP_TABS}"),
        }
    }

    pub fn names(&self) -> Vec<&str> {
        self.list.iter().map(|(name, _)| name.as_str()).collect()
    }

    /// Abre um shell do usuário em `dir`; com `focus`, as teclas vão a ele.
    pub fn open(&mut self, dir: Option<&Path>, focus: bool) -> Result<String, String> {
        let program = if cfg!(windows) {
            std::env::var("COMSPEC").unwrap_or_else(|_| "cmd".into())
        } else {
            std::env::var("SHELL").unwrap_or_else(|_| "sh".into())
        };
        let mut command = Command::new(program);
        if let Some(dir) = dir {
            command.current_dir(dir);
        }
        let main = self.main_area();
        match Term::spawn(&command, main.height, main.width) {
            Ok(term) => {
                self.next += 1;
                self.list.push((self.next.to_string(), term));
                // Não troca o terminal em que o usuário está digitando.
                if focus || !self.focus {
                    self.selected = self.list.len() - 1;
                }
                self.focus |= focus;
                self.error = None;
                Ok(self.next.to_string())
            }
            Err(err) => {
                self.error = Some(err.clone());
                Err(err)
            }
        }
    }

    /// Tira os terminais cujo processo saiu e acompanha o tamanho de `area`
    /// (a área de conteúdo da aba).
    pub fn sync(&mut self, area: Rect) {
        let before = self.list.len();
        let current = self.list.get(self.selected).map(|(name, _)| name.clone());
        self.list.retain_mut(|(_, term)| term.finished().is_none());
        if self.list.len() != before {
            // Saiu o terminal em uso: as teclas não passam para outro.
            match self
                .list
                .iter()
                .position(|(name, _)| Some(name) == current.as_ref())
            {
                Some(i) => self.selected = i,
                None => {
                    self.focus = false;
                    self.selected = self.selected.min(self.list.len().saturating_sub(1));
                }
            }
        }
        self.area = area;
        let main = self.main_area();
        for (_, term) in &mut self.list {
            term.resize(main.height, main.width);
        }
    }

    /// Clique numa linha da sidebar seleciona esse terminal; a roda rola a
    /// saída dele.
    pub fn handle_mouse(&mut self, mouse: MouseEvent) {
        let [side, _] = split(self.area);
        let wheel = match mouse.kind {
            MouseEventKind::ScrollUp => WHEEL_LINES,
            MouseEventKind::ScrollDown => -WHEEL_LINES,
            _ => 0,
        };
        if wheel != 0 {
            if let Some((_, term)) = self.list.get_mut(self.selected) {
                term.scroll(wheel);
            }
            return;
        }
        if mouse.kind != MouseEventKind::Down(MouseButton::Left)
            || !side.contains((mouse.column, mouse.row).into())
        {
            return;
        }
        // A primeira linha fica abaixo da borda de cima.
        let i = usize::from(mouse.row.saturating_sub(side.y + 1));
        if mouse.row > side.y && i < self.list.len() {
            self.selected = i;
        }
    }

    fn main_area(&self) -> Rect {
        let area = if self.area.is_empty() {
            Rect::new(0, 0, 80 + SIDEBAR_WIDTH, 24)
        } else {
            self.area
        };
        split(area)[1]
    }

    /// Fora do terminal: `Enter` entra (abrindo um, se não há), digitar
    /// uma letra entra com ela, `Alt+N` abre outro, `Alt+↑/↓`
    /// trocam e `Alt+1, 2, 3...` abre o terminal com esse número.
    /// Retorna se a tecla foi usada.
    pub fn handle_key(&mut self, key: KeyEvent, dir: Option<&Path>) -> bool {
        let alt = key.modifiers.contains(KeyModifiers::ALT);
        let plain = !key
            .modifiers
            .intersects(KeyModifiers::ALT | KeyModifiers::CONTROL);
        let total = self.list.len().max(1);
        match key.code {
            KeyCode::Enter if self.list.is_empty() => _ = self.open(dir, true),
            KeyCode::Enter => self.focus = true,
            // O terminal fora de foco parece o mesmo: a letra digitada nele
            // entra, e o Tab seguinte completa em vez de trocar de aba.
            KeyCode::Char(_) if plain && !self.list.is_empty() => {
                self.focus = true;
                self.send_key(key);
            }
            KeyCode::Char('n' | 'N') if alt => _ = self.open(dir, true),
            KeyCode::Char(c) if alt && !key.modifiers.contains(KeyModifiers::CONTROL) => {
                let number = c.to_string();
                match self.list.iter().position(|(name, _)| *name == number) {
                    Some(i) => self.selected = i,
                    None => return false,
                }
            }
            KeyCode::Up if alt => self.selected = (self.selected + total - 1) % total,
            KeyCode::Down if alt => self.selected = (self.selected + 1) % total,
            _ => return false,
        }
        true
    }

    /// Dentro do terminal: o `Ctrl+Q` (`Alt+Q` no VS Code) sai, o `Shift+PgUp/PgDn` rola a
    /// saída e o resto vai ao shell.
    pub fn send_key(&mut self, key: KeyEvent) {
        let page = self.main_area().height.max(2) as isize - 1;
        let shift = key.modifiers.contains(KeyModifiers::SHIFT);
        if Host::current().is_leave_term(&key) {
            self.focus = false;
        } else if let Some((_, term)) = self.list.get_mut(self.selected) {
            match key.code {
                KeyCode::PageUp if shift => term.scroll(page),
                KeyCode::PageDown if shift => term.scroll(-page),
                _ => term.send_key(key),
            }
        }
    }

    pub fn send_paste(&mut self, text: &str) {
        if let Some((_, term)) = self.list.get_mut(self.selected) {
            term.send_paste(text);
        }
    }

    /// Um pedido do `terra term`: `open`, `list`, `read <nome>` ou `send
    /// <nome> <texto>`. O `open` abre em `dir` sem tirar as teclas do usuário.
    pub fn remote(
        &mut self,
        op: &str,
        name: &str,
        text: &str,
        dir: Option<&Path>,
    ) -> Result<String, String> {
        match op {
            "open" => return self.open(dir, false),
            "list" => return Ok(self.names().join("\n")),
            _ => {}
        }
        let Some((_, term)) = self.list.iter_mut().find(|(n, _)| n == name) else {
            return Err(format!(
                "nenhum terminal se chama \"{name}\"; abertos: {}",
                self.names().join(", ")
            ));
        };
        match op {
            "read" => Ok(term.text()),
            "send" => {
                term.send_paste(text);
                term.send_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
                Ok(String::new())
            }
            _ => Err(format!("operação desconhecida: {op}")),
        }
    }

    pub fn draw(&self, frame: &mut Frame, area: Rect) {
        let [side, main] = split(area);
        let lines: Vec<Line> = self
            .list
            .iter()
            .enumerate()
            .map(|(i, (name, _))| {
                let (marker, style) = if i == self.selected {
                    (theme::FOCUS_MARKER, theme::focused())
                } else {
                    (" ", theme::text())
                };
                Line::styled(format!("{marker} Terminal {name}"), style)
            })
            .collect();
        let block = Block::bordered()
            .border_type(BorderType::Rounded)
            .border_style(theme::border())
            .title(" Terminais ")
            .padding(Padding::horizontal(1));
        frame.render_widget(Paragraph::new(lines).block(block), side);
        match self.list.get(self.selected) {
            Some((_, term)) => term.draw(frame, main, self.focus),
            None => {
                let mut lines = vec![Line::from(theme::hints(
                    " Enter ou Alt+N abre um terminal com o seu shell.",
                    theme::muted(),
                ))];
                if let Some(err) = &self.error {
                    lines.push(Line::from(Span::styled(format!(" {err}"), theme::error())));
                }
                frame.render_widget(Paragraph::new(lines), main);
            }
        }
    }
}

fn split(area: Rect) -> [Rect; 2] {
    Layout::horizontal([Constraint::Length(SIDEBAR_WIDTH), Constraint::Fill(1)]).areas(area)
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    #[test]
    fn mouse_wheel_scrolls_back_to_output_that_left_the_screen() {
        let mut terminals = Terminals::default();
        let mut command = Command::new("sh");
        command.args(["-c", "seq 1 50; sleep 5"]);
        let term = Term::spawn(&command, 5, 40).unwrap();
        terminals.list.push(("1".into(), term));
        let read = |t: &mut Terminals| t.remote("read", "1", "", None).unwrap();
        let start = std::time::Instant::now();
        while !read(&mut terminals).contains("50") {
            assert!(start.elapsed().as_secs() < 5, "a saída não apareceu");
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        let wheel = |kind| MouseEvent {
            kind,
            column: 30,
            row: 2,
            modifiers: KeyModifiers::NONE,
        };
        for _ in 0..20 {
            terminals.handle_mouse(wheel(MouseEventKind::ScrollUp));
        }
        assert!(
            read(&mut terminals).starts_with("1\n"),
            "{}",
            read(&mut terminals)
        );
        for _ in 0..20 {
            terminals.handle_mouse(wheel(MouseEventKind::ScrollDown));
        }
        assert!(read(&mut terminals).contains("50"));
    }

    #[test]
    fn agent_opens_a_terminal_and_typing_a_letter_enters_it() {
        let mut terminals = Terminals::default();
        assert_eq!(terminals.remote("open", "", "", None), Ok("1".into()));
        assert_eq!(terminals.names(), ["1"]);
        assert!(
            !terminals.focused(),
            "o agente não tira as teclas do usuário"
        );
        let e = KeyEvent::new(KeyCode::Char('e'), KeyModifiers::NONE);
        assert!(terminals.handle_key(e, None));
        assert!(terminals.focused(), "o Tab seguinte vai ao shell");
    }

    #[test]
    fn send_writes_to_the_terminal_and_read_returns_the_output() {
        let mut terminals = Terminals::default();
        let term = Term::spawn(&Command::new("cat"), 5, 40).unwrap();
        terminals.list.push(("1".into(), term));
        assert_eq!(terminals.remote("list", "", "", None), Ok("1".into()));
        assert!(terminals.remote("send", "2", "oi", None).is_err());
        terminals.remote("send", "1", "oi terra", None).unwrap();
        let start = std::time::Instant::now();
        while !terminals
            .remote("read", "1", "", None)
            .unwrap()
            .contains("oi terra")
        {
            assert!(start.elapsed().as_secs() < 5, "a saída não apareceu");
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
    }
}
