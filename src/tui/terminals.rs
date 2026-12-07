//! A aba Terminal: shells do usuário numa lista ao lado, como os bots do
//! Teams. O agente do chat lê e escreve neles pelo `terra term` (pelo hub,
//! só os desta janela).

use std::path::Path;
use std::process::Command;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Padding, Paragraph};

use super::term::Term;
use crate::theme;

pub const HELP: &str = "Enter entrar no terminal · Alt+N novo terminal · Alt+↑/↓ trocar terminal · roda do mouse ou \
     Shift+PgUp/PgDn rolar · Tab trocar aba";
/// As linhas que a roda do mouse rola por vez.
const WHEEL_LINES: isize = 3;
const SIDEBAR_WIDTH: u16 = 22;

/// O id desta janela no hub: vai ao ambiente dos agentes, e o `terra term`
/// de dentro deles só alcança os terminais dela.
static WINDOW: OnceLock<String> = OnceLock::new();
/// Há terminal aberto: só aí o prompt do agente fala do `terra term`.
static OPEN: AtomicBool = AtomicBool::new(false);

pub fn set_window(id: &str) {
    let _ = WINDOW.set(id.to_string());
}

/// A variável de ambiente com o id da janela, para os agentes.
pub fn window_env() -> Option<(String, String)> {
    let id = WINDOW.get()?;
    Some((crate::orchestrator::WINDOW_ENV.to_string(), id.clone()))
}

/// O trecho do prompt do agente sobre os terminais, com algum aberto.
pub fn prompt() -> Option<&'static str> {
    (WINDOW.get().is_some() && OPEN.load(Ordering::Relaxed)).then_some(
        "O usuário tem terminais abertos na aba Terminal do terra. `terra term list` lista os \
         nomes, `terra term read <nome>` mostra a tela do terminal e `terra term send <nome> \
         <texto>` digita o texto nele e aperta Enter.",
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

    pub fn names(&self) -> Vec<&str> {
        self.list.iter().map(|(name, _)| name.as_str()).collect()
    }

    /// Abre um shell do usuário em `dir`.
    pub fn open(&mut self, dir: Option<&Path>) {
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
                self.selected = self.list.len() - 1;
                self.focus = true;
                self.error = None;
            }
            Err(err) => self.error = Some(err),
        }
        OPEN.store(!self.list.is_empty(), Ordering::Relaxed);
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
            OPEN.store(!self.list.is_empty(), Ordering::Relaxed);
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

    /// Fora do terminal: `Enter` entra (abrindo um, se não há), `Alt+N`
    /// abre outro e `Alt+↑/↓` trocam. Retorna se a tecla foi usada.
    pub fn handle_key(&mut self, key: KeyEvent, dir: Option<&Path>) -> bool {
        let alt = key.modifiers.contains(KeyModifiers::ALT);
        let total = self.list.len().max(1);
        match key.code {
            KeyCode::Enter if self.list.is_empty() => self.open(dir),
            KeyCode::Enter => self.focus = true,
            KeyCode::Char('n' | 'N') if alt => self.open(dir),
            KeyCode::Up if alt => self.selected = (self.selected + total - 1) % total,
            KeyCode::Down if alt => self.selected = (self.selected + 1) % total,
            _ => return false,
        }
        true
    }

    /// Dentro do terminal: o `Ctrl+Q` sai, o `Shift+PgUp/PgDn` rola a
    /// saída e o resto vai ao shell.
    pub fn send_key(&mut self, key: KeyEvent) {
        let page = self.main_area().height.max(2) as isize - 1;
        let shift = key.modifiers.contains(KeyModifiers::SHIFT);
        if key.code == KeyCode::Char('q') && key.modifiers.contains(KeyModifiers::CONTROL) {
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

    /// Um pedido do `terra term`: `list`, `read <nome>` ou `send <nome>
    /// <texto>`.
    pub fn remote(&mut self, op: &str, name: &str, text: &str) -> Result<String, String> {
        if op == "list" {
            return Ok(self.names().join("\n"));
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
                let mut lines = vec![Line::styled(
                    " Enter ou Alt+N abre um terminal com o seu shell.",
                    theme::muted(),
                )];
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
        let read = |t: &mut Terminals| t.remote("read", "1", "").unwrap();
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
    fn send_writes_to_the_terminal_and_read_returns_the_output() {
        let mut terminals = Terminals::default();
        let term = Term::spawn(&Command::new("cat"), 5, 40).unwrap();
        terminals.list.push(("1".into(), term));
        assert_eq!(terminals.remote("list", "", ""), Ok("1".into()));
        assert!(terminals.remote("send", "2", "oi").is_err());
        terminals.remote("send", "1", "oi terra").unwrap();
        let start = std::time::Instant::now();
        while !terminals
            .remote("read", "1", "")
            .unwrap()
            .contains("oi terra")
        {
            assert!(start.elapsed().as_secs() < 5, "a saída não apareceu");
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
    }
}
