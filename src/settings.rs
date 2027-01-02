//! Configurações do terra (aba Config).
//!
//! As do agente são de cada workspace: ficam em
//! `~/.terraforme/workspace/<nome do workspace>/config.json` ([`config_file`]),
//! criado e lido ao iniciar. Um workspace novo começa com o padrão do router
//! (o provedor): o modo, o modelo, a conta e o esforço que ele usa.
//!
//! ```json
//! {
//!   "agent": {
//!     "provider": "claude",
//!     "start_mode": "accept_edits",
//!     "model": "sonnet",
//!     "account": ".claude-trabalho",
//!     "effort": "high",
//!     "interface": "terraforme",
//!     "context": { "display": "hidden", "auto_compact": false, "limit": 200000, "compact_at": 75 },
//!     "usage": { "display": "hidden", "total_display": "visible" },
//!     "teams": { "dev": { "provider": "claude", "account": ".claude-trabalho", "model": "opus", "simultaneous": 2 } },
//!     "team_chat": false,
//!     "anti_sabedoria": false
//!   }
//! }
//! ```
//!
//! As extensões ativas ([`ExtensionSettings`]) são da conta do agente, para
//! todos os workspaces, e ficam no banco (`terra.sqlite`). A antiga chave
//! `"extensions": {"enabled": [...]}` do `config.json` só é lida uma vez, para
//! levá-las ao banco.
//!
//! As do orquestrador ficam no `~/.terraforme/orchestrator.toml` (veja
//! [`crate::orchestrator::config`]); as antigas, do `config.json` global
//! ([`global_file`]), saem dele uma vez ([`take_legacy_orchestrator`]).

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde_json::{Value, json};

use crate::cli::teams;
use crate::engine::agent::{PermissionMode, adapters};

const PROVIDER: &str = "provider";

/// Modo de permissão com que o chat começa.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum StartMode {
    /// O modo padrão configurado no provedor (ex.: o `defaultMode` do Claude).
    #[default]
    Provider,
    Fixed(PermissionMode),
}

impl StartMode {
    pub const ALL: [StartMode; 6] = [
        StartMode::Provider,
        StartMode::Fixed(PermissionMode::Agente),
        StartMode::Fixed(PermissionMode::Yolo),
        StartMode::Fixed(PermissionMode::Manual),
        StartMode::Fixed(PermissionMode::AcceptEdits),
        StartMode::Fixed(PermissionMode::Plan),
    ];

    pub fn label(self) -> &'static str {
        match self {
            StartMode::Provider => "Do provedor",
            StartMode::Fixed(mode) => mode.label(),
        }
    }

    fn key(self) -> &'static str {
        match self {
            StartMode::Provider => PROVIDER,
            StartMode::Fixed(mode) => mode.key(),
        }
    }

    fn from_key(key: &str) -> Option<StartMode> {
        if key == PROVIDER {
            return Some(StartMode::Provider);
        }
        PermissionMode::from_key(key).map(StartMode::Fixed)
    }
}

/// A interface do chat e do input: a do terra ou a original do provedor
/// (ex.: o `claude` interativo), aberta com as mesmas configurações.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum Interface {
    #[default]
    Terraforme,
    Provider,
}

impl Interface {
    pub const ALL: [Interface; 2] = [Interface::Terraforme, Interface::Provider];

    pub fn label(self) -> &'static str {
        match self {
            Interface::Terraforme => "Agente Terraforme",
            Interface::Provider => "Original do provedor",
        }
    }

    fn key(self) -> &'static str {
        match self {
            Interface::Terraforme => "terraforme",
            Interface::Provider => PROVIDER,
        }
    }

    fn from_key(key: &str) -> Option<Interface> {
        Interface::ALL.into_iter().find(|i| i.key() == key)
    }
}

/// Configurações do contexto da sessão (a barra embaixo do chat).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ContextSettings {
    /// A barra de contexto aparece no chat.
    pub visible: bool,
    /// Compactar a conversa sozinho quando o contexto chega em `compact_at`.
    pub auto_compact: bool,
    /// Limite de tokens do contexto; `None` é o do modelo.
    pub limit: Option<u64>,
    /// Ponto de compactar, em % do limite: a barra fica cheia e
    /// mostra "Compacte a conversa" ao chegar nele.
    pub compact_at: u8,
}

