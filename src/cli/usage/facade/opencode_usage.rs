//! O consumo do OpenCode, que só informa os tokens por dia.

use std::path::Path;

use super::Loading;
use crate::engine::agent::TokenReport;
use crate::engine::usage::opencode_daily;

/// Do banco do OpenCode.
pub fn load_daily(days: usize, workspace: &Path) -> Option<Loading<TokenReport>> {
    Some(opencode_daily::load(
        opencode_daily::default_file()?,
        days,
        workspace.to_path_buf(),
    ))
}
