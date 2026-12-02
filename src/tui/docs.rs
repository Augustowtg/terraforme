//! Aba Docs: à esquerda, as pastas e os arquivos `.md` de `/docs` (`↑/↓`
//! escolhem, `Enter` abre a pasta ou o arquivo, `←`/`Backspace` sobem); à
//! direita, o arquivo em markdown (`PgUp/PgDn` rolam). Liga e desliga na
//! seção Teams da aba Configurações.

use std::fs;
use std::path::PathBuf;

use crossterm::event::{KeyCode, KeyEvent};
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Padding, Paragraph};

use super::history::{Entry, History};
use crate::theme;

pub const HELP: &str = "↑/↓ escolher · Enter abrir · ←/Backspace voltar · PgUp/PgDn rolar · Tab trocar aba · Esc ir para Sair";
/// A pasta da documentação, a partir do diretório do terra.
const ROOT: &str = "docs";
const SIDEBAR_WIDTH: u16 = 30;

struct Item {
    name: String,
    dir: bool,
}

pub struct DocsView {
    root: PathBuf,
    /// A pasta aberta, dentro de `root`.
    dir: PathBuf,
    items: Vec<Item>,
    selected: usize,
    page: History,
    loaded: bool,
}

impl Default for DocsView {
    fn default() -> Self {
        Self::new(PathBuf::from(ROOT))
    }
}

impl DocsView {
    fn new(root: PathBuf) -> Self {
        Self {
            dir: root.clone(),
            root,
            items: Vec::new(),
            selected: 0,
            page: History::default(),
            loaded: false,
        }
    }

    /// Lê a pasta na primeira vez que a aba abre.
    pub fn open(&mut self) {
        if !self.loaded {
            self.loaded = true;
            self.load();
        }
    }

    /// As pastas e os `.md` da pasta aberta, as pastas primeiro.
    fn load(&mut self) {
        let mut items: Vec<Item> = fs::read_dir(&self.dir)
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|e| {
                let name = e.file_name().to_string_lossy().into_owned();
                let dir = e.path().is_dir();
                (dir || name.ends_with(".md")).then_some(Item { name, dir })
            })
            .collect();
        items.sort_by(|a, b| b.dir.cmp(&a.dir).then(a.name.cmp(&b.name)));
        self.items = items;
        self.selected = 0;
    }

    fn enter(&mut self) {
        let Some(item) = self.items.get(self.selected) else {
            return;
        };
        let path = self.dir.join(&item.name);
        if item.dir {
            self.dir = path;
            self.load();
            return;
        }
        let text = fs::read_to_string(&path).unwrap_or_else(|e| format!("Não abriu: {e}"));
        self.page = History::default();
        self.page.push(Entry::Assistant(text));
    }

    fn up(&mut self) {
        if self.dir != self.root {
            self.dir.pop();
            self.load();
        }
    }

    pub fn handle_key(&mut self, key: KeyEvent) -> bool {
        match key.code {
            KeyCode::Up => self.selected = self.selected.saturating_sub(1),
            KeyCode::Down => {
                self.selected = (self.selected + 1).min(self.items.len().saturating_sub(1))
            }
            KeyCode::Enter => self.enter(),
            KeyCode::Left | KeyCode::Backspace => self.up(),
            KeyCode::PageUp => self.page.scroll_up(10),
            KeyCode::PageDown => self.page.scroll_down(10),
            _ => return false,
        }
        true
    }

    pub fn draw(&self, frame: &mut Frame, area: Rect) {
        let [side, main] =
            Layout::horizontal([Constraint::Length(SIDEBAR_WIDTH), Constraint::Fill(1)])
                .areas(area);
        let lines: Vec<Line> = self
            .items
            .iter()
            .enumerate()
            .map(|(i, item)| {
                let style = if i == self.selected {
                    theme::focused()
                } else {
                    theme::text()
                };
                let marker = if i == self.selected {
                    theme::FOCUS_MARKER
                } else {
                    " "
                };
                let icon = if item.dir { "📁" } else { "📄" };
                Line::from(Span::styled(
                    format!("{marker} {icon} {}", item.name),
                    style,
                ))
            })
            .collect();
        let lines = if lines.is_empty() {
            vec![Line::styled("Sem documentos", theme::muted())]
        } else {
            lines
        };
        let title = format!(" {} ", self.dir.display());
        let block = Block::bordered()
            .border_type(BorderType::Rounded)
            .border_style(theme::border())
            .title(title)
            .padding(Padding::horizontal(1));
        frame.render_widget(Paragraph::new(lines).block(block), side);
        let empty = vec![Line::styled(" Escolha um arquivo .md.", theme::muted())];
        self.page.draw(frame, main, empty);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lists_folders_first_and_opens_a_page() {
        let root = std::env::temp_dir().join(format!("terra-docs-{}", std::process::id()));
        fs::create_dir_all(root.join("api")).unwrap();
        fs::write(root.join("a.md"), "# A").unwrap();
        fs::write(root.join("b.txt"), "x").unwrap();
        let mut view = DocsView::new(root.clone());
        view.open();
        assert_eq!(view.items.len(), 2);
        assert!(view.items[0].dir);
        view.handle_key(KeyEvent::from(KeyCode::Down));
        view.handle_key(KeyEvent::from(KeyCode::Enter));
        assert_eq!(view.page.entries().len(), 1);
        view.selected = 0;
        view.handle_key(KeyEvent::from(KeyCode::Enter));
        assert_eq!(view.dir, root.join("api"));
        view.handle_key(KeyEvent::from(KeyCode::Left));
        assert_eq!(view.dir, root);
        fs::remove_dir_all(root).unwrap();
    }
}
