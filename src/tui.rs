//! Interfaces ratatui: tela principal com abas (`terra cli`) e navegador de
//! workspaces (`terra workspace`).

mod app;
mod auto_answer;
mod chat;
mod config;
mod docs;
mod extensions;
mod history;
mod input;
mod login;
mod orchestrator;
pub(crate) mod teams;
mod term;
mod terminals;
mod update;
mod usage;
mod widgets;
mod workspace;

pub(crate) use chat::compact_count;
pub(crate) use usage::account_ids;

use std::collections::VecDeque;
use std::io::stdout;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use anyhow::Result;
use crossterm::cursor::SetCursorStyle;
use crossterm::event::{
    self, DisableBracketedPaste, DisableMouseCapture, EnableBracketedPaste, EnableMouseCapture,
    Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers, KeyboardEnhancementFlags,
    PopKeyboardEnhancementFlags, PushKeyboardEnhancementFlags,
};
use crossterm::execute;
use crossterm::terminal::{
    Clear, ClearType, EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode,
    enable_raw_mode, supports_keyboard_enhancement,
};
use ratatui::backend::CrosstermBackend;
use ratatui::{DefaultTerminal, Terminal};

use crate::agent::LoginCommand;
use crate::db::Db;

pub use workspace::run_workspace;

/// Intervalo das animações da tela principal (spinner e cursor piscante).
const TICK: Duration = Duration::from_millis(100);
/// Quanto esperar pela próxima tecla de uma rajada: o console do Windows
/// entrega uma colagem longa em pedaços, com intervalos curtos entre eles.
const BURST_GAP: Duration = Duration::from_millis(5);

pub use app::ConfigFiles;

/// Tela principal com a barra de abas do workspace `name`, em `dir`; sai
/// pelo botão "Sair" (`Esc`, `Enter` e confirmação) ou direto com `Ctrl+C`.
pub fn run_app(
    db: Db,
    dir: PathBuf,
    name: String,
    files: ConfigFiles,
    warnings: Vec<String>,
) -> Result<()> {
    let mut app = app::App::new(db, dir, name, files);
    for warning in warnings {
        app.warn(warning);
    }
    with_terminal(|terminal| {
        // Por cima do hook do ratatui: um panic do provedor não fecha a tela.
        crate::agent::guard::install_hook();
        // Nos terminais com o protocolo de teclado do kitty, o Shift+Enter chega
        // diferente do Enter; nos outros, Alt+Enter e Ctrl+J pulam linha.
        let enhanced = supports_keyboard_enhancement().unwrap_or(false);
        enter_app_mode(enhanced)?;
        let result = app_loop(terminal, &mut app, enhanced);
        app.save_history();
        leave_app_mode(enhanced)?;
        result
    })
}

/// Mouse para selecionar o texto do input, cursor em barra (`|`), o texto
/// colado num evento só (bracketed paste) e, quando o terminal tem, o
/// protocolo de teclado do kitty.
fn enter_app_mode(enhanced: bool) -> Result<()> {
    execute!(stdout(), EnableMouseCapture, SetCursorStyle::SteadyBar)?;
    // O console do Windows não tem; lá a colagem chega como teclas
    // ([`paste_burst`]).
    let _ = execute!(stdout(), EnableBracketedPaste);
    if enhanced {
        execute!(
            stdout(),
            PushKeyboardEnhancementFlags(KeyboardEnhancementFlags::DISAMBIGUATE_ESCAPE_CODES)
        )?;
    }
    Ok(())
}

fn leave_app_mode(enhanced: bool) -> Result<()> {
    if enhanced {
        execute!(stdout(), PopKeyboardEnhancementFlags)?;
    }
    let _ = execute!(stdout(), DisableBracketedPaste);
    execute!(
        stdout(),
        DisableMouseCapture,
        SetCursorStyle::DefaultUserShape
    )?;
    Ok(())
}

