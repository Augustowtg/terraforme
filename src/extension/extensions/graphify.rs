//! [Graphify](https://github.com/Graphify-Labs/graphify): transforma o projeto
//! num grafo de conhecimento que o agente consulta em vez de reler os arquivos.
//!
//! No agente, ela é o par de hooks `PreToolUse` que o `graphify claude install`
//! grava: antes de uma busca ou de uma leitura, o `graphify hook-guard` lembra
//! o agente de consultar o grafo, se o projeto tiver um.

use std::path::PathBuf;

use super::{find_program, python_tool, version};
use crate::extension::{Contribution, Extension, Hook, Status};

pub struct Graphify {
    /// Executável; `None` quando não está instalado.
    bin: Option<PathBuf>,
    version: Option<String>,
}

impl Graphify {
    /// Procura o `graphify` no `PATH`.
    pub fn detect() -> Self {
        let bin = find_program("graphify");
        let version = bin.as_deref().and_then(version);
        Self { bin, version }
    }
}

impl Extension for Graphify {
    fn id(&self) -> &'static str {
        "graphify"
    }

    fn name(&self) -> &'static str {
        "Graphify"
    }

    fn description(&self) -> &'static str {
        "Grafo de conhecimento do projeto, que o agente consulta antes de ler os arquivos"
    }

    fn homepage(&self) -> &'static str {
        "https://github.com/Graphify-Labs/graphify"
    }

    fn status(&self) -> Status {
        match self.bin {
            Some(_) => Status::Installed {
                version: self.version.clone(),
            },
            None => Status::Missing,
        }
    }

    /// Os hooks rodam pelo `PATH` do agente, que é o do terra. Sem um grafo no
    /// projeto, eles não dizem nada.
    fn contribution(&self) -> Result<Contribution, String> {
        let hook = |matcher: &str, kind: &str| Hook {
            event: "PreToolUse".to_string(),
            matcher: matcher.to_string(),
            command: format!("graphify hook-guard {kind}"),
        };
        Ok(Contribution {
            hooks: vec![hook("Bash|Grep", "search"), hook("Read|Glob", "read")],
            ..Contribution::default()
        })
    }

    /// O pacote `graphifyy` e o `graphify install`, que põe a skill
    /// `/graphify` nos agentes.
    fn setup(&self) -> Option<String> {
        Some(format!("{}\ngraphify install", python_tool("graphifyy")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contribution_is_the_search_and_read_hooks() {
        let graphify = Graphify {
            bin: Some(PathBuf::from("graphify")),
            version: Some("0.9.94".into()),
        };
        assert_eq!(
            graphify.status(),
            Status::Installed {
                version: Some("0.9.94".into())
            }
        );
        let contribution = graphify.contribution().unwrap();
        let hook = |matcher: &str, command: &str| Hook {
            event: "PreToolUse".into(),
            matcher: matcher.into(),
            command: command.into(),
        };
        assert_eq!(
            contribution.hooks,
            [
                hook("Bash|Grep", "graphify hook-guard search"),
                hook("Read|Glob", "graphify hook-guard read"),
            ]
        );
        assert!(contribution.mcp_servers.is_empty());
        assert!(contribution.launchers.is_empty());

        let missing = Graphify {
            bin: None,
            version: None,
        };
        assert_eq!(missing.status(), Status::Missing);
    }
}
