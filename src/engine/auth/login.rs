//! O login de contas (padrão Strategy).
//!
//! Cada provedor tem a sua [`LoginStrategy`]: quais contas existem, como
//! entrar de novo numa delas e como adicionar outra. O `/login`, o
//! `/new-login` e a página de provedor da Config usam só este
//! contrato, pelo [`ChatAdapter`](crate::engine::agent::ChatAdapter), então um provedor novo
//! ganha todos eles ao implementar a estratégia dele.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::engine::agent::AccountOption;

/// Como está o login de uma conta (a bola na página de provedor).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AccountState {
    /// Com login: verde.
    Ok,
    /// A conta existe, mas precisa entrar de novo: amarelo.
    NeedsLogin,
    /// Sem login, ou o provedor não está instalado: cinza.
    Disconnected,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountStatus {
    pub state: AccountState,
    /// O e-mail da conta, quando o provedor informa e o nome dela não traz.
    pub email: Option<String>,
}

impl From<AccountState> for AccountStatus {
    fn from(state: AccountState) -> Self {
        Self { state, email: None }
    }
}

/// Como um provedor entra nas contas dele.
pub trait LoginStrategy {
    /// As contas, a Default primeiro. Vazio quando o provedor não tem contas.
    fn accounts(&self) -> Vec<AccountOption> {
        Vec::new()
    }

    /// Como está o login da conta `account`. Pode rodar o CLI do provedor:
    /// chamar fora da thread da tela.
    fn status(&self, _account: Option<&str>) -> AccountStatus {
        AccountState::Ok.into()
    }
    /// O login na conta `account` (`None` é a Default). `None` quando o
    /// provedor não tem login pelo terra.
    fn login(&self, _account: Option<&str>) -> Option<LoginCommand> {
        None
    }

    /// O login numa conta nova, sem mexer nas que já existem. `None` quando
    /// o provedor só tem uma conta.
    fn new_login(&self) -> Option<LoginCommand> {
        None
    }

    /// Trechos, em minúsculas, dos erros que pedem um novo login.
    fn error_words(&self) -> &'static [&'static str] {
        &[]
    }

    /// Como entrar quando [`login`](Self::login) é `None`.
    fn help(&self) -> Option<String> {
        None
    }
}

/// Como o comando de login conversa com o usuário.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoginFlow {
    /// O terra fica no meio: mostra o link e lê o código (`claude auth login`).
    PastedCode,
    /// O comando usa o terminal direto (`agy login`).
    Terminal,
}

/// O comando de um login, que roda fora da tela do terra.
pub struct LoginCommand {
    pub command: Command,
    pub flow: LoginFlow,
    /// O que fazer quando o login dá certo (ex.: guardar o e-mail da conta).
    pub on_success: Option<Box<dyn FnOnce()>>,
}

impl LoginCommand {
    pub fn new(command: Command, flow: LoginFlow) -> Self {
        Self {
            command,
            flow,
            on_success: None,
        }
    }
}

/// Cria a pasta de uma conta nova em `home`: a primeira `<prefix>-conta-N`
/// sem o arquivo `credentials`. Uma pasta sem ele (de um login que não
/// terminou) não é conta e é usada de novo.
pub fn new_account_dir(home: &Path, prefix: &str, credentials: &str) -> io::Result<PathBuf> {
    let path = (1..)
        .map(|n| home.join(format!("{prefix}-conta-{n}")))
        .find(|path| !path.join(credentials).exists())
        .expect("sempre há um número livre");
    fs::create_dir_all(&path)?;
    Ok(path)
}
