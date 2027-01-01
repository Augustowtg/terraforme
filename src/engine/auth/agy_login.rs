//! O login do Antigravity: `agy login`, com uma pasta de dados por conta.
//!
//! A Default é a do `agy` do usuário: `~/.gemini`, com o token no chaveiro do
//! sistema, que só guarda um. Cada outra conta é uma pasta `~/.gemini-conta-N`,
//! que o `agy` usa no lugar da `~/.gemini` com `--gemini_dir` (o `HOME` não
//! muda, e o agente segue com o git e o ssh do usuário), e
//! `AGY_CLI_FORCE_FILE_TOKEN_STORAGE` guarda o token nela, sem tocar no
//! chaveiro. Conferido no `agy` 1.6.6; as duas opções não estão no `--help`.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::engine::agent::adapters::antigravity::{self, catalog};
use crate::engine::agent::{
    AccountOption, AccountState, AccountStatus, LoginCommand, LoginFlow, LoginStrategy,
};

/// Nome das pastas de conta: `.gemini-conta-<n>`.
const PREFIX: &str = ".gemini";
/// O token de uma conta, dentro da pasta dela.
const TOKEN: &str = "antigravity-cli/antigravity-oauth-token";
/// O e-mail da conta, que o terra guarda depois do login para a Config.
const EMAIL: &str = "terraforme-email";

/// O `agy` numa conta.
#[derive(Debug, Clone)]
pub struct Agy {
    pub bin: PathBuf,
    /// A pasta da conta; `None` é a Default.
    pub dir: Option<PathBuf>,
}

impl Agy {
    pub fn command(&self) -> Command {
        let mut cmd = antigravity::command(&self.bin);
        self.select_account(&mut cmd);
        cmd
    }

    /// Faz o `cmd` (o `agy`, direto ou num lançador) usar a conta.
    pub fn select_account(&self, cmd: &mut Command) {
        if let Some(dir) = &self.dir {
            cmd.arg(format!("--gemini_dir={}", dir.display()));
            cmd.env("AGY_CLI_FORCE_FILE_TOKEN_STORAGE", "true");
        }
    }

    /// `agy login`, no terminal: abre o navegador, e o próprio `agy` pede o
    /// código ou o plano quando precisa.
    fn login(self) -> LoginCommand {
        let mut cmd = self.command();
        cmd.arg("login");
        let mut login = LoginCommand::new(cmd, LoginFlow::Terminal);
        login.on_success = Some(Box::new(move || self.save_email()));
        login
    }

    fn save_email(&self) {
        if let Some(dir) = &self.dir
            && let Ok(status) = catalog::run(self, &["login", "--status"])
            && let Some(email) = parse_email(&status)
        {
            // Sem o e-mail, a conta aparece com o nome da pasta.
            let _ = fs::write(dir.join(EMAIL), email);
        }
    }
}

/// `Signed in as eu@gmail.com (Google OAuth).` → `eu@gmail.com`.
fn parse_email(status: &str) -> Option<&str> {
    let (_, rest) = status.split_once("Signed in as ")?;
    rest.split_whitespace().next().filter(|e| e.contains('@'))
}

/// A pasta da conta `id`, se ela existir. Só aceita nomes de conta, para um
/// valor salvo não apontar para outro lugar.
pub fn account_dir(home: &Path, id: &str) -> Option<PathBuf> {
    let path = home.join(id);
    (account_number(id).is_some() && path.is_dir()).then_some(path)
}

fn account_number(id: &str) -> Option<u32> {
    id.strip_prefix(PREFIX)?
        .strip_prefix("-conta-")?
        .parse()
        .ok()
}

pub struct AntigravityLogin<'a> {
    pub bin: Option<&'a Path>,
    pub home: Option<&'a Path>,
}

