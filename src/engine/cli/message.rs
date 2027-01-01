//! Eventos de uma resposta do agente: o contrato entre quem fala com o agente
//! e a interface.

use crate::engine::agent::PermissionMode;

/// Modo em que o agente disse estar, já traduzido pelo adapter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReportedMode {
    Known(PermissionMode),
    /// Um modo do provedor sem equivalente no terra (ex.: `dontAsk`).
    Unknown(String),
    /// O agente não informou.
    Missing,
}

/// Quantos caracteres fazem um token, na conta aproximada do que o modelo está
/// escrevendo: o uso de verdade só vem no fim de cada chamada.
pub const CHARS_PER_TOKEN: u64 = 4;

/// Uma pergunta do agente: o texto, as opções (rótulo e descrição) e se
/// aceita várias delas.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Question {
    pub text: String,
    pub options: Vec<(String, String)>,
    pub multi: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AgentEvent {
    /// Sessão iniciada: id, modelo (ex.: `claude-opus-5-5`) e modo de
    /// permissão em que o agente está de fato.
    Init {
        session_id: String,
        model: String,
        permission_mode: ReportedMode,
    },
    /// Começou um bloco de texto da resposta.
    TextStart,
    /// Trecho de texto da resposta, chegando aos poucos.
    TextDelta(String),
    /// Bloco de texto inteiro, quando o CLI não mandou os trechos.
    Text(String),
    /// Um passo do agente sem evento próprio (pensando, nova tentativa da
    /// API, subagente...): vai para o histórico para ele nunca parecer parado.
    Step(String),
    /// Um subagente nativo (`Task`/`Agent`) começou, andou ou terminou:
    /// o `id` dele, o que faz e o status (`rodando`, `concluído`...).
    Subagent {
        id: String,
        note: String,
        status: String,
    },
    /// O agente chamou uma ferramenta (ex.: `Bash` com `ls -la`).
    ToolUse { name: String, detail: String },
    /// O agente pede permissão para usar uma ferramenta: o chat pergunta ao
    /// usuário e responde com [`Session::respond`](super::Session::respond)
    /// e o `id`.
    PermissionRequest {
        id: String,
        name: String,
        detail: String,
    },
    /// O agente faz perguntas ao usuário (`AskUserQuestion`): o chat mostra as
    /// opções e responde com [`Session::answer`](super::Session::answer) e o `id`.
    Question {
        id: String,
        questions: Vec<Question>,
    },
    /// O modo do agente bloqueou uma ferramenta sem perguntar (ex.: o
    /// classificador do modo Agente). O agente segue sem ela; se o usuário
    /// permitir, `allow` vai em
    /// [`Request::allowed_tools`](super::Request::allowed_tools) numa
    /// mensagem nova, que libera a ferramenta.
    Blocked {
        name: String,
        detail: String,
        reason: String,
        allow: String,
    },
    /// Resultado de uma ferramenta (primeira linha).
    ToolResult { is_error: bool, summary: String },
    /// Tamanho do contexto da sessão na última chamada ao modelo (entrada,
    /// cache e saída) e, quando o provedor informa, o limite do modelo.
    Context { tokens: u64, window: Option<u64> },
    /// O agente compactou a conversa: o contexto volta a ser pequeno. Com o
    /// tamanho dele depois da compactação, quando o provedor informa.
    Compacted { tokens: Option<u64> },
    /// O que este turno gastou até aqui, enquanto o provedor trabalha, com uma
    /// estimativa da chamada em andamento. O [`AgentEvent::Done`] traz o total
    /// que vale.
    Usage { tokens: u64, cache_tokens: u64 },
    /// Fim da resposta.
    Done {
        is_error: bool,
        message: Option<String>,
        tokens: u64,
        /// Os tokens de cache (criação e leitura), fora de `tokens`.
        cache_tokens: u64,
        /// Ferramentas negadas por falta de permissão.
        denied: usize,
    },
    /// O processo falhou sem chegar ao fim da resposta.
    Failed(String),
    /// A resposta acabou no limite de uso do provedor (vem depois do
    /// [`AgentEvent::Done`]): quando ele reseta, em segundos Unix, se o
    /// provedor informou.
    LimitReached { resets_at: Option<i64> },
}
