//! O Ctrl+clique do histórico: abre um link no navegador e um arquivo no
//! VS Code (`code -g arquivo:linha`) ou, sem ele, no app padrão do sistema.
//! O terra captura o mouse, então o terminal não abre o link sozinho.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

#[derive(Debug, PartialEq, Eq)]
pub enum Target {
    Url(String),
    /// Um arquivo ou pasta que existe, com a linha (`arquivo.rs:12`).
    File {
        path: PathBuf,
        line: Option<u32>,
    },
}

/// O que abrir para a palavra `word` (um link, `[texto](url)` do markdown,
/// ou um caminho relativo a `cwd`); `None` se não é link nem arquivo.
pub fn target(word: &str, cwd: &Path) -> Option<Target> {
    // `[texto](url)`: o que vale é a url.
    let word = word.rsplit_once("](").map_or(word, |(_, url)| url);
    let word = word
        .trim_start_matches(['(', '[', '<', '\'', '"', '`'])
        .trim_end_matches(['.', ',', ';', ':', ')', ']', '>', '\'', '"', '`', '!', '?']);
    if word.starts_with("http://") || word.starts_with("https://") {
        return Some(Target::Url(word.to_string()));
    }
    let word = word.strip_prefix("file://").unwrap_or(word);
    // `arquivo:linha` ou `arquivo:linha:coluna`, lidos do fim: o `C:` do
    // Windows também tem `:`.
    let from_end = match number(word) {
        Some((rest, n)) => match number(rest) {
            Some((file, line)) => (file, Some(line)),
            None => (rest, Some(n)),
        },
        None => (word, None),
    };
    // Senão, como antes: tudo até o primeiro `:` (`arquivo:12:texto`).
    let mut parts = word.splitn(3, ':');
    let from_start = parts
        .next()
        .map(|file| (file, parts.next().and_then(|n| n.parse().ok())));
    [Some(from_end), from_start]
        .into_iter()
        .flatten()
        .find_map(|(file, line)| {
            let path = cwd.join(file);
            (!file.is_empty() && path.exists()).then_some(Target::File { path, line })
        })
}

/// `texto:número` → (`texto`, número).
fn number(text: &str) -> Option<(&str, u32)> {
    text.rsplit_once(':')
        .and_then(|(rest, n)| Some((rest, n.parse().ok()?)))
}

/// Abre `target` num processo à parte; `false` se não deu para rodar.
pub fn open(target: &Target) -> bool {
    if cfg!(test) {
        return true;
    }
    match target {
        Target::Url(url) => system_open(url),
        Target::File { path, line } => {
            let mut arg = path.to_string_lossy().into_owned();
            if let Some(line) = line {
                arg = format!("{arg}:{line}");
            }
            code().is_some_and(|code| {
                let mut c = Command::new(code);
                c.args(["-g", &arg]);
                spawn(c)
            }) || system_open(&path.to_string_lossy())
        }
    }
}

fn system_open(target: &str) -> bool {
    // No Windows, o `explorer` abre url e arquivo sem o `cmd`, que leria o
    // `&` de uma url; o std escapa o argumento.
    let mut c = Command::new(if cfg!(windows) {
        "explorer"
    } else {
        "xdg-open"
    });
    c.arg(target);
    spawn(c)
}

/// O `code`. No Windows ele é um `code.cmd`, que o `Command::new("code")` não
/// acha: vai pelo caminho, sem o `cmd`, para o std escapar os argumentos.
fn code() -> Option<PathBuf> {
    if !cfg!(windows) {
        return Some(PathBuf::from("code"));
    }
    std::env::split_paths(&std::env::var_os("PATH")?)
        .map(|dir| dir.join("code.cmd"))
        .find(|path| path.is_file())
}

fn spawn(mut command: Command) -> bool {
    command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn links_and_existing_files_are_targets() {
        let cwd = Path::new(env!("CARGO_MANIFEST_DIR"));
        let url = |u: &str| Some(Target::Url(u.to_string()));
        assert_eq!(target("https://a.com/x.", cwd), url("https://a.com/x"));
        assert_eq!(
            target("[docs](https://a.com/d)", cwd),
            url("https://a.com/d")
        );
        assert_eq!(
            target("`src/main.rs:12`", cwd),
            Some(Target::File {
                path: cwd.join("src/main.rs"),
                line: Some(12)
            })
        );
        assert_eq!(
            target("src/main.rs:12:fn", cwd),
            Some(Target::File {
                path: cwd.join("src/main.rs"),
                line: Some(12)
            })
        );
        assert_eq!(target("palavra", cwd), None);
    }

    #[test]
    fn a_drive_like_path_keeps_its_line() {
        let file = if cfg!(windows) {
            // Absoluto, com a letra do disco.
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("src")
                .join("main.rs")
        } else {
            let dir = std::env::temp_dir().join(format!("terra-opener-{}", std::process::id()));
            std::fs::create_dir_all(dir.join("C:")).unwrap();
            std::fs::write(dir.join("C:").join("f.rs"), "").unwrap();
            dir.join("C:").join("f.rs")
        };
        let found = target(&format!("{}:12:3", file.display()), Path::new("."));
        assert_eq!(
            found,
            Some(Target::File {
                path: file.clone(),
                line: Some(12)
            })
        );
    }
}
