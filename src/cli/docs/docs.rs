//! Aba Docs: à esquerda, as pastas e os arquivos `.md` de `/docs` (`↑/↓`
//! escolhem, `Enter` abre a pasta ou o arquivo, `←`/`Backspace` sobem); à
//! direita, o arquivo em markdown (`PgUp/PgDn` ou `Shift+Alt+↑/↓` rolam; o
//! mouse seleciona e copia). `Ctrl+F` procura pelo nome dos arquivos e
//! `Ctrl+Shift+F` pelo texto. `e` edita o arquivo escolhido e `n` cria um
//! `.md` na pasta aberta, os dois no editor do terminal. Liga e desliga na seção Teams da aba
//! Configurações.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus};

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Padding, Paragraph};

use crate::cli::chat::history::{Entry, History};
use crate::platform::clipboard;
use crate::platform::host::Host;
use crate::theme;

pub fn help() -> String {
    let (names, text) = Host::current().find();
    format!(
        "↑/↓ escolher · Enter abrir · ← voltar · PgUp/PgDn ou Shift+Alt+↑/↓ rolar · {names} nomes · {text} texto · e editar · n novo · mouse seleciona · Tab aba · Esc Sair"
    )
}
/// A pasta da documentação, a partir do diretório do terra.
const ROOT: &str = "docs";
const SIDEBAR_WIDTH: u16 = 30;
const WHEEL_LINES: usize = 3;

struct Item {
    name: String,
    dir: bool,
}

struct Search {
    query: String,
    /// Procura no texto dos arquivos, e não no nome.
    content: bool,
}

pub struct DocsView {
    root: PathBuf,
    /// A pasta aberta, dentro de `root`.
    dir: PathBuf,
    items: Vec<Item>,
    selected: usize,
    page: History,
    /// Com a pesquisa aberta, `items` são os achados, com o caminho em `root`.
    search: Option<Search>,
    /// Com `n`, o nome do `.md` novo sendo digitado.
    new_name: Option<String>,
    /// O arquivo para o laço da tela abrir no editor ([`Self::take_edit`]).
    edit: Option<PathBuf>,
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
            search: None,
            new_name: None,
            edit: None,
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

    /// O caminho do item escolhido e se é uma pasta.
    fn selected_path(&self) -> Option<(PathBuf, bool)> {
        let item = self.items.get(self.selected)?;
        let base = match self.search {
            Some(_) => &self.root,
            None => &self.dir,
        };
        Some((base.join(&item.name), item.dir))
    }

    fn enter(&mut self) {
        let Some((path, dir)) = self.selected_path() else {
            return;
        };
        if dir {
            self.dir = path;
            self.load();
            return;
        }
        let text = fs::read_to_string(&path).unwrap_or_else(|e| format!("Não abriu: {e}"));
        self.show(text);
    }

    fn show(&mut self, text: String) {
        self.page = History::default();
        self.page.push(Entry::Assistant(text));
        self.page.to_top();
    }

    /// Cria o `.md` com o nome digitado na pasta aberta (se já existe, só
    /// abre) e o manda para o editor.
    fn create(&mut self) {
        let Some(name) = self.new_name.take() else {
            return;
        };
        let name = name.trim();
        // Só um nome: barras ou `..` levariam o arquivo para fora da pasta aberta.
        if name.is_empty() || name.contains(['/', '\\']) || name.starts_with('.') {
            return;
        }
        let name = match name.strip_suffix(".md") {
            Some(_) => name.to_string(),
            None => format!("{name}.md"),
        };
        let path = self.dir.join(&name);
        if !path.exists() {
            let title = format!("# {}\n", name.trim_end_matches(".md"));
            if let Err(e) = fs::create_dir_all(&self.dir).and_then(|_| fs::write(&path, title)) {
                self.show(format!("Não criou {}: {e}", path.display()));
                return;
            }
        }
        self.edit = Some(path);
    }