impl ContextSettings {
    /// Pontos de compactar que a Config oferece (% do limite).
    pub const COMPACT_AT: [u8; 10] = [50, 55, 60, 65, 70, 75, 80, 85, 90, 95];

    /// Limites de tokens que a Config oferece, além do do modelo.
    pub const LIMITS: [u64; 10] = [
        50_000, 100_000, 150_000, 200_000, 250_000, 300_000, 400_000, 500_000, 750_000, 1_000_000,
    ];

    /// O limite de tokens: o escolhido ou, sem ele, o do modelo (`window`).
    pub fn limit(self, window: u64) -> u64 {
        self.limit.unwrap_or(window)
    }

    /// Tokens em que a conversa deve ser compactada, com o limite do modelo
    /// em `window`.
    pub fn compact_tokens(self, window: u64) -> u64 {
        self.limit(window) * u64::from(self.compact_at) / 100
    }

    fn load(json: &Value) -> Self {
        let default = Self::default();
        Self {
            visible: json["display"]
                .as_str()
                .map_or(default.visible, |d| d != "hidden"),
            auto_compact: json["auto_compact"]
                .as_bool()
                .unwrap_or(default.auto_compact),
            // Sem a chave, o padrão; `null` é o do modelo. Qualquer valor
            // positivo vale, mesmo fora das opções da Config.
            limit: match json.get("limit") {
                None => default.limit,
                Some(limit) => limit.as_u64().filter(|l| *l > 0),
            },
            compact_at: json["compact_at"]
                .as_u64()
                .and_then(|p| u8::try_from(p).ok())
                .filter(|p| Self::COMPACT_AT.contains(p))
                .unwrap_or(default.compact_at),
        }
    }

    fn to_json(self) -> Value {
        json!({
            "display": if self.visible { "visible" } else { "hidden" },
            "auto_compact": self.auto_compact,
            "limit": self.limit,
            "compact_at": self.compact_at,
        })
    }
}

/// Oculto, sem compactar sozinho, com o limite em 200K tokens e o ponto de
/// compactar em 75% dele.
impl Default for ContextSettings {
    fn default() -> Self {
        Self {
            visible: false,
            auto_compact: false,
            limit: Some(200_000),
            compact_at: 75,
        }
    }
}

/// Configurações do consumo (a barra do consumo da sessão de 5 horas, ao
/// lado da de contexto).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UsageSettings {
    /// A barra de consumo aparece no chat.
    pub visible: bool,
    /// O consumo geral (a soma dos chats do terra) aparece ao lado do "Sair".
    pub total_visible: bool,
}

impl UsageSettings {
    fn load(json: &Value) -> Self {
        Self {
            visible: json["display"]
                .as_str()
                .map_or(Self::default().visible, |d| d != "hidden"),
            total_visible: json["total_display"]
                .as_str()
                .map_or(Self::default().total_visible, |d| d != "hidden"),
        }
    }

    fn to_json(self) -> Value {
        let display = |visible: bool| if visible { "visible" } else { "hidden" };
        json!({ "display": display(self.visible), "total_display": display(self.total_visible) })
    }
}

/// A barra oculta e o consumo geral visível.
impl Default for UsageSettings {
    fn default() -> Self {
        Self {
            visible: false,
            total_visible: true,
        }
    }
}

