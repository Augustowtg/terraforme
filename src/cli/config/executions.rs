//! A seção Execuções da página do Agente: o `[global]` do
//! `~/.terraforme/orchestrator.toml`, que vale para os agentes despachados
//! (pausar, o modo, o tempo limite e os limites).
//!
//! `←`/`→` mudam o valor e o `Enter` edita o número (ou passa para a próxima
//! escolha). Toda mudança passa pelo [`Editor`]: ela mantém os comentários do
//! arquivo e só é gravada se ele continuar válido; senão, o erro aparece na
//! seção e nada muda. O hub relê o arquivo a cada segundo.

use std::path::PathBuf;

use crossterm::event::{KeyCode, KeyEvent};
use toml_edit::Value;

use crate::orchestrator::config::{Config, INFINITE, RunMode};
use crate::orchestrator::edit::{self, Editor};

/// Uma chave do `[global]`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    Paused,
    RunMode,
    Timeout,
    FocusRuns,
    Concurrency,
    MaxHops,
    Words,
}

impl Key {
    pub const ALL: [Key; 7] = [
        Key::Paused,
        Key::RunMode,
        Key::Timeout,
        Key::FocusRuns,
        Key::Concurrency,
        Key::MaxHops,
        Key::Words,
    ];

    fn name(self) -> &'static str {
        match self {
            Key::Paused => "pausado",
            Key::RunMode => "modo_execucao",
            Key::Timeout => "tempo_limite_min",
            Key::FocusRuns => "aba_em_primeiro_plano",
            Key::Concurrency => "max_execucoes_simultaneas",
            Key::MaxHops => "max_hops",
            Key::Words => "limite_palavras_mensagem",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Key::Paused => "Despachos",
            Key::RunMode => "Modo de execução",
            Key::Timeout => "Tempo limite",
            Key::FocusRuns => "Aba da execução",
            Key::Concurrency => "Simultâneas",
            Key::MaxHops => "Máximo de saltos",
            Key::Words => "Máx. de palavras",
        }
    }

    /// O texto que o `Enter` edita; `None` nas escolhas, que ele só troca.
    fn text(self, config: &Config) -> Option<String> {
        let global = &config.global;
        let number = match self {
            Key::Timeout => {
                return Some(
                    global
                        .timeout_min
                        .map_or(INFINITE.to_string(), |n| n.to_string()),
                );
            }
            Key::Concurrency => global.max_concurrent,
            Key::MaxHops => global.max_hops,
            Key::Words => global.word_limit,
            Key::Paused | Key::RunMode | Key::FocusRuns => return None,
        };
        Some(number.to_string())
    }

    fn value(self, config: &Config) -> String {
        let global = &config.global;
        match self {
            Key::Paused if global.paused => "Pausados: nenhuma execução começa".into(),
            Key::Paused => "Ativos".into(),
            Key::RunMode if global.run_mode == RunMode::Tab => {
                "Demonstrativo (visível nas abas)".into()
            }
            Key::RunMode => "Segundo plano (não aparece nas abas)".into(),
            Key::Timeout => global
                .timeout_min
                .map_or(format!("{INFINITE} (Enter: minutos ou {INFINITE})"), |n| {
                    format!("{n} min")
                }),
            Key::FocusRuns if global.focus_runs => "Abre em primeiro plano".into(),
            Key::FocusRuns => "Abre em segundo plano".into(),
            key => key.text(config).unwrap_or_default(),
        }
    }

    /// O valor ao lado do atual (`step` é -1 ou 1).
    fn next(self, config: &Config, step: i64) -> Value {
        let global = &config.global;
        let number = |n: u32| {
            let next = (i64::from(n) + step).clamp(1, i64::from(u32::MAX));
            edit::number(next as u32)
        };
        match self {
            Key::Paused => (!global.paused).into(),
            Key::FocusRuns => (!global.focus_runs).into(),
            Key::RunMode => match global.run_mode {
                RunMode::Tab => "segundo_plano".into(),
                RunMode::Background => "aba".into(),
            },
            // Abaixo de 1 minuto, infinito; do infinito, 1 minuto.
            Key::Timeout => match global.timeout_min {
                None if step > 0 => edit::number(1),
                None => INFINITE.into(),
                Some(1) if step < 0 => INFINITE.into(),
                Some(n) => number(n),
            },
            Key::Concurrency => number(global.max_concurrent),
            Key::MaxHops => number(global.max_hops),
            Key::Words => number(global.word_limit),
        }
    }

    /// O valor escrito pelo usuário.
    fn parse(self, text: &str) -> Result<Value, String> {
        let text = text.trim();
        if self == Key::Timeout && (text.is_empty() || text.eq_ignore_ascii_case(INFINITE)) {
            return Ok(INFINITE.into());
        }
        text.parse::<u32>()
            .ok()
            .filter(|n| *n > 0)
            .map(edit::number)
            .ok_or_else(|| format!("\"{text}\" não é um número maior que zero."))
    }
}

