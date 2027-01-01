//! O login do Claude: `claude auth login` na pasta de cada conta.

use super::claude_accounts as accounts;
use super::claude_token;
use crate::engine::agent::adapters::claude::{ClaudeAdapter, command, default_json};
use crate::engine::agent::{
    AccountOption, AccountState, AccountStatus, LoginCommand, LoginFlow, LoginStrategy,
};

pub struct ClaudeLogin<'a>(pub &'a ClaudeAdapter);

impl LoginStrategy for ClaudeLogin<'_> {
    /// A Default e as pastas `~/.claude*` com credenciais.
    fn accounts(&self) -> Vec<AccountOption> {
        let Some(home) = &self.0.home else {
            return Vec::new();
        };
        accounts::discover(home, &default_json(home), self.0.default_dir().as_deref())
    }

    /// Pelas credenciais da pasta: sem elas, desconectada; vencidas e sem
    /// como renovar, precisa entrar de novo.
    fn status(&self, account: Option<&str>) -> AccountStatus {
        let dir = self
            .0
            .account_dir(account)
            .ok()
            .and_then(|dir| dir.or_else(|| self.0.default_dir()));
        let Some(dir) = dir else {
            return AccountState::Disconnected.into();
        };
        match claude_token::read(&dir) {
            Ok(c) if c.expires_within(0) && !c.refreshable => AccountState::NeedsLogin.into(),
            Ok(_) => AccountState::Ok.into(),
            Err(_) if dir.join(claude_token::CREDENTIALS).is_file() => {
                AccountState::NeedsLogin.into()
            }
            Err(_) => AccountState::Disconnected.into(),
        }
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