/// Configurações da seção Agente. O padrão ([`Default`]) é o do router: tudo
/// fica com o provedor.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct AgentSettings {
    /// Provedor escolhido (o `id` de um adapter, ex.: `claude` ou
    /// `antigravity`); `None` é o primeiro disponível. A conta, os modelos e
    /// o esforço são ids desse provedor.
    pub provider: Option<String>,
    pub start_mode: StartMode,
    /// Modelo escolhido (um id dos modelos do provedor); `None` é o padrão.
    pub model: Option<String>,
    /// Conta escolhida (um id das contas do provedor); `None` é a Default.
    pub account: Option<String>,
    /// Esforço padrão (escolhido no `/model`); `None` é o do provedor.
    pub effort: Option<String>,
    /// Modelo dos sub agentes (escolhido no menu do `/model` da Config);
    /// `None` deixa o agente decidir.
    pub subagent_model: Option<String>,
    /// Provedor dos sub agentes (um id de adapter); `None` é o do chat.
    pub subagent_provider: Option<String>,
    pub interface: Interface,
    pub context: ContextSettings,
    pub usage: UsageSettings,
    /// O provedor e o modelo de cada bot da aba Teams (pelo id do bot); o
    /// bot sem escolha usa os do chat, ou o modelo padrão dele no Claude.
    pub teams: BTreeMap<String, TeamBot>,
    /// Em quantos minutos o Analista responde uma pergunta parada (0:
    /// desligado); `None` é o padrão ([`AgentSettings::AUTO_ANSWER_DEFAULT`]).
    pub auto_answer: Option<u8>,
    /// A mensagem do chat principal vai ao time da aba Teams, e não ao agente.
    pub team_chat: bool,
    /// "Anti sabedoria": os atalhos mostrados na interface ficam em amarelo.
    pub anti_sabedoria: bool,
}

/// O provedor, a conta e o modelo de um bot da aba Teams; `None` é o do chat
/// (no modelo, o padrão do bot, se ele tem um e o provedor é o Claude).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TeamBot {
    pub provider: Option<String>,
    /// Um id das contas do provedor; vazio é a conta Default dele, mesmo com
    /// o chat em outra. Com outro provedor, `None` também é a Default.
    pub account: Option<String>,
    pub model: Option<String>,
    /// O bot desativado não trabalha nem recebe mensagens.
    pub disabled: bool,
    /// Quantas instâncias do bot podem trabalhar ao mesmo tempo.
    pub simultaneous: u8,
}

impl Default for TeamBot {
    fn default() -> Self {
        Self {
            provider: None,
            account: None,
            model: None,
            disabled: false,
            simultaneous: 1,
        }
    }
}

impl TeamBot {
    pub const SIMULTANEOUS_MAX: u8 = 10;

    /// O de um bot sem escolha salva: desativado se o bot começa assim.
    pub fn default_for(id: &str) -> Self {
        Self {
            disabled: teams::BOTS.iter().any(|b| b.id == id && b.off),
            ..Self::default()
        }
    }
}

impl AgentSettings {
    pub const AUTO_ANSWER: [u8; 8] = [0, 1, 2, 3, 5, 10, 15, 30];
    pub const AUTO_ANSWER_DEFAULT: u8 = 5;

    /// Os minutos até o Analista responder uma pergunta parada (0: nunca).
    pub fn auto_answer_minutes(&self) -> u8 {
        self.auto_answer.unwrap_or(Self::AUTO_ANSWER_DEFAULT)
    }

    /// O bot `id` da aba Teams: o salvo ou o padrão dele.
    pub fn team_bot(&self, id: &str) -> TeamBot {
        self.teams
            .get(id)
            .cloned()
            .unwrap_or_else(|| TeamBot::default_for(id))
    }

    /// O bot `id` está desativado.
    pub fn team_bot_off(&self, id: &str) -> bool {
        self.team_bot(id).disabled
    }

    /// As configurações do bot `id` da aba Teams: as do chat com o provedor
    /// e o modelo dele. Com outro provedor, a conta e o esforço do chat não
    /// valem (são ids do provedor do chat). Sem modelo escolhido, no Claude
    /// valem o modelo e o esforço padrão do bot.
    pub fn for_team_bot(&self, id: &str) -> AgentSettings {
        let bot = self.teams.get(id).cloned().unwrap_or_default();
        let mut settings = AgentSettings {
            teams: BTreeMap::new(),
            ..self.clone()
        };
        if bot.provider.is_some() && bot.provider != self.provider {
            settings.provider = bot.provider;
            settings.account = None;
            settings.effort = None;
            settings.model = None;
            settings.subagent_model = None;
        }
        if let Some(account) = bot.account {
            settings.account = Some(account).filter(|a| !a.is_empty());
        }
        if bot.model.is_some() {
            settings.model = bot.model;
        } else if let Some(default) = teams::BOTS.iter().find(|b| b.id == id)
            && let Some(model) = default.model
            // Sem provedor salvo, vale o que o chat vai escolher.
            && match settings.provider.as_deref() {
                Some(provider) => provider == "claude",
                None => adapters::select(None).id() == "claude",
            }
        {
            settings.model = Some(model.to_string());
            settings.effort = default.effort.map(str::to_string);
        }
        settings
    }

