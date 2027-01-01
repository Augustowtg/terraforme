//! Uma fachada por provedor: acha a conta escolhida e pede os dados dela ao
//! [`engine`](crate::engine::usage). O comando e a aba Consumo só usam as
//! funções daqui.
//!
//! Para um provedor novo: crie o `<provedor>_usage.rs` e inclua-o nos
//! `match` pelo `id` do adapter.

mod agy_usage;
mod claude_usage;
mod opencode_usage;

use std::path::Path;
use std::sync::mpsc::Receiver;

use crate::engine::agent::guard::catch;
use crate::engine::agent::{ChatAdapter, TokenReport, Usage};

/// O que chega quando o carregamento, em segundo plano, termina.
type Loading<T> = Receiver<Result<T, String>>;

/// Começa a carregar os limites da conta `account`. `None` quando o
/// provedor não informa consumo.
pub fn load_usage(adapter: &dyn ChatAdapter, account: Option<&str>) -> Option<Loading<Usage>> {
    catch(|| match adapter.id() {
        "claude" => claude_usage::load_usage(account),
        "antigravity" => agy_usage::load_usage(account),
        _ => None,
    })
    .ok()
    .flatten()
}

/// Começa a somar os tokens da conta `account` nos últimos `days` dias (até
/// hoje): por dia, por modelo e por modelo na pasta `workspace`. `None`
/// quando o provedor não informa.
pub fn load_daily(
    adapter: &dyn ChatAdapter,
    account: Option<&str>,
    days: usize,
    workspace: &Path,
) -> Option<Loading<TokenReport>> {
    catch(|| match adapter.id() {
        "claude" => claude_usage::load_daily(account, days, workspace),
        "antigravity" => agy_usage::load_daily(account, days, workspace),
        "opencode" => opencode_usage::load_daily(days, workspace),
        _ => None,
    })
    .ok()
    .flatten()
}