    /// O arquivo que `e` ou `n` pediram para editar.
    pub fn take_edit(&mut self) -> Option<PathBuf> {
        self.edit.take()
    }

    /// Volta do editor: relê a lista e mostra o arquivo editado.
    pub fn edited(&mut self, path: &Path, result: std::io::Result<ExitStatus>) {
        self.search = None;
        if let Some(dir) = path.parent() {
            self.dir = dir.to_path_buf();
        }
        self.load();
        if let Some(i) = self
            .items
            .iter()
            .position(|i| self.dir.join(&i.name) == path)
        {
            self.selected = i;
            self.enter();
        }
        if let Err(e) = result {
            self.show(format!("Não abriu o editor: {e}"));
        }
    }

    /// Refaz a lista com os `.md` que batem com a pesquisa.
    fn find(&mut self) {
        let Some(search) = &self.search else {
            return;
        };
        let query = search.query.to_lowercase();
        // shortcut: relê os arquivos a cada tecla; indexar se `docs/` crescer muito.
        let mut names: Vec<String> = md_files(&self.root)
            .into_iter()
            .filter_map(|path| {
                let name = path.strip_prefix(&self.root).ok()?;
                let name = name.to_string_lossy().into_owned();
                let text = if search.content {
                    fs::read_to_string(&path).ok()?
                } else {
                    path.file_name()?.to_string_lossy().into_owned()
                };
                text.to_lowercase().contains(&query).then_some(name)
            })
            .collect();
        names.sort();
        self.items = names
            .into_iter()
            .map(|name| Item { name, dir: false })
            .collect();
        self.selected = 0;
        self.enter();
    }

    pub fn paste(&mut self, text: &str) {
        if let Some(name) = &mut self.new_name {
            name.extend(text.chars().filter(|c| !c.is_control()));
        } else if let Some(search) = &mut self.search {
            search
                .query
                .extend(text.chars().filter(|c| !c.is_control()));
            self.find();
        }
    }

    pub fn tick(&mut self) {
        self.page.tick();
    }

    /// A roda rola a página; arrastar nela seleciona e copia.
    pub fn handle_mouse(&mut self, mouse: MouseEvent) {
        let (column, row) = (mouse.column, mouse.row);
        let text = match mouse.kind {
            MouseEventKind::ScrollUp => {
                self.page.scroll_up(WHEEL_LINES);
                None
            }
            MouseEventKind::ScrollDown => {
                self.page.scroll_down(WHEEL_LINES);
                None
            }
            MouseEventKind::Down(MouseButton::Left) if self.page.contains(column, row) => {
                self.page.mouse_down(column, row)
            }
            MouseEventKind::Drag(MouseButton::Left) => {
                self.page.mouse_drag(column, row);
                None
            }
            MouseEventKind::Up(MouseButton::Left) => self.page.mouse_up(column, row),
            _ => None,
        };
        if let Some(text) = text {
            clipboard::copy(&text);
        }
    }

    /// Copia a seleção da página; `false` sem seleção.
    pub fn copy_selection(&mut self) -> bool {
        let Some(text) = self.page.selected_text() else {
            return false;
        };
        clipboard::copy(&text);
        self.page.clear_selection();
        true
    }

    fn up(&mut self) {
        if self.dir != self.root {
            self.dir.pop();
            self.load();
        }
    }