    /// O modelo dos sub agentes do próprio provedor do chat (`chat`): vazio
    /// quando os sub agentes são de outro provedor, de que o id não vale.
    pub fn own_subagent_model(&self, chat: Option<&str>) -> Option<&str> {
        let other = self
            .subagent_provider
            .as_deref()
            .is_some_and(|p| Some(p) != chat);
        self.subagent_model.as_deref().filter(|_| !other)
    }

    /// Lê o `config.json` de um workspace. `None` quando ele não existe ou
    /// não é JSON; o que faltar (ou não for reconhecido) fica no padrão.
    pub fn load_file(path: &Path) -> Option<Self> {
        let json: Value = serde_json::from_str(&fs::read_to_string(path).ok()?).ok()?;
        let agent = &json["agent"];
        let text = |key: &str| agent[key].as_str().map(str::to_string);
        Some(Self {
            provider: text("provider"),
            start_mode: text("start_mode")
                .and_then(|key| StartMode::from_key(&key))
                .unwrap_or_default(),
            model: text("model"),
            account: text("account"),
            effort: text("effort"),
            subagent_model: text("subagent_model"),
            subagent_provider: text("subagent_provider"),
            interface: text("interface")
                .and_then(|key| Interface::from_key(&key))
                .unwrap_or_default(),
            context: ContextSettings::load(&agent["context"]),
            usage: UsageSettings::load(&agent["usage"]),
            teams: agent["teams"]
                .as_object()
                .into_iter()
                .flatten()
                .map(|(id, bot)| {
                    let text = |key: &str| bot[key].as_str().map(str::to_string);
                    let bot = TeamBot {
                        provider: text("provider"),
                        account: text("account"),
                        model: text("model"),
                        disabled: bot["disabled"].as_bool().unwrap_or(false),
                        simultaneous: bot["simultaneous"]
                            .as_u64()
                            .map_or(1, |n| n.clamp(1, TeamBot::SIMULTANEOUS_MAX.into()) as u8),
                    };
                    (id.clone(), bot)
                })
                .collect(),
            auto_answer: agent["auto_answer_minutes"]
                .as_u64()
                .and_then(|m| u8::try_from(m).ok())
                .filter(|m| Self::AUTO_ANSWER.contains(m)),
            team_chat: agent["team_chat"] == true,
            anti_sabedoria: agent["anti_sabedoria"] == true,
        })
    }

    /// Grava o `config.json` de um workspace, criando a pasta. Outras chaves
    /// do arquivo (de fora da seção do agente) são mantidas.
    pub fn save_file(&self, path: &Path) -> Result<()> {
        update_file(path, |json| {
            json["agent"] = json!({
                "provider": self.provider,
                "start_mode": self.start_mode.key(),
                "model": self.model,
                "account": self.account,
                "effort": self.effort,
                "subagent_model": self.subagent_model,
                "subagent_provider": self.subagent_provider,
                "interface": self.interface.key(),
                "auto_answer_minutes": self.auto_answer,
                "team_chat": self.team_chat,
                "anti_sabedoria": self.anti_sabedoria,
                "context": self.context.to_json(),
                "usage": self.usage.to_json(),
                "teams": self
                    .teams
                    .iter()
                    .map(|(id, bot)| {
                        let bot = json!({
                            "provider": bot.provider,
                            "account": bot.account,
                            "model": bot.model,
                            "disabled": bot.disabled,
                            "simultaneous": bot.simultaneous,
                        });
                        (id.clone(), bot)
                    })
                    .collect::<serde_json::Map<_, _>>(),
            });
        })
    }
}

