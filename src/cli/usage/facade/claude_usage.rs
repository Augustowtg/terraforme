//! O consumo do Claude.

use std::path::Path;

use super::Loading;
use crate::engine::agent::adapters::claude::ClaudeAdapter;
use crate::engine::agent::{TokenReport, Usage};
use crate::engine::usage::{claude_daily, claude_usage};

/// Do endpoint de uso do Claude (sem gastar tokens).
pub fn load_usage(account: Option<&str>) -> Option<Loading<Usage>> {
    let adapter = ClaudeAdapter::detect();
    let refresh = adapter.refresh_command(account)?;
    Some(claude_usage::load(adapter.data_dir(account)?, refresh))
}

/// Dos transcripts do Claude Code na pasta da conta.
pub fn load_daily(
    account: Option<&str>,
    days: usize,
    workspace: &Path,
) -> Option<Loading<TokenReport>> {
    let dir = ClaudeAdapter::detect().data_dir(account)?;
    Some(claude_daily::load(dir, days, workspace.to_path_buf()))
}
