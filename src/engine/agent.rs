//! O agente por trás do chat.
//!
//! O chat conversa com qualquer provedor (route) pelo [`ChatAdapter`]: cada
//! provedor é um adapter em [`adapters`] (hoje, o Claude CLI). A interface só
//! conhece o contrato daqui: [`ChatAdapter`], [`Session`], [`Request`],
//! [`AgentEvent`] e [`PermissionMode`].

mod adapter;
pub mod adapters;
mod follow;
pub mod guard;
pub mod limit;
mod mode;

pub use crate::engine::auth::login::{
    AccountState, AccountStatus, LoginCommand, LoginFlow, LoginStrategy,
};
pub use crate::engine::cli::message::{AgentEvent, CHARS_PER_TOKEN, Question, ReportedMode};
pub use adapter::{
    AccountOption, Catalog, ChatAdapter, CommandInfo, CommandRoute, DailyTokens, Interactive,
    ModelInfo, ModelOption, ModelTokens, ProviderSkill, Request, Session, TokenReport, Usage,
    UsageWindow, explain_failure, kill_tree, launch, own_group,
};
pub use follow::follow;
pub use mode::PermissionMode;
