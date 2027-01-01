//! [RTK](https://github.com/rtk-ai/rtk) (Rust Token Killer): filtra e
//! comprime a saída dos comandos antes de ela chegar ao agente.
//!
//! No agente, ela é o hook `PreToolUse` das chamadas ao Bash
//! (`rtk hook claude`), que troca o comando pelo equivalente do RTK (ex.:
//! `git status` → `rtk git status`).

use std::path::PathBuf;

use super::{find_program, version};
use crate::extension::{Contribution, Extension, Hook, Launcher, Status};

/// Quantos dias o gráfico mostra.

pub struct Rtk {
    /// Executável; `None` quando não está instalado.
    bin: Option<PathBuf>,
    version: Option<String>,
}

impl Rtk {
    /// Procura o `rtk` no `PATH`.
    pub fn detect() -> Self {
        let bin = find_program("rtk");
        let version = bin.as_deref().and_then(version);
        Self { bin, version }
    }
}

impl Extension for Rtk {
    fn id(&self) -> &'static str {
        "rtk"
    }

    fn name(&self) -> &'static str {
        "RTK"
    }

    fn description(&self) -> &'static str {
        "Enxuga a saída dos comandos do agente (60-90% menos tokens)"
    }

    fn homepage(&self) -> &'static str {
        "https://github.com/rtk-ai/rtk"
    }

    fn status(&self) -> Status {
        match self.bin {
            Some(_) => Status::Installed {
                version: self.version.clone(),
            },
            None => Status::Missing,
        }
    }

    /// O hook roda pelo `PATH` do agente, que é o do terra. O agente também
    /// inicia pelo `rtk` (`rtk claude`), que repassa o comando.
    fn contribution(&self) -> Result<Contribution, String> {
        Ok(Contribution {
            hooks: vec![Hook {
                event: "PreToolUse".to_string(),
                matcher: "Bash".to_string(),
                command: "rtk hook claude".to_string(),
            }],
            mcp_servers: Vec::new(),
            env: Vec::new(),
            launchers: vec![Launcher {
                program: "rtk".to_string(),
                args: Vec::new(),
                fresh: Vec::new(),
                create: Vec::new(),
            }],
            scope: None,
            isolated: false,
            tools: None,
            disallowed: Vec::new(),
        })
    }

    /// O instalador oficial, que baixa o binário da release; no Windows, que
    /// ele não cobre, compila com o cargo.
    fn setup(&self) -> Option<String> {
        let script = if cfg!(windows) {
            "cargo install --locked --git https://github.com/rtk-ai/rtk rtk"
        } else {
            r#"curl -fsSL https://raw.githubusercontent.com/rtk-ai/rtk/refs/heads/master/install.sh | RTK_INSTALL_DIR="$HOME/.local/bin" sh"#
        };
        Some(script.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contribution_is_the_bash_pre_tool_use_hook() {
        let rtk = Rtk {
            bin: Some(PathBuf::from("rtk")),
            version: Some("0.45.0".into()),
        };
        assert_eq!(
            rtk.status(),
            Status::Installed {
                version: Some("0.45.0".into())
            }
        );
        let contribution = rtk.contribution().unwrap();
        assert_eq!(
            contribution.hooks,
            [Hook {
                event: "PreToolUse".into(),
                matcher: "Bash".into(),
                command: "rtk hook claude".into(),
            }]
        );
        assert!(contribution.mcp_servers.is_empty());

        let missing = Rtk {
            bin: None,
            version: None,
        };
        assert_eq!(missing.status(), Status::Missing);
    }
}