impl LoginStrategy for AntigravityLogin<'_> {
    /// A Default e as pastas `~/.gemini-conta-N` com token.
    fn accounts(&self) -> Vec<AccountOption> {
        let Some(home) = self.home else {
            return Vec::new();
        };
        let mut found: Vec<(u32, String)> = fs::read_dir(home)
            .into_iter()
            .flatten()
            .flatten()
            .filter(|entry| entry.path().join(TOKEN).is_file())
            .filter_map(|entry| {
                let id = entry.file_name().to_string_lossy().into_owned();
                Some((account_number(&id)?, id))
            })
            .collect();
        found.sort();
        let default = AccountOption {
            id: None,
            label: "Default".to_string(),
        };
        std::iter::once(default)
            .chain(found.into_iter().map(|(_, id)| AccountOption {
                label: fs::read_to_string(home.join(&id).join(EMAIL)).unwrap_or(id.clone()),
                id: Some(id),
            }))
            .collect()
    }

    /// Pelo `agy login --status`, que também informa o e-mail. Uma conta
    /// adicionada que não responde com o login precisa entrar de novo; a
    /// Default, sem ele, está desconectada.
    fn status(&self, account: Option<&str>) -> AccountStatus {
        let dir = match account {
            Some(id) => match self.home.and_then(|home| account_dir(home, id)) {
                Some(dir) => Some(dir),
                None => return AccountState::Disconnected.into(),
            },
            None => None,
        };
        let Some(bin) = self.bin else {
            return AccountState::Disconnected.into();
        };
        let agy = Agy {
            bin: bin.to_path_buf(),
            dir,
        };
        let status = catalog::run(&agy, &["login", "--status"]);
        match status.as_deref().ok().and_then(parse_email) {
            Some(email) => AccountStatus {
                state: AccountState::Ok,
                email: Some(email.to_string()),
            },
            None if account.is_some() => AccountState::NeedsLogin.into(),
            None => AccountState::Disconnected.into(),
        }
    }

    fn login(&self, account: Option<&str>) -> Option<LoginCommand> {
        let dir = match account {
            Some(id) => Some(account_dir(self.home?, id)?),
            None => None,
        };
        let bin = self.bin?.to_path_buf();
        Some(Agy { bin, dir }.login())
    }

    fn new_login(&self) -> Option<LoginCommand> {
        let bin = self.bin?.to_path_buf();
        let dir = super::login::new_account_dir(self.home?, PREFIX, TOKEN).ok()?;
        Some(
            Agy {
                bin,
                dir: Some(dir),
            }
            .login(),
        )
    }

    /// Os erros do `agy` sem login: "authentication failed or timed out" e
    /// "authentication required" ou, em versões
    /// anteriores, "You are not logged into Antigravity".
    fn error_words(&self) -> &'static [&'static str] {
        &[
            "not logged in",
            "authentication failed",
            "authentication required",
        ]
    }

    /// O login não roda sem o `agy` ou sem a pasta da conta escolhida.
    fn help(&self) -> Option<String> {
        Some(match self.bin {
            None => "O Antigravity não está instalado: instale o `agy` para entrar.".to_string(),
            Some(_) => "A conta escolhida não existe mais: escolha outra na Config.".to_string(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_new_login_adds_an_account_in_its_own_folder() {
        let home = tempfile::tempdir().unwrap();
        let home = home.path();
        let strategy = AntigravityLogin {
            bin: Some(Path::new("agy")),
            home: Some(home),
        };
        for n in 1..=2 {
            let login = strategy.new_login().unwrap();
            let dir = home.join(format!(".gemini-conta-{n}"));
            let args: Vec<_> = login.command.get_args().collect();
            let flag = format!("--gemini_dir={}", dir.display());
            assert_eq!(args, [flag.as_str(), "login"]);
            assert_eq!(login.command.get_envs().count(), 1, "o token em arquivo");
            assert_eq!(login.flow, LoginFlow::Terminal);
            assert_eq!(strategy.accounts().len(), n, "sem token, não é conta");
            fs::create_dir_all(dir.join("antigravity-cli")).unwrap();
            fs::write(dir.join(TOKEN), "{}").unwrap();
        }
        fs::write(home.join(".gemini-conta-1").join(EMAIL), "eu@gmail.com").unwrap();
        let found: Vec<_> = strategy
            .accounts()
            .into_iter()
            .map(|a| (a.id, a.label))
            .collect();
        assert_eq!(
            found,
            [
                (None, "Default".to_string()),
                (Some(".gemini-conta-1".into()), "eu@gmail.com".into()),
                (Some(".gemini-conta-2".into()), ".gemini-conta-2".into()),
            ]
        );
    }

    #[test]
    fn login_runs_agy_login_in_the_chosen_account() {
        let home = tempfile::tempdir().unwrap();
        fs::create_dir_all(home.path().join(".gemini-conta-1")).unwrap();
        let strategy = AntigravityLogin {
            bin: Some(Path::new("agy")),
            home: Some(home.path()),
        };
        // A Default é a do `agy`: sem pasta nem variável.
        let login = strategy.login(None).unwrap();
        assert_eq!(login.command.get_args().collect::<Vec<_>>(), ["login"]);
        assert_eq!(login.command.get_envs().count(), 0);
        let login = strategy.login(Some(".gemini-conta-1")).unwrap();
        assert_eq!(login.command.get_args().count(), 2);
        assert!(strategy.login(Some(".gemini-conta-9")).is_none());
        assert!(strategy.login(Some("../fora")).is_none());
    }

    #[test]
    fn the_email_comes_from_the_login_status() {
        assert_eq!(
            parse_email("Signed in as eu@gmail.com (Google OAuth).\n"),
            Some("eu@gmail.com")
        );
        assert_eq!(parse_email("Error: not signed in"), None);
    }
}
