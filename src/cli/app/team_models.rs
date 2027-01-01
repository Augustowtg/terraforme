//! Os modelos que os bots da seção Teams e os sub agentes podem usar, quando o
//! provedor deles não é o do chat: o catálogo de cada provedor, lido em segundo plano com a
//! aba Config aberta.

use std::sync::mpsc::{Receiver, TryRecvError};

use crate::engine::agent::{Catalog, ChatAdapter, ModelOption, adapters};

/// O catálogo de um provedor.
struct Source {
    /// O id pedido (o `adapter` é outro quando o id não existe mais).
    provider: String,
    adapter: Box<dyn ChatAdapter>,
    loading: Option<Receiver<Result<Catalog, String>>>,
    catalog: Option<Catalog>,
    /// Por que a última leitura não trouxe modelos.
    error: Option<String>,
}

impl Source {
    fn new(provider: &str) -> Self {
        let adapter = adapters::select(Some(provider));
        let loading = adapter.load_catalog(None);
        Self {
            provider: provider.to_string(),
            adapter,
            loading,
            catalog: None,
            error: None,
        }
    }

    fn poll(&mut self) {
        let Some(loading) = &self.loading else {
            return;
        };
        let result = match loading.try_recv() {
            Err(TryRecvError::Empty) => return,
            Ok(result) => result,
            Err(TryRecvError::Disconnected) => Err("o provedor não respondeu".to_string()),
        };
        self.loading = None;
        match result {
            Ok(catalog) => {
                self.catalog = Some(catalog);
                self.error = None;
            }
            // A releitura que falha deixa a lista que já estava.
            Err(err) => self.error = Some(err),
        }
    }
}

/// Os modelos de um provedor para a Config.
#[derive(Default)]
pub(super) struct Models {
    pub options: Vec<ModelOption>,
    /// A primeira leitura ainda não terminou.
    pub loading: bool,
    /// A leitura falhou e não há lista para mostrar.
    pub failed: bool,
}

#[derive(Default)]
pub(super) struct TeamModels(Vec<Source>);

impl TeamModels {
    /// Recebe os catálogos que chegaram e começa a ler o de `provider`, na
    /// primeira vez que ele aparece.
    pub fn tick(&mut self, provider: Option<&str>) {
        if let Some(id) = provider
            && self.source(id).is_none()
        {
            self.0.push(Source::new(id));
        }
        self.0.iter_mut().for_each(Source::poll);
    }

    /// Relê os catálogos já lidos (a aba Config abriu): pode haver modelos
    /// novos, ou o usuário entrou na conta.
    pub fn refresh(&mut self) {
        for source in &mut self.0 {
            if source.loading.is_none() {
                source.loading = source.adapter.load_catalog(None);
            }
        }
    }

    pub fn models(&self, provider: &str) -> Models {
        let Some(source) = self.source(provider) else {
            return Models {
                loading: true,
                ..Models::default()
            };
        };
        let options = options(source.adapter.as_ref(), source.catalog.as_ref());
        Models {
            loading: options.is_empty() && source.loading.is_some(),
            failed: options.is_empty() && source.error.is_some(),
            options,
        }
    }

    fn source(&self, id: &str) -> Option<&Source> {
        self.0.iter().find(|s| s.provider == id)
    }
}

/// Os modelos do catálogo, ou os fixos do provedor sem ele. Um bot (ou sub
/// agente) não tem esforço próprio: onde o nível faz parte do id do modelo (o `agy`), cada
/// nível é uma opção.
pub(super) fn options(adapter: &dyn ChatAdapter, catalog: Option<&Catalog>) -> Vec<ModelOption> {
    let Some(catalog) = catalog.filter(|c| !c.models.is_empty()) else {
        return adapter.models();
    };
    let mut options = Vec::new();
    for model in &catalog.models {
        let levels: Vec<String> = model
            .efforts
            .iter()
            .filter_map(|effort| adapter.model_with_effort(&model.id, effort))
            .collect();
        if levels.is_empty() {
            options.push(ModelOption {
                id: model.id.clone(),
                label: model
                    .resolved
                    .as_deref()
                    .map_or_else(|| model.label.clone(), |r| adapter.model_label(r)),
            });
        }
        options.extend(levels.into_iter().map(|id| ModelOption {
            label: adapter.model_label(&id),
            id,
        }));
    }
    options
}

#[cfg(test)]
mod tests {
    use super::super::App;
    use super::*;
    use crate::engine::agent::ModelInfo;
    use crate::engine::agent::adapters::antigravity::AntigravityAdapter;
    use std::sync::mpsc;

    #[test]
    fn bot_com_o_agy_escolhe_entre_os_modelos_do_catalogo() {
        let (tx, rx) = mpsc::channel();
        let mut models = TeamModels(vec![Source {
            provider: "antigravity".into(),
            adapter: Box::new(AntigravityAdapter::detect()),
            loading: Some(rx),
            catalog: None,
            error: None,
        }]);
        models.tick(Some("antigravity"));
        assert!(models.models("antigravity").loading);

        let model = |id: &str, efforts: &[&str]| ModelInfo {
            id: id.into(),
            label: id.into(),
            description: String::new(),
            resolved: None,
            efforts: efforts.iter().map(|e| e.to_string()).collect(),
        };
        tx.send(Ok(Catalog {
            models: vec![
                model("gemini-3.8-flash", &["low", "high"]),
                model("claude-sonnet-4-6", &[]),
            ],
            ..Catalog::default()
        }))
        .unwrap();
        models.tick(Some("antigravity"));
        let models = models.models("antigravity");
        let ids: Vec<&str> = models.options.iter().map(|m| m.id.as_str()).collect();
        assert_eq!(
            ids,
            [
                "gemini-3.8-flash-low",
                "gemini-3.8-flash-high",
                "claude-sonnet-4-6"
            ]
        );
        assert!(!models.loading && !models.failed);
    }

    #[test]
    fn sub_agentes_com_o_agy_escolhem_entre_os_modelos_do_catalogo() {
        let mut app = App {
            team_models: TeamModels(vec![Source {
                provider: "antigravity".into(),
                adapter: Box::new(AntigravityAdapter::detect()),
                loading: None,
                catalog: Some(Catalog {
                    models: vec![ModelInfo {
                        id: "gemini-3.8-flash".into(),
                        label: "Gemini 3.8 Flash".into(),
                        description: String::new(),
                        resolved: None,
                        efforts: vec!["low".into(), "high".into()],
                    }],
                    ..Catalog::default()
                }),
                error: None,
            }]),
            ..App::default()
        };
        app.settings.subagent_provider = Some("antigravity".into());
        let choices = app.choices();
        let ids: Vec<&str> = choices
            .subagent_models
            .iter()
            .map(|m| m.id.as_str())
            .collect();
        assert_eq!(ids, ["gemini-3.8-flash-low", "gemini-3.8-flash-high"]);
    }
}