    pub fn handle_key(&mut self, key: KeyEvent) -> bool {
        let shift_alt = key
            .modifiers
            .contains(KeyModifiers::SHIFT | KeyModifiers::ALT);
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        let alt = key.modifiers.contains(KeyModifiers::ALT);
        if let Some(name) = &mut self.new_name {
            match key.code {
                KeyCode::Esc => self.new_name = None,
                KeyCode::Enter => self.create(),
                KeyCode::Backspace => {
                    name.pop();
                }
                // Ctrl+Alt é o AltGr.
                KeyCode::Char(c) if ctrl == alt => name.push(c),
                _ => {}
            }
            return true;
        }
        // No VS Code, o Ctrl+F é dele: lá o Alt+F também procura.
        if let Some(shift) = Host::current().is_find(&key) {
            // Muitos terminais não distinguem o Ctrl+Shift+F: um segundo
            // Ctrl+F troca de nome para texto.
            let (query, by_name) = match self.search.take() {
                Some(s) => (s.query, !s.content),
                None => (String::new(), false),
            };
            self.search = Some(Search {
                query,
                content: shift || by_name,
            });
            self.find();
            return true;
        }
        if let Some(search) = &mut self.search {
            match key.code {
                KeyCode::Esc => {
                    self.search = None;
                    self.load();
                    return true;
                }
                KeyCode::Backspace => {
                    search.query.pop();
                    self.find();
                    return true;
                }
                // Ctrl+Alt é o AltGr.
                KeyCode::Char(c) if ctrl == alt => {
                    search.query.push(c);
                    self.find();
                    return true;
                }
                KeyCode::Up | KeyCode::Down if !shift_alt => {
                    self.selected = if key.code == KeyCode::Up {
                        self.selected.saturating_sub(1)
                    } else {
                        (self.selected + 1).min(self.items.len().saturating_sub(1))
                    };
                    self.enter();
                    return true;
                }
                KeyCode::Left => return true,
                _ => {}
            }
        }
        match key.code {
            KeyCode::Up if shift_alt => self.page.scroll_up(10),
            KeyCode::Down if shift_alt => self.page.scroll_down(10),
            KeyCode::Up => self.selected = self.selected.saturating_sub(1),
            KeyCode::Down => {
                self.selected = (self.selected + 1).min(self.items.len().saturating_sub(1))
            }
            KeyCode::Enter => self.enter(),
            KeyCode::Char('e') if !ctrl && !alt => {
                if let Some((path, false)) = self.selected_path() {
                    self.edit = Some(path);
                }
            }
            KeyCode::Char('n') if !ctrl && !alt => self.new_name = Some(String::new()),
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
        let title = match &self.search {
            _ if self.new_name.is_some() => " Novo .md ".to_string(),
            Some(s) if s.content => " Procurar no texto ".to_string(),
            Some(_) => " Procurar nomes ".to_string(),
            None => format!(" {} ", self.dir.display()),
        };
        let block = Block::bordered()
            .border_type(BorderType::Rounded)
            .border_style(theme::border())
            .title(title)
            .padding(Padding::horizontal(1));
        let mut inner = block.inner(side);
        frame.render_widget(block, side);
        if let Some(search) = &self.search {
            let [input, list] =
                Layout::vertical([Constraint::Length(2), Constraint::Fill(1)]).areas(inner);
            let query = Line::styled(format!("🔍 {}▏", search.query), theme::text());
            frame.render_widget(Paragraph::new(query), input);
            inner = list;
        } else if let Some(name) = &self.new_name {
            let [input, list] =
                Layout::vertical([Constraint::Length(2), Constraint::Fill(1)]).areas(inner);
            let name = Line::styled(format!("📝 {name}▏"), theme::text());
            frame.render_widget(Paragraph::new(name), input);
            inner = list;
        }
        // A lista rola para o item escolhido ficar à vista.
        let top = (self.selected + 1).saturating_sub(inner.height as usize);
        frame.render_widget(Paragraph::new(lines).scroll((top as u16, 0)), inner);
        let empty = vec![Line::styled(" Escolha um arquivo .md.", theme::muted())];
        self.page.draw(frame, main, empty);
    }
}

/// Abre `path` no editor do terminal (`$VISUAL`, `$EDITOR`; sem eles, `nano`
/// ou o `notepad` no Windows) e espera fechar.
pub fn run_editor(path: &Path) -> std::io::Result<ExitStatus> {
    let editor = std::env::var("VISUAL")
        .or_else(|_| std::env::var("EDITOR"))
        .unwrap_or_default();
    let fallback = if cfg!(windows) { "notepad" } else { "nano" };
    let mut parts = editor.split_whitespace();
    Command::new(parts.next().unwrap_or(fallback))
        .args(parts)
        .arg(path)
        .status()
}

/// Os `.md` de `dir` e das subpastas; links para pastas não são seguidos.
fn md_files(dir: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    for e in fs::read_dir(dir).into_iter().flatten().flatten() {
        let path = e.path();
        if e.file_type().is_ok_and(|t| t.is_dir()) {
            files.extend(md_files(&path));
        } else if path.is_file() && path.extension().is_some_and(|x| x == "md") {
            files.push(path);
        }
    }
    files
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;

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

    fn temp(name: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!("terra-docs-{name}-{}", std::process::id()));
        fs::create_dir_all(root.join("api")).unwrap();
        root
    }