/// Em quantas contas uma extensão está ativa.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExtensionMode {
    Off,
    /// Só na conta do agente.
    Account,
    /// Em todas as contas ("usar sempre"): continua ativa ao trocar de conta.
    Always,
}

/// As extensões ativas na conta do agente (seção Extensões da Config).
///
/// Ficam no banco ([`crate::db::Db::extension_settings`]), por conta e para
/// todos os workspaces; as "usar sempre", para todas as contas.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct ExtensionSettings {
    /// Ids das extensões ativas só nesta conta, na ordem em que foram
    /// escolhidas.
    pub enabled: Vec<String>,
    /// Ids das extensões ativas em todas as contas.
    pub always: Vec<String>,
}

impl ExtensionSettings {
    /// As extensões do `config.json` de um workspace, de antes de elas irem
    /// para o banco; sem o arquivo ou a chave, nenhuma.
    pub fn load_file(path: &Path) -> Vec<String> {
        read_file(path)["extensions"]["enabled"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|id| id.as_str().map(str::to_string))
            .collect()
    }

    /// Todas as ativas: as "usar sempre" e depois as da conta.
    pub fn active(&self) -> Vec<String> {
        let mut active = self.always.clone();
        active.extend(
            self.enabled
                .iter()
                .filter(|id| !self.always.contains(id))
                .cloned(),
        );
        active
    }

    pub fn mode(&self, id: &str) -> ExtensionMode {
        if self.always.iter().any(|e| e == id) {
            ExtensionMode::Always
        } else if self.enabled.iter().any(|e| e == id) {
            ExtensionMode::Account
        } else {
            ExtensionMode::Off
        }
    }

    pub fn is_enabled(&self, id: &str) -> bool {
        self.mode(id) != ExtensionMode::Off
    }

    /// Passa a extensão `id` para o próximo modo: inativa → ativa nesta
    /// conta → usar sempre → inativa. Retorna o novo modo.
    pub fn toggle(&mut self, id: &str) -> ExtensionMode {
        let mode = match self.mode(id) {
            ExtensionMode::Off => ExtensionMode::Account,
            ExtensionMode::Account => ExtensionMode::Always,
            ExtensionMode::Always => ExtensionMode::Off,
        };
        self.set(id, mode);
        mode
    }

    pub fn set(&mut self, id: &str, mode: ExtensionMode) {
        self.enabled.retain(|e| e != id);
        self.always.retain(|e| e != id);
        match mode {
            ExtensionMode::Off => {}
            ExtensionMode::Account => self.enabled.push(id.to_string()),
            ExtensionMode::Always => self.always.push(id.to_string()),
        }
    }
}

/// A migração das antigas configurações do orquestrador (as dos chats
/// delegados, que só ficavam salvas) do `config.json` global: tira as chaves
/// `orchestrator` e `mcp` do arquivo e devolve o "Ao abrir: mostrar o chat"
/// delas, a única que vai para o `orchestrator.toml`
/// (`aba_em_primeiro_plano`). `None` quando não havia nada a migrar.
pub fn take_legacy_orchestrator(path: &Path) -> Option<bool> {
    let json = read_file(path);
    let old = ["orchestrator", "mcp"]
        .into_iter()
        .find(|key| json[*key].is_object())?;
    let focus = json[old]["focus_delegated"] == true;
    update_file(path, |json| {
        if let Some(map) = json.as_object_mut() {
            map.remove("orchestrator");
            map.remove("mcp");
        }
    })
    .ok()?;
    Some(focus)
}

/// Se o terra pergunta, ao sair, se o workspace deve ser salvo. O "Não
/// (não perguntar novamente)" grava `"workspace": {"ask_to_save": false}`.
pub fn asks_to_save(path: &Path) -> bool {
    read_file(path)["workspace"]["ask_to_save"] != false
}

/// O "Não (não perguntar novamente)": não pergunta mais neste workspace.
pub fn stop_asking_to_save(path: &Path) -> Result<()> {
    update_file(path, |json| {
        if !json["workspace"].is_object() {
            json["workspace"] = json!({});
        }
        json["workspace"]["ask_to_save"] = json!(false);
    })
}