/// Roda o login do `/login` no terminal normal: o terra sai da tela, mostra
/// o link e lê o código (veja [`login`]) e a tela volta no fim. Com `many`,
/// se o login deu certo, pergunta se há outra conta: o `bool` é a resposta.
fn run_login(
    terminal: &mut DefaultTerminal,
    login: LoginCommand,
    account: &str,
    many: bool,
    enhanced: bool,
) -> Result<(std::result::Result<(), String>, bool)> {
    outside_screen(terminal, enhanced, || {
        let mut input = std::io::stdin().lock();
        let result = login::run(login, account, &mut input, &mut stdout());
        let another = many && result.is_ok() && login::ask_another(&mut input, &mut stdout());
        (result, another)
    })
}

/// Roda a interface original do provedor no terminal normal até ela sair.
fn run_original(mut original: std::process::Command) -> std::result::Result<(), String> {
    original
        .status()
        .map_err(|err| format!("não foi possível iniciar: {err}"))
        .and_then(|status| {
            status
                .success()
                .then_some(())
                .ok_or_else(|| format!("saiu com {status}"))
        })
}

/// O `terra upgrade` no terminal normal; espera o Enter para voltar, para o
/// usuário ler a saída do instalador e o que mudou.
fn run_upgrade() -> std::result::Result<(), String> {
    let result = crate::upgrade::run(false, &[]).map_err(|err| format!("{err:#}"));
    if let Err(err) = &result {
        eprintln!("\n{err}");
    }
    wait_enter();
    result
}

/// Os instaladores das extensões no terminal normal, um por vez.
fn run_extension_setup(steps: &[(String, String)]) {
    for (name, script) in steps {
        println!("\nInstalando e configurando {name}...");
        match crate::extension::setup_command(script).status() {
            Ok(status) if status.success() => {}
            Ok(status) => eprintln!("o instalador do {name} terminou com erro ({status})"),
            Err(err) => eprintln!("não foi possível rodar o instalador do {name}: {err}"),
        }
    }
    wait_enter();
}

/// Espera o Enter para voltar, para o usuário ler a saída do instalador.
fn wait_enter() {
    println!("\nEnter para voltar ao terra.");
    let mut line = String::new();
    let _ = std::io::stdin().read_line(&mut line);
}

/// Sai da tela do terra, roda `f` no terminal normal e volta.
fn outside_screen<T>(
    terminal: &mut DefaultTerminal,
    enhanced: bool,
    f: impl FnOnce() -> T,
) -> Result<T> {
    leave_app_mode(enhanced)?;
    disable_raw_mode()?;
    execute!(stdout(), LeaveAlternateScreen)?;
    let result = f();
    enable_raw_mode()?;
    execute!(stdout(), EnterAlternateScreen, Clear(ClearType::All))?;
    enter_app_mode(enhanced)?;
    // Um terminal novo desenha a tela inteira de novo. O `clear()` do
    // ratatui pergunta a posição do cursor, o que pode falhar aqui.
    *terminal = Terminal::new(CrosstermBackend::new(stdout()))?;
    Ok(result)
}

