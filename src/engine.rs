//! O que busca e guarda dados por trás da interface, sem desenhar nada.

/// O agente por trás do chat: o contrato com os provedores e o adapter de
/// cada um.
pub mod agent;

/// As contas e o login: o contrato ([`auth::login`]) e, por provedor, o login
/// (`*_login`), as contas e o token dele.
pub mod auth {
    pub mod agy_login;
    pub mod claude_accounts;
    pub mod claude_login;
    pub mod claude_token;
    pub mod login;
}

/// As mensagens dos CLIs dos provedores: o evento comum a todos
/// ([`cli::message`]) e, por provedor, a leitura do que o CLI dele escreve
/// (`*_message`).
pub mod cli {
    pub mod agy_message;
    pub mod claude_message;
    pub mod message;
    pub mod opencode_message;
}

/// O consumo de cada provedor: os limites da conta (`*_usage`) e os tokens
/// por dia (`*_daily`).
pub mod usage {
    pub mod agy_daily;
    pub mod agy_usage;
    pub mod claude_daily;
    pub mod claude_usage;
    pub mod opencode_daily;
}