/// Cria o `config.json` vazio (o padrão do router), se ele ainda não existe.
pub fn create_file(path: &Path) -> Result<()> {
    if path.exists() {
        return Ok(());
    }
    update_file(path, |_| {})
}

/// O `config.json` como objeto (vazio quando não existe ou não é JSON).
fn read_file(path: &Path) -> Value {
    fs::read_to_string(path)
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .filter(Value::is_object)
        .unwrap_or_else(|| json!({}))
}

/// Lê o `config.json`, aplica `change` e grava, criando a pasta. As chaves
/// que `change` não mexe ficam como estavam.
fn update_file(path: &Path, change: impl FnOnce(&mut Value)) -> Result<()> {
    let mut json = read_file(path);
    change(&mut json);
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)
            .with_context(|| format!("não foi possível criar {}", dir.display()))?;
    }
    let text = serde_json::to_string_pretty(&json)? + "\n";
    fs::write(path, text).with_context(|| format!("não foi possível gravar {}", path.display()))
}

/// O `config.json` global, das configurações da máquina toda, dentro de
/// `root` (o `~/.terraforme`).
pub fn global_file(root: &Path) -> PathBuf {
    root.join("config.json")
}

/// O `config.json` do workspace `name` dentro de `root` (o
/// `~/.terraforme`). Separadores no nome viram `-`, para o arquivo ficar
/// sempre dentro de `workspace/`.
pub fn config_file(root: &Path, name: &str) -> PathBuf {
    workspace_dir(root, name).join("config.json")
}

/// O SQLite com o histórico de conversas do workspace `name` dentro de
/// `root` (o `~/.terraforme`).
pub fn history_file(root: &Path, name: &str) -> PathBuf {
    let dir = workspace_dir(root, name);
    let file = format!("{}.sql", dir.file_name().unwrap_or_default().display());
    dir.join(file)
}