fn app_loop(terminal: &mut DefaultTerminal, app: &mut app::App, enhanced: bool) -> Result<()> {
    let mut last_tick = Instant::now();
    // Eventos já lidos por [`paste_burst`] que não eram uma colagem.
    let mut pending = VecDeque::new();
    loop {
        let size = terminal.size()?;
        app.sync_term(ratatui::layout::Rect::new(0, 0, size.width, size.height));
        terminal.draw(|frame| app.draw(frame))?;
        let next = match pending.pop_front() {
            Some(event) => Some(event),
            None if event::poll(TICK.saturating_sub(last_tick.elapsed()))? => {
                let event = event::read()?;
                match &event {
                    // Também com o terminal do provedor em foco: lá cada Enter
                    // da colagem enviaria a mensagem do `claude`.
                    Event::Key(key) if burst_char(key).is_some() => {
                        let next = || -> Result<Option<Event>> {
                            Ok(match event::poll(BURST_GAP)? {
                                true => Some(event::read()?),
                                false => None,
                            })
                        };
                        match paste_burst(*key, next, &mut pending)? {
                            Some(text) => Some(Event::Paste(text)),
                            None => pending.pop_front(),
                        }
                    }
                    _ => Some(event),
                }
            }
            None => None,
        };
        if let Some(event) = next {
            match event {
                Event::Paste(text) => app.handle_paste(&text),
                // No Windows também chegam eventos de Release; só interessa o Press.
                Event::Key(key) if key.kind == KeyEventKind::Press => {
                    if is_ctrl_c(&key) && !app.captures_keys() {
                        if !app.copy_ambient_selection() {
                            return Ok(());
                        }
                    } else if app.handle_key(key) {
                        return Ok(());
                    }
                    while let Some((login, account)) = app.take_login() {
                        let many = app.adds_many_accounts();
                        let (result, another) =
                            run_login(terminal, login, &account, many, enhanced)?;
                        app.login_finished(result);
                        if another {
                            app.add_another_account();
                        }
                    }
                    if app.take_update_install() {
                        let result = outside_screen(terminal, enhanced, run_upgrade)?;
                        app.update_finished(result);
                    }
                    let setup = app.take_extension_setup();
                    if !setup.is_empty() {
                        outside_screen(terminal, enhanced, || run_extension_setup(&setup))?;
                        app.extension_setup_finished();
                    }
                    if let Some(path) = app.take_doc_edit() {
                        let result =
                            outside_screen(terminal, enhanced, || docs::run_editor(&path))?;
                        app.doc_edited(&path, result);
                    }
                    if let Some((original, command)) = app.take_original() {
                        let result = outside_screen(terminal, enhanced, || run_original(original))?;
                        app.original_finished(&command, result);
                    }
                }
                Event::Mouse(mouse) => app.handle_mouse(mouse),
                _ => {}
            }
        }
        if last_tick.elapsed() >= TICK {
            app.tick();
            last_tick = Instant::now();
        }
    }
}

/// O caractere que uma tecla de um texto colado gera: caractere, Enter ou
/// Tab, sem Ctrl nem Alt. No console do Windows, a quebra de linha colada
/// pode chegar como Ctrl+J, e os caracteres do AltGr chegam com Ctrl+Alt.
fn burst_char(key: &KeyEvent) -> Option<char> {
    if key.kind != KeyEventKind::Press {
        return None;
    }
    let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
    let alt = key.modifiers.contains(KeyModifiers::ALT);
    match key.code {
        KeyCode::Enter if !ctrl && !alt => Some('\n'),
        KeyCode::Tab if !ctrl && !alt => Some('\t'),
        KeyCode::Char('j') if ctrl && !alt => Some('\n'),
        KeyCode::Char(c) if ctrl == alt => Some(c),
        _ => None,
    }
}

/// Nos terminais sem bracketed paste (ex.: o console do Windows), o texto
/// colado chega como teclas, uma atrás da outra, e cada Enter enviaria a
/// mensagem. Com `first` e as teclas seguintes (`next`, enquanto chegam
/// juntas), junta a rajada: se ela tem uma quebra de linha ou passa de 100
/// caracteres, é uma colagem.
/// Fora do Windows, onde a colagem quase sempre chega pelo bracketed paste,
/// uma rajada curta que só tem o Enter no fim é digitação que chegou junta
/// (terminal lento, SSH): o Enter envia.
/// Senão, as teclas (e o evento que interrompeu a rajada) vão para `pending`,
/// para serem tratadas uma a uma.
fn paste_burst(
    first: KeyEvent,
    mut next: impl FnMut() -> Result<Option<Event>>,
    pending: &mut VecDeque<Event>,
) -> Result<Option<String>> {
    let mut keys = vec![first];
    let mut text: String = burst_char(&first).into_iter().collect();
    while let Some(event) = next()? {
        match event {
            Event::Key(key) if burst_char(&key).is_some() => {
                text.extend(burst_char(&key));
                keys.push(key);
            }
            // As de Release (Windows) não contam.
            Event::Key(key) if key.kind == KeyEventKind::Release => {}
            other => {
                pending.extend(keys.drain(..).map(Event::Key));
                pending.push_back(other);
                return Ok(None);
            }
        }
    }
    if keys.len() > 1 && is_paste(&text, cfg!(windows)) {
        return Ok(Some(text));
    }
    pending.extend(keys.into_iter().map(Event::Key));
    Ok(None)
}

