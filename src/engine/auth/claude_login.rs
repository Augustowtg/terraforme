//! O login do Claude: `claude auth login` na pasta de cada conta.

use super::claude_accounts as accounts;
use crate::engine::agent::adapters::claude::{ClaudeAdapter, command, default_json};
use crate::engine::agent::{AccountOption, LoginCommand, LoginFlow, LoginStrategy};

pub struct ClaudeLogin<'a>(pub &'a ClaudeAdapter);

impl LoginStrategy for ClaudeLogin<'_> {
    /// A Default e as pastas `~/.claude*` com credenciais.
    fn accounts(&self) -> Vec<AccountOption> {
        let Some(home) = &self.0.home else {
            return Vec::new();
        };
        accounts::discover(home, &default_json(home), self.0.default_dir().as_deref())
    }

    /// `claude auth login` na pasta da conta, com o e-mail dela já
    /// preenchido na página de login.
    fn login(&self, account: Option<&str>) -> Option<LoginCommand> {
        let bin = self.0.bin.as_ref()?;
        let dir = self.0.account_dir(account).ok()?;
        let json = match &dir {
            Some(dir) => dir.join(".claude.json"),
            None => default_json(self.0.home.as_deref()?),
        };
        let mut cmd = command(bin);
        cmd.args(["auth", "login"]);
        if let Some(email) = accounts::email(&json) {
            cmd.args(["--email", &email]);
        }
        if let Some(dir) = dir {
            cmd.env("CLAUDE_CONFIG_DIR", dir);
        }
        Some(LoginCommand::new(cmd, LoginFlow::PastedCode))
    }

    /// `claude auth login` numa pasta de conta nova (`~/.claude-conta-N`),
    /// sem e-mail: a página de login pede a conta. Com as credenciais, a
    /// pasta vira uma conta da Config.
    fn new_login(&self) -> Option<LoginCommand> {
        let bin = self.0.bin.as_ref()?;
        let dir = accounts::create_new(self.0.home.as_deref()?).ok()?;
        let mut cmd = command(bin);
        cmd.args(["auth", "login"]);
        cmd.env("CLAUDE_CONFIG_DIR", dir);
        Some(LoginCommand::new(cmd, LoginFlow::PastedCode))
    }

    /// Os avisos de login do `claude`: "Failed to authenticate", "OAuth token
    /// revoked" e "Please log in again".
    fn error_words(&self) -> &'static [&'static str] {
        &["authenticate", "oauth", "log in again"]
    }
}
