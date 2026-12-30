//! Integração com o sistema operacional: área de transferência, estado do
//! teclado (o terminal não informa nenhum dos dois) e o ambiente em que o
//! terra foi aberto.

pub mod clipboard;
pub mod host;
pub mod interrupt;
pub mod keyboard;
pub mod opener;
