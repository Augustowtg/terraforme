//! O consumo do Antigravity (`agy`).

use std::path::Path;

use super::Loading;
use crate::engine::agent::adapters::antigravity::AntigravityAdapter;
use crate::engine::agent::{TokenReport, Usage};
use crate::engine::usage::{agy_daily, agy_usage};

/// As cotas do `/usage` (sem gastar tokens).
pub fn load_usage(account: Option<&str>) -> Option<Loading<Usage>> {
    let agy = AntigravityAdapter::detect().agy(account).ok()?;
    Some(agy_usage::load(agy))
}

/// Do registro que o terra grava dos chats com o `agy`.
pub fn load_daily(
    account: Option<&str>,
    days: usize,
    workspace: &Path,
) -> Option<Loading<TokenReport>> {
    Some(agy_daily::load(
        agy_daily::default_file()?,
        days,
        workspace.to_path_buf(),
        account.map(str::to_string),
    ))
}
