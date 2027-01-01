//! O que busca e guarda dados por trás da interface, sem desenhar nada.

/// O consumo de cada provedor: os limites da conta (`*_usage`) e os tokens
/// por dia (`*_daily`).
pub mod usage {
    pub mod agy_daily;
    pub mod agy_usage;
    pub mod claude_daily;
    pub mod claude_usage;
    pub mod opencode_daily;
}