/// Se o texto de uma rajada de teclas é uma colagem (veja [`paste_burst`]).
fn is_paste(text: &str, windows: bool) -> bool {
    let long = text.chars().count() > chat::PASTE_LIMIT;
    let typed_enter = !windows && !long && text.find('\n') == Some(text.len() - 1);
    long || (text.contains('\n') && !typed_enter)
}

fn with_terminal<T>(f: impl FnOnce(&mut DefaultTerminal) -> Result<T>) -> Result<T> {
    let mut terminal = ratatui::init();
    let result = f(&mut terminal);
    ratatui::restore();
    result
}

/// Em raw mode o Ctrl+C não gera SIGINT; tratamos como saída em todas as telas.
/// O Ctrl+Shift+C, nos terminais que o repassam, é o copiar, não a saída; nos
/// que não repassam (GNOME Terminal...) ele chega igual ao Ctrl+C comum, que
/// então copia em vez de sair se há um trecho selecionado no chat.
fn is_ctrl_c(key: &KeyEvent) -> bool {
    key.code == KeyCode::Char('c')
        && key.modifiers.contains(KeyModifiers::CONTROL)
        && !key.modifiers.contains(KeyModifiers::SHIFT)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_burst_of_keys_is_a_paste_with_a_line_break_or_a_long_text() {
        for windows in [false, true] {
            assert!(is_paste("um\ndois", windows));
            assert!(is_paste("um\ndois\n", windows));
            assert!(is_paste(&"a".repeat(chat::PASTE_LIMIT + 1), windows));
            assert!(!is_paste("oi", windows));
        }
        // Digitado rápido, com o Enter no fim: no Windows não dá para saber.
        assert!(!is_paste("oi\n", false));
        assert!(is_paste("oi\n", true));
    }

    #[test]
    fn a_pasted_text_with_line_breaks_is_one_paste_on_the_windows_console() {
        let key = |code, modifiers| Event::Key(KeyEvent::new(code, modifiers));
        let none = KeyModifiers::NONE;
        let altgr = KeyModifiers::CONTROL | KeyModifiers::ALT;
        let mut events = VecDeque::from([
            key(KeyCode::Char('b'), none),
            key(KeyCode::Enter, none),
            key(KeyCode::Char('j'), KeyModifiers::CONTROL),
            key(KeyCode::Char('/'), altgr),
            key(KeyCode::Enter, none),
            key(KeyCode::Char('c'), none),
        ]);
        let mut pending = VecDeque::new();
        let pasted = paste_burst(
            KeyEvent::new(KeyCode::Char('a'), none),
            || Ok(events.pop_front()),
            &mut pending,
        )
        .unwrap();
        assert_eq!(pasted.as_deref(), Some("ab\n\n/\nc"));
        assert!(pending.is_empty());
    }

    #[test]
    fn ctrl_shift_c_is_copy_not_quit() {
        let key = |c, modifiers| KeyEvent::new(KeyCode::Char(c), modifiers);
        assert!(is_ctrl_c(&key('c', KeyModifiers::CONTROL)));
        assert!(!is_ctrl_c(&key(
            'c',
            KeyModifiers::CONTROL | KeyModifiers::SHIFT
        )));
        assert!(!is_ctrl_c(&key(
            'C',
            KeyModifiers::CONTROL | KeyModifiers::SHIFT
        )));
    }
}