fn workspace_dir(root: &Path, name: &str) -> PathBuf {
    let name: String = name
        .trim()
        .chars()
        .map(|c| if matches!(c, '/' | '\\') { '-' } else { c })
        .collect();
    let name = match name.as_str() {
        "" | "." | ".." => "root".to_string(),
        _ => name,
    };
    root.join("workspace").join(name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn workspace_file_round_trip_keeps_other_keys() {
        let dir = tempfile::tempdir().unwrap();
        let path = config_file(dir.path(), "terraforme-cli");
        assert_eq!(
            path,
            dir.path().join("workspace/terraforme-cli/config.json")
        );
        assert_eq!(
            history_file(dir.path(), "terraforme-cli"),
            dir.path()
                .join("workspace/terraforme-cli/terraforme-cli.sql")
        );
        assert_eq!(AgentSettings::load_file(&path), None, "sem arquivo");

        let settings = AgentSettings {
            provider: Some("antigravity".into()),
            start_mode: StartMode::Fixed(PermissionMode::AcceptEdits),
            model: Some("sonnet".into()),
            account: Some(".claude-trabalho".into()),
            effort: None,
            subagent_model: Some("haiku".into()),
            subagent_provider: None,
            interface: Interface::Provider,
            context: ContextSettings {
                visible: false,
                auto_compact: true,
                limit: Some(300_000),
                compact_at: 90,
            },
            usage: UsageSettings {
                visible: true,
                total_visible: false,
            },
            teams: BTreeMap::from([(
                "dev".to_string(),
                TeamBot {
                    provider: Some("claude".into()),
                    account: Some(".claude-b".into()),
                    model: Some("opus".into()),
                    disabled: true,
                    simultaneous: 3,
                },
            )]),
            auto_answer: Some(10),
            team_chat: true,
            anti_sabedoria: true,
        };
        settings.save_file(&path).unwrap();
        assert_eq!(AgentSettings::load_file(&path), Some(settings.clone()));
        let json: Value = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(json["agent"]["provider"], "antigravity");
        assert_eq!(json["agent"]["start_mode"], "accept_edits");
        assert_eq!(json["agent"]["effort"], Value::Null);
        assert_eq!(json["agent"]["subagent_model"], "haiku");
        assert_eq!(json["agent"]["interface"], "provider");
        assert_eq!(
            json["agent"]["context"],
            json!({"display": "hidden", "auto_compact": true, "limit": 300_000, "compact_at": 90})
        );
        assert_eq!(
            json["agent"]["usage"],
            json!({"display": "visible", "total_display": "hidden"})
        );

        // Chaves de fora do agente ficam no arquivo.
        fs::write(&path, r#"{"outra": 1, "agent": {"model": "opus"}}"#).unwrap();
        let old = AgentSettings::load_file(&path).unwrap();
        assert_eq!(old.model.as_deref(), Some("opus"));
        assert!(!old.anti_sabedoria, "o arquivo antigo fica no padrão");
        settings.save_file(&path).unwrap();
        let json: Value = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(json["outra"], 1);
        assert_eq!(json["agent"]["model"], "sonnet");
    }

    #[test]
    fn extensions_cycle_off_account_always() {
        let mut extensions = ExtensionSettings::default();
        assert_eq!(extensions.toggle("rtk"), ExtensionMode::Account);
        assert_eq!(extensions.toggle("ai-memory"), ExtensionMode::Account);
        assert_eq!(extensions.toggle("ai-memory"), ExtensionMode::Always);
        assert!(extensions.is_enabled("rtk"));
        assert_eq!(extensions.enabled, ["rtk"]);
        assert_eq!(extensions.always, ["ai-memory"]);
        assert_eq!(extensions.active(), ["ai-memory", "rtk"]);
        assert_eq!(extensions.toggle("ai-memory"), ExtensionMode::Off);
        assert_eq!(extensions.active(), ["rtk"]);
    }

    #[test]
    fn extensions_of_the_old_workspace_file_are_read() {
        let dir = tempfile::tempdir().unwrap();
        let path = config_file(dir.path(), "terra");
        assert!(ExtensionSettings::load_file(&path).is_empty());
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(
            &path,
            r#"{"extensions": {"enabled": ["rtk", "ai-memory"]}}"#,
        )
        .unwrap();
        assert_eq!(ExtensionSettings::load_file(&path), ["rtk", "ai-memory"]);
    }

    #[test]
    fn stop_asking_to_save_keeps_the_agent_settings() {
        let dir = tempfile::tempdir().unwrap();
        let path = config_file(dir.path(), "terra");
        assert!(asks_to_save(&path), "pergunta por padrão");
        let settings = AgentSettings {
            model: Some("opus".into()),
            ..AgentSettings::default()
        };
        settings.save_file(&path).unwrap();
        stop_asking_to_save(&path).unwrap();
        assert!(!asks_to_save(&path));
        assert_eq!(AgentSettings::load_file(&path), Some(settings.clone()));
        // Salvar o agente de novo não volta a perguntar.
        settings.save_file(&path).unwrap();
        assert!(!asks_to_save(&path));
    }

    #[test]
    fn the_old_orchestrator_settings_leave_the_global_file_once() {
        let dir = tempfile::tempdir().unwrap();
        let path = global_file(dir.path());
        assert_eq!(path, dir.path().join("config.json"));
        assert_eq!(take_legacy_orchestrator(&path), None);
        fs::write(
            &path,
            r#"{"outra": 1, "orchestrator": {"spawn_mode": "yolo", "focus_delegated": true}}"#,
        )
        .unwrap();
        assert_eq!(take_legacy_orchestrator(&path), Some(true));
        let json: Value = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(json, json!({"outra": 1}));
        // Só uma vez.
        assert_eq!(take_legacy_orchestrator(&path), None);
        // A antiga chave `mcp` também sai.
        fs::write(&path, r#"{"mcp": {"enabled": true}}"#).unwrap();
        assert_eq!(take_legacy_orchestrator(&path), Some(false));
    }

    #[test]
    fn usage_bar_defaults_to_hidden() {
        assert!(!UsageSettings::default().visible);
        assert_eq!(UsageSettings::load(&json!({})), UsageSettings::default());
        assert!(UsageSettings::load(&json!({"display": "visible"})).visible);
    }

    #[test]
    fn context_defaults_to_hidden_without_auto_compact_at_75_of_200k() {
        let context = ContextSettings::default();
        assert!(!context.visible);
        assert!(!context.auto_compact);
        assert_eq!(context.compact_at, 75);
        assert_eq!(context.limit, Some(200_000));
        // O limite padrão vale mesmo com o modelo informando outro.
        assert_eq!(context.compact_tokens(1_000_000), 150_000);
        // Um arquivo sem as chaves fica no padrão.
        assert_eq!(ContextSettings::load(&json!({})), context);
    }

    #[test]
    fn custom_limit_replaces_the_model_window() {
        let context = ContextSettings {
            limit: Some(100_000),
            ..ContextSettings::default()
        };
        assert_eq!(context.limit(1_000_000), 100_000);
        assert_eq!(context.compact_tokens(1_000_000), 75_000);
        let load = |text: &str| ContextSettings::load(&serde_json::from_str(text).unwrap());
        assert_eq!(load(r#"{"limit": 123456}"#).limit, Some(123_456));
        assert_eq!(load(r#"{"limit": 0}"#).limit, None);
        assert_eq!(load(r#"{"limit": null}"#).limit, None, "o do modelo");
    }

    #[test]
    fn new_workspace_starts_with_the_default_team() {
        let settings = AgentSettings::default();
        let off: Vec<&str> = teams::BOTS
            .iter()
            .filter(|b| settings.team_bot_off(b.id))
            .map(|b| b.id)
            .collect();
        assert_eq!(off, ["seguranca", "tester", "deployment"]);
    }

    #[test]
    fn config_file_stays_inside_workspace_folder() {
        let root = Path::new("/r");
        assert_eq!(
            config_file(root, "a/b"),
            Path::new("/r/workspace/a-b/config.json")
        );
        assert_eq!(
            config_file(root, ".."),
            Path::new("/r/workspace/root/config.json")
        );
    }

    #[test]
    fn unknown_or_missing_values_fall_back_to_the_router_default() {
        let dir = tempfile::tempdir().unwrap();
        let path = config_file(dir.path(), "terra");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(
            &path,
            r#"{"agent": {"start_mode": "???", "interface": "???", "context": {"compact_at": 42}}}"#,
        )
        .unwrap();
        assert_eq!(
            AgentSettings::load_file(&path),
            Some(AgentSettings::default())
        );
        fs::write(&path, "não é json").unwrap();
        assert_eq!(AgentSettings::load_file(&path), None);
    }

    #[test]
    fn bot_do_teams_usa_a_conta_dele_ou_a_do_chat() {
        let mut chat = AgentSettings {
            account: Some(".claude-a".into()),
            ..AgentSettings::default()
        };
        let account = |chat: &AgentSettings| chat.for_team_bot("qa").account;
        assert_eq!(account(&chat).as_deref(), Some(".claude-a"));
        for (chosen, used) in [(".claude-b", Some(".claude-b")), ("", None)] {
            let bot = TeamBot {
                account: Some(chosen.into()),
                ..TeamBot::default()
            };
            chat.teams.insert("qa".into(), bot);
            assert_eq!(account(&chat).as_deref(), used);
        }
    }

    #[test]
    fn bot_do_teams_sem_modelo_salvo_usa_o_padrao_no_claude() {
        let chat = AgentSettings {
            provider: Some("claude".into()),
            ..AgentSettings::default()
        };
        for (id, model, effort) in [
            ("diretor", Some("sonnet"), None),
            ("analista", Some("opus"), None),
            ("seguranca", Some("haiku"), None),
            ("desenvolvedor", Some("sonnet"), None),
            ("tester", Some("sonnet"), None),
            ("qa", Some("haiku"), None),
            ("deployment", None, None),
            ("versionador", Some("haiku"), None),
            ("revisor", Some("sonnet"), None),
            ("docs", Some("sonnet"), None),
        ] {
            let bot = chat.for_team_bot(id);
            assert_eq!(
                (bot.model.as_deref(), bot.effort.as_deref()),
                (model, effort),
                "{id}"
            );
        }
    }
}