    fn found(view: &DocsView) -> Vec<&str> {
        view.items.iter().map(|i| i.name.as_str()).collect()
    }

    #[test]
    fn e_edits_and_n_creates_a_file() {
        let root = temp("edit");
        fs::write(root.join("a.md"), "# A").unwrap();
        let mut view = DocsView::new(root.clone());
        view.open();
        view.selected = 1;
        view.handle_key(KeyEvent::from(KeyCode::Char('e')));
        assert_eq!(view.take_edit(), Some(root.join("a.md")));
        view.handle_key(KeyEvent::from(KeyCode::Char('n')));
        view.paste("novo");
        view.handle_key(KeyEvent::from(KeyCode::Enter));
        let path = root.join("novo.md");
        assert_eq!(view.take_edit(), Some(path.clone()));
        assert_eq!(fs::read_to_string(&path).unwrap(), "# novo\n");
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn page_opens_at_the_top() {
        let root = temp("top");
        let text: String = (0..100).map(|i| format!("linha{i}\n\n")).collect();
        fs::write(root.join("a.md"), text).unwrap();
        let mut view = DocsView::new(root.clone());
        view.open();
        view.selected = 1;
        view.handle_key(KeyEvent::from(KeyCode::Enter));
        let mut tall = Terminal::new(TestBackend::new(80, 300)).unwrap();
        tall.draw(|f| view.draw(f, f.area())).unwrap();
        view.page.scroll_down(1);
        let mut terminal = Terminal::new(TestBackend::new(80, 20)).unwrap();
        terminal.draw(|f| view.draw(f, f.area())).unwrap();
        let screen = format!("{:?}", terminal.backend().buffer());
        assert!(screen.contains("linha0"));
        assert!(!screen.contains("linha99"));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn ctrl_f_finds_a_file_by_name() {
        let root = temp("name");
        fs::write(root.join("api/Login.md"), "x").unwrap();
        fs::write(root.join("a.md"), "login").unwrap();
        let mut view = DocsView::new(root.clone());
        view.open();
        view.handle_key(KeyEvent::new(KeyCode::Char('f'), KeyModifiers::CONTROL));
        view.paste("login");
        let name = Path::new("api").join("Login.md");
        assert_eq!(found(&view), [name.to_str().unwrap()]);
        assert_eq!(view.page.entries().len(), 1);
        view.handle_key(KeyEvent::from(KeyCode::Esc));
        assert_eq!(found(&view), ["api", "a.md"]);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn ctrl_shift_f_finds_a_file_by_text() {
        let root = temp("text");
        fs::write(root.join("api/b.md"), "Token secreto").unwrap();
        fs::write(root.join("token.md"), "nada").unwrap();
        let mut view = DocsView::new(root.clone());
        view.open();
        let mods = KeyModifiers::CONTROL | KeyModifiers::SHIFT;
        view.handle_key(KeyEvent::new(KeyCode::Char('F'), mods));
        for c in "token".chars() {
            view.handle_key(KeyEvent::from(KeyCode::Char(c)));
        }
        let name = Path::new("api").join("b.md");
        assert_eq!(found(&view), [name.to_str().unwrap()]);
        fs::remove_dir_all(root).unwrap();
    }
}