pub struct Executions {
    /// O `orchestrator.toml` (`None` sem a pasta do terra, como nos testes).
    path: Option<PathBuf>,
    config: Result<Config, String>,
    /// O número sendo editado e o texto dele.
    prompt: Option<(Key, String)>,
    /// Por que a última mudança não foi salva.
    error: Option<String>,
}

impl Default for Executions {
    fn default() -> Self {
        Self::new(None)
    }
}

impl Executions {
    pub fn new(path: Option<PathBuf>) -> Self {
        let mut executions = Self {
            path,
            config: Ok(Config::default()),
            prompt: None,
            error: None,
        };
        executions.reload();
        executions
    }

    /// Relê o arquivo, que também pode ser editado à mão.
    fn reload(&mut self) {
        if let Some(path) = &self.path {
            self.config = Config::load(path);
        }
    }

    pub fn editing(&self) -> bool {
        self.prompt.is_some()
    }

    /// Desiste da edição em andamento; `false` se não havia uma.
    pub fn cancel(&mut self) -> bool {
        self.prompt.take().is_some()
    }

    /// Uma tecla na edição do número.
    pub fn edit_key(&mut self, key: KeyEvent) {
        let Some((_, text)) = &mut self.prompt else {
            return;
        };
        match key.code {
            KeyCode::Backspace => {
                text.pop();
            }
            KeyCode::Char(c) => text.push(c),
            KeyCode::Enter => {
                if let Some((key, text)) = self.prompt.take() {
                    match key.parse(&text) {
                        Ok(value) => self.save(key, value),
                        Err(err) => self.error = Some(err),
                    }
                }
            }
            _ => {}
        }
    }

    /// `←`/`→`: o valor ao lado.
    pub fn change(&mut self, key: Key, step: i64) {
        self.error = None;
        self.reload();
        if let Ok(config) = &self.config {
            let value = key.next(config, step);
            self.save(key, value);
        }
    }

    /// `Enter` (ou um clique): edita o número ou passa para a próxima
    /// escolha.
    pub fn activate(&mut self, key: Key) {
        self.error = None;
        self.reload();
        let Ok(config) = &self.config else {
            return;
        };
        match key.text(config) {
            Some(text) => self.prompt = Some((key, text)),
            None => self.change(key, 1),
        }
    }

    /// Grava a chave, se o arquivo continuar válido.
    fn save(&mut self, key: Key, value: Value) {
        let Some(path) = &self.path else {
            self.error = Some("Não salvo: sem a pasta do terra.".into());
            return;
        };
        let saved = Editor::open(path).and_then(|mut editor| {
            editor.set_global(key.name(), value);
            editor.save()
        });
        self.error = saved.err().map(|err| format!("Não salvo: {err}"));
        self.reload();
    }

    /// O valor na tela, ou o texto sendo editado.
    pub fn value(&self, key: Key) -> String {
        match (&self.prompt, &self.config) {
            (Some((editing, text)), _) if *editing == key => format!("{text}▏"),
            (_, Ok(config)) => key.value(config),
            (_, Err(_)) => "—".into(),
        }
    }

    /// O erro a mostrar, numa linha: o do arquivo inválido ou o da última
    /// mudança.
    pub fn error(&self) -> Option<String> {
        let error = match &self.config {
            Err(err) => format!("orchestrator.toml inválido: {err}"),
            Ok(_) => self.error.clone()?,
        };
        error.lines().next().map(str::to_string)
    }
}
