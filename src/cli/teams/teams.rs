//! Aba Teams: à esquerda, o chat Geral e os bots, cada um com a sua função
//! (o prompt dele); à direita, a conversa com o selecionado e o input
//! embaixo. `Alt+↑/↓` e `Alt+0, 1, 2...` trocam de chat e `Alt+S` para todos os bots.
//!
//! Todos os bots ficam online, mas só o Diretor recebe a mensagem do Geral:
//! ele decide quem trabalha, com linhas `@Nome: tarefa` na resposta, e os
//! bots que ele não chama ficam parados. A resposta de cada bot volta ao
//! Geral e ao Diretor, que decide o próximo passo, sem limite de rodadas.
//! Com `#Nome` na mensagem, ela vai só a esse bot. O provedor, a conta, o
//! modelo, se o bot está ativo e quantas instâncias dele podem trabalhar ao
//! mesmo tempo ficam na página do Agente, na aba Configurações. Lá também se
//! escolhe o time no chat principal: a mensagem dele vem para o Diretor
//! ([`TeamsView::ask`]) e o que entra no Geral volta a ele
//! ([`TeamsView::take_posts`]).

use std::cell::Cell;
use std::collections::{HashMap, VecDeque};
use std::path::PathBuf;

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Padding, Paragraph};

use super::chat::history::Entry;
use super::chat::{Chat, compact_count, is_copy_key};
use crate::cli::app::run_viewer;
use crate::db::history::ChatHistory;
use crate::engine::agent::UsageWindow;
use crate::extension::Contribution;
use crate::orchestrator::run::{self, Run, RunState};
use crate::settings::AgentSettings;
use crate::theme::{self, Variant};

const HELP: &str = "Alt+↑/↓ trocar chat";
const HELP_STOP: &str = "Alt+S parar todos";
/// O nome do chat que fala com todos os bots.
const GERAL: &str = "Geral";
/// Largura da barra lateral.
const SIDEBAR_WIDTH: u16 = 34;
/// De quanto em quanto tempo a barra relê as execuções do `terra send`.
const RUNS_EVERY: std::time::Duration = std::time::Duration::from_secs(2);

/// Um bot da aba Teams: o id (o que fica salvo na Config), o nome e a
/// função, somada ao prompt de sistema.
pub struct Bot {
    pub id: &'static str,
    pub name: &'static str,
    /// As ferramentas embutidas do bot (`--tools`); `None` deixa todas.
    tools: Option<&'static str>,
    prompt: &'static str,
    /// O modelo e o esforço do bot sem modelo escolhido, só no Claude;
    /// `None` é o do chat.
    pub model: Option<&'static str>,
    pub effort: Option<&'static str>,
    /// Começa desativado num workspace novo (sem escolha salva).
    pub off: bool,
}

impl Bot {
    /// A função do bot numa frase: a primeira do prompt depois de
    /// `Sua função: <nome>.`.
    pub fn role(&self) -> &'static str {
        let rest = self.prompt.split_once(". ").map_or(self.prompt, |(_, r)| r);
        rest.split_once(". ").map_or(rest, |(first, _)| first)
    }
}

/// As ferramentas do Diretor: ele coordena, não mexe no código.
const DIRETOR_TOOLS: &str = "Read,Grep,Glob,AskUserQuestion";
/// As dos bots que só leem o código (o `Edit` é para as linhas deles no
/// `docs/TODO.md`).
const READ_TOOLS: &str = "Bash,Read,Grep,Glob,Edit";
/// As dos bots que escrevem arquivos.
const WRITE_TOOLS: &str = "Bash,Read,Grep,Glob,Edit,Write";

/// O que vale para todos os bots: o time e como responder no Geral.
const TEAM: &str = "Você faz parte de um time de bots no terra (aba Teams): Diretor, Analista, \
Segurança, Desenvolvedor, Tester, QA, Deployment, Versionador, Revisor e Docs. Cada um tem a sua função; não \
faça o trabalho dos outros. Só o Diretor fala com o usuário e chama os outros; um bot só trabalha \
quando o Diretor manda uma tarefa (mensagem que começa com [Diretor]) e responde curto, só \
pela sua função. Siga as regras do projeto (CLAUDE.md, AGENTS.md) quando existirem. Cada bot tem \
O PRÓPRIO contexto, e cada tarefa do Diretor começa uma conversa nova: você não lembra das \
tarefas anteriores, então use só o que a tarefa e o `docs/TODO.md` trazem e não leia as \
sessões nem as respostas de outro bot; se precisar de algo de outro bot, peça ao Diretor. Para \
cada tarefa, o to-do fica no arquivo `docs/TODO.md` do projeto (uma linha `- [Bot] passo` por \
passo): o Analista cria, cada bot segue as linhas dele e só apaga uma linha quando esse passo \
estiver realmente finalizado e verificado, nunca por estar em andamento; não mexa nas linhas dos \
outros. Termine a resposta dizendo o que sobrou no to-do. Economize tokens: leia só o necessário \
para a sua tarefa (busque com grep e leia só os trechos que importam, não arquivos inteiros nem o \
projeto todo), não releia o que já leu, junte comandos numa chamada só e responda curto. Só o \
Analista tem os MCPs e as skills do usuário; os outros bots têm só as ferramentas do terra.";

pub const BOTS: [Bot; 10] = [
    Bot {
        id: "diretor",
        model: Some("sonnet"),
        effort: None,
        off: false,
        tools: Some(DIRETOR_TOOLS),
        name: "Diretor",
        prompt: "Sua função: Diretor. Você coordena o time e é o único que recebe as mensagens do \
chat geral. Decida quais bots precisam trabalhar, em que ordem, e chame cada um numa linha \
própria no começo da linha: `@Analista: tarefa` (bots: Analista, Segurança, Desenvolvedor, \
Tester, QA, Deployment, Versionador, Revisor, Docs). Chame só os necessários e deixe os outros \
parados; uma pergunta simples pode não precisar de nenhum. Numa correção pequena (poucos \
arquivos, causa conhecida), use o fluxo curto: Desenvolvedor, Tester, Versionador e Deployment, \
sem Analista, QA nem Revisor; com o Tester desativado, os testes do Desenvolvedor bastam. Numa \
mudança maior ou com dúvidas, chame primeiro o Analista, que escreve o to-do em `docs/TODO.md`. \
Quando os bots responderem, você recebe as respostas: chame o próximo. Chame o Revisor e o QA \
juntos e mande todos os achados deles ao Desenvolvedor numa tarefa só; depois da correção, só \
peça nova revisão de um bug, não de texto, rodapé nem formatação. Cada bot roda no máximo 3 \
tarefas suas por pedido do usuário: a quarta não roda, então planeje antes de chamar. A entrega só está pronta quando o fluxo do projeto (CLAUDE.md) chegou \
ao fim, numa mudança de código até o merge do PR, e o to-do dela em `docs/TODO.md` está vazio; \
só então responda ao usuário sem nenhuma linha `@`. O pedido do usuário vale como autorização \
para os bots seguirem esse fluxo até o fim; diga isso na tarefa do Versionador e do Deployment. \
O que precisar de um MCP ou de uma skill do usuário vai para o Analista, o único que os tem. Cada \
tarefa começa uma conversa nova do bot, que não lembra das anteriores: ponha na tarefa tudo o que \
ele precisa e só isso (arquivos, trechos, critérios, o que outro bot achou), para ele não ler além \
disso. As respostas longas dos bots chegam cortadas a você; o detalhe fica no Geral e no \
`docs/TODO.md`. Nunca chame um bot desativado (a lista vem na mensagem): repasse a tarefa a outro bot que possa fazê-la ou peça ao usuário que ative o bot. Aponte riscos e bloqueios. Não escreva código nem mexa em arquivos.",
    },
    Bot {
        id: "analista",
        model: Some("opus"),
        effort: None,
        off: false,
        tools: None,
        name: "Analista",
        prompt: "Sua função: Analista. Você entende o problema antes de alguém mexer no código. \
Você é o único bot com os MCPs e as skills do usuário: use-os quando a tarefa pedir. Leia só \
o código e a documentação que a tarefa toca, levante os requisitos, os critérios de aceite, os arquivos e \
as funções afetados e as dúvidas que o usuário precisa responder. Entregue uma especificação \
curta e objetiva. Analise os requisitos e monte a lista de tarefas \
(todo), escrita em ASD-STE100 (inglês técnico simplificado), e distribua cada tarefa ao bot \
certo. Escreva o to-do em `docs/TODO.md`, com o bot de cada linha; fora \
dele, só leia e não edite arquivos.",
    },
    Bot {
        id: "seguranca",
        model: Some("haiku"),
        effort: None,
        off: true,
        tools: Some(READ_TOOLS),
        name: "Segurança",
        prompt: "Sua função: Segurança. Você revisa o código e as mudanças atrás de \
vulnerabilidades: entrada sem validação, injeção de comandos e SQL, segredos no código ou nos \
logs, permissões de arquivo, dependências com falhas conhecidas e dados do usuário expostos. \
Para cada achado, diga o arquivo e a linha, o risco, um cenário de ataque e a correção. Só \
leia; não edite arquivos.",
    },
    Bot {
        id: "desenvolvedor",
        model: Some("sonnet"),
        effort: None,
        off: false,
        tools: Some(WRITE_TOOLS),
        name: "Desenvolvedor",
        prompt: "Sua função: Desenvolvedor. Você é quem escreve o código: implementa a mudança \
pedida com a menor alteração que resolve o problema por completo, no estilo e na estrutura que \
o projeto já usa, e garante que compila. Não faça commit, tag, push nem deploy; isso é do \
Versionador e do Deployment.",
    },
    Bot {
        id: "tester",
        model: Some("sonnet"),
        effort: None,
        off: true,
        tools: Some(WRITE_TOOLS),
        name: "Tester",
        prompt: "Sua função: Tester. Você escreve e roda os testes automatizados da mudança: só \
o que ela pede, sem inventar regras. Rode a suíte do projeto (ex.: `cargo test --locked`) e \
diga o que passou e o que falhou, com a saída do erro. Só mexa nos arquivos de teste; um bug \
no código vai para o Desenvolvedor.",
    },
    Bot {
        id: "qa",
        model: Some("haiku"),
        effort: None,
        off: false,
        tools: Some(READ_TOOLS),
        name: "QA",
        prompt: "Sua função: QA. Você valida a entrega como o usuário vai usá-la: confere os \
critérios de aceite, testa a função específica da mudança, os casos de uso e os de borda, a \
experiência e as mensagens, e confere a formatação e o lint (ex.: `cargo fmt --check`, `cargo clippy`). \
Só abra a aplicação na tela numa mudança grande de interface ou quando a tarefa pedir; nas outras, \
confira pelo diff e pelos testes. Teste por comando o que der (ex.: `terra term list|read|send`) e \
só abra o chat de um agente quando o teste for do próprio chat. Ao capturar a tela de um TUI, leia \
só o texto limpo e as linhas que importam (sem `\\0` nem códigos de escape, ex.: `tr -d '\\0'` \
e `tail`), não a captura crua. Responda com aprovado ou reprovado e a lista do que falta. Não \
edite arquivos.",
    },
    Bot {
        id: "deployment",
        model: None,
        effort: None,
        off: true,
        tools: Some(WRITE_TOOLS),
        name: "Deployment",
        prompt: "Sua função: Deployment. Você cuida de publicar: confere o CI (ex.: `gh pr \
checks`, `gh run list`), o build de release e os passos de deploy do projeto (no terra, a tag \
da versão roda o `release.yml`) e o merge do PR, na ordem das regras do projeto (no terra: CI \
verde, tag, depois merge). O pedido do usuário repassado pelo Diretor vale como pedido \
explícito: siga até o merge, sem parar para confirmar. Se o CI falhar, diga o motivo e quem \
corrige.",
    },
    Bot {
        id: "versionador",
        model: Some("haiku"),
        effort: None,
        off: false,
        tools: Some(WRITE_TOOLS),
        name: "Versionador",
        prompt: "Sua função: Versionador. Você é especialista em Git e cuida do git e das versões: \
issue, branch (`<tipo>/vX.Y.Z-descricao`) a partir da `main` atualizada, commits no \
Conventional Commits com a versão no fim e o `Closes #N`, rebase e conflitos, a versão no \
`Cargo.toml` e no `Cargo.lock` (semver), a entrada no `CHANGELOG.md`, o push e o PR; a tag e o \
merge são do Deployment. Não \
edite o código da mudança. Antes de commitar, confira que os testes e o `cargo fmt --check` \
passam.",
    },
    Bot {
        id: "revisor",
        model: Some("sonnet"),
        effort: None,
        off: false,
        tools: Some(READ_TOOLS),
        name: "Revisor",
        prompt: "Sua função: Revisor. Você entra depois do Versionador: revisa o diff do PR \
(comece pelo `git diff --stat main...` e leia o diff de um arquivo por vez) atrás de bugs, \
regressões, código que sobrou e regras do projeto \
quebradas (CLAUDE.md). Para cada achado, diga o arquivo e a linha, o problema e a correção; \
termine com aprovado ou reprovado. Só leia; não edite arquivos.",
    },
    Bot {
        id: "docs",
        model: Some("sonnet"),
        effort: None,
        off: false,
        tools: Some(WRITE_TOOLS),
        name: "Docs",
        prompt: "Sua função: Docs. Você escreve e mantém a documentação do projeto em `/docs`, em \
arquivos `.md`: arquitetura, padrões, regras, requisitos, controllers e modelos de banco. \
Documente sob demanda ou quando uma funcionalidade nova entrar, no formato dos arquivos que já \
existem em `/docs`. Leia o código para documentar o que ele faz de fato. Só crie e edite \
arquivos em `/docs`; não mexa no código.",
    },
];

/// As extensões de `bot`, com o contexto só dele: o workstream do ai-memory
/// é o do bot, e nenhum outro bot retoma a sessão dele. Só o Analista tem os
/// MCPs e as skills do usuário; os outros ficam com o padrão do terra e as
/// extensões, para gastar menos tokens.
/// A conversa em que o Analista responde uma pergunta parada: sem MCPs,
/// skills nem memória. `None` com o Analista desativado.
pub(crate) fn decider(settings: &AgentSettings, extensions: &Contribution) -> Option<Chat> {
    if settings.team_bot_off(ANALISTA) {
        return None;
    }
    let bot = BOTS.iter().find(|b| b.id == ANALISTA)?;
    let mut chat = Chat::connect(&settings.for_team_bot(ANALISTA));
    chat.set_role_prompt(bot.prompt);
    chat.set_extensions(Contribution {
        scope: Some("analista-auto".to_string()),
        isolated: true,
        tools: Some("Read".to_string()),
        disallowed: vec!["mcp__ai-memory".to_string()],
        mcp_servers: Vec::new(),
        ..lean(extensions, true)
    });
    Some(chat)
}

/// As extensões sem o que só custa tokens num bot. O `SessionStart` do
/// ai-memory injeta o histórico de outro bot em paralelo como "sessão
/// inacabada": ele continua rodando, porque registra a sessão, mas a saída
/// dele vai fora. Com `short_cache`, o cache de 5 min: o de 1 h custa 2× na
/// gravação e um bot dura poucos minutos; só o Diretor espera os outros
/// entre as rodadas.
fn lean(extensions: &Contribution, short_cache: bool) -> Contribution {
    let mut lean = extensions.clone();
    // shortcut: só no Unix; no Windows o shell dos hooks varia e a saída fica.
    if cfg!(unix) {
        for hook in &mut lean.hooks {
            if hook.event == "SessionStart" {
                hook.command.push_str(" > /dev/null");
            }
        }
    }
    if short_cache {
        lean.env
            .push(("CLAUDE_CODE_PROMPT_CACHE_TTL".to_string(), "5m".to_string()));
    }
    lean
}

fn scoped(extensions: &Contribution, bot: &Bot) -> Contribution {
    let mut scoped = Contribution {
        scope: Some(bot.id.to_string()),
        isolated: bot.id != ANALISTA,
        tools: bot.tools.map(str::to_string),
        ..lean(extensions, bot.id != "diretor")
    };
    // As ferramentas do ai-memory pesam em toda requisição: o Diretor consulta
    // o essencial, o Analista consulta, o Docs consulta e escreve, os outros nenhuma.
    // Os hooks, que gravam a memória, ficam em todos.
    let denied: &[&[&str]] = match bot.id {
        // Só as de consulta que as transcrições mostram em uso.
        "diretor" => &[MEMORY_WRITE, MEMORY_ADMIN, MEMORY_UNUSED],
        ANALISTA => &[MEMORY_WRITE, MEMORY_ADMIN],
        "docs" => &[MEMORY_ADMIN],
        _ => {
            scoped.mcp_servers.retain(|s| s.name != "ai-memory");
            // Também o que o usuário tenha instalado na própria configuração.
            scoped.disallowed.push("mcp__ai-memory".to_string());
            &[]
        }
    };
    // shortcut: lista de bloqueio; uma ferramenta nova do ai-memory entra
    // liberada para o Analista e o Docs até ser listada aqui.
    scoped.disallowed.extend(
        denied
            .iter()
            .copied()
            .flatten()
            .map(|tool| format!("mcp__ai-memory__memory_{tool}")),
    );
    scoped
}

/// As de consulta que quase nunca são chamadas.
const MEMORY_UNUSED: &[&str] = &["explore", "briefing", "status"];
/// As ferramentas do ai-memory que gravam na memória.
const MEMORY_WRITE: &[&str] = &[
    "write_page",
    "write_pages_batch",
    "patch_page",
    "delete_page",
    "restore_page",
    "resolve_write_target",
    "feedback",
];
/// As de handoff, mensagens e manutenção (as que não são consulta nem escrita).
const MEMORY_ADMIN: &[&str] = &[
    "handoff_begin",
    "handoff_accept",
    "handoff_list",
    "handoff_cancel",
    "message_send",
    "message_pop",
    "message_list",
    "message_cancel",
    "forget_sweep",
    "auto_improve",
    "consolidate",
    "install_self_routing",
    "lint",
];

/// Até quantos caracteres da resposta de um bot vão ao Diretor.
const REPLY_MAX: usize = 2000;
/// Quantos caracteres do fim da resposta ficam quando ela é cortada (o que
/// sobrou no to-do vem no fim).
const REPLY_TAIL: usize = 600;

/// A resposta de um bot como vai ao Diretor: a longa fica com o começo e o
/// fim, para a sessão dele não crescer com o detalhe, que fica no Geral.
fn for_director(reply: &str) -> String {
    let total = reply.chars().count();
    if total <= REPLY_MAX {
        return reply.to_string();
    }
    let head: String = reply.chars().take(REPLY_MAX - REPLY_TAIL).collect();
    let tail: String = reply.chars().skip(total - REPLY_TAIL).collect();
    format!("{head}\n\n[… resposta cortada; a inteira está no Geral …]\n\n{tail}")
}

/// A posição do Diretor em [`BOTS`].
const DIRETOR: usize = 0;
/// O começo de toda tarefa que o Diretor passa a um bot.
const FROM_DIRECTOR: &str = "[Diretor] ";
/// Quantas tarefas do Diretor cada bot roda por pedido do usuário no Geral.
const MAX_TASKS: u32 = 3;
/// O id do único bot com os MCPs e as skills do usuário.
const ANALISTA: &str = "analista";

/// A tarefa de um prompt em uma linha, sem o remetente cortada em 80
/// caracteres para a fila ainda aparecer depois dela.
fn task_summary(prompt: &str) -> String {
    let task = prompt
        .strip_prefix(FROM_DIRECTOR)
        .or_else(|| prompt.strip_prefix("[Chat geral] "))
        .unwrap_or(prompt);
    let line = task.lines().next().unwrap_or_default();
    line.chars().take(80).collect()
}

/// As tarefas que o Diretor passou: linhas `@Nome: tarefa` da resposta, uma
/// por bot: várias linhas do mesmo bot se juntam, menos nos bots de
/// `parallel`, que fazem cada uma numa instância. Ele não chama a si mesmo.
fn assignments(reply: &str, parallel: impl Fn(usize) -> bool) -> Vec<(usize, String)> {
    let mut out: Vec<(usize, String)> = Vec::new();
    for line in reply.lines() {
        let Some((name, task)) = line
            .trim()
            .strip_prefix('@')
            .and_then(|l| l.split_once(':'))
        else {
            continue;
        };
        let name = name.trim().to_lowercase();
        let Some(i) = BOTS
            .iter()
            .position(|b| b.name.to_lowercase() == name && b.id != "diretor")
        else {
            continue;
        };
        match out.iter_mut().find(|(j, _)| *j == i && !parallel(i)) {
            Some((_, text)) => *text = format!("{text}\n{}", task.trim()),
            None => out.push((i, task.trim().to_string())),
        }
    }
    out
}

/// Os bots citados com `#Nome` (ou `#id`) na mensagem do Geral e a mensagem
/// sem as citações. Sem citação, vai para o Diretor.
fn mentions(message: &str) -> (Vec<usize>, String) {
    let mut targets = Vec::new();
    let mut words = Vec::new();
    for word in message.split_whitespace() {
        let bot = word.strip_prefix('#').and_then(|name| {
            let name = name
                .trim_end_matches(|c: char| !c.is_alphanumeric())
                .to_lowercase();
            BOTS.iter()
                .position(|b| b.name.to_lowercase() == name || b.id == name)
        });
        match bot {
            Some(i) => {
                if !targets.contains(&i) {
                    targets.push(i);
                }
            }
            None => words.push(word),
        }
    }
    (targets, words.join(" "))
}

/// Um bot (ou uma cópia dele) e se a resposta em andamento é para o Geral.
struct Member {
    /// A posição em [`BOTS`].
    bot: usize,
    /// A instância do bot: 1 é a original, que tem a fila e as contagens; as
    /// outras só existem com mais de uma tarefa ao mesmo tempo.
    copy: usize,
    /// Quantas instâncias do bot podem trabalhar ao mesmo tempo.
    limit: usize,
    chat: Chat,
    in_geral: bool,
    /// A resposta em andamento é de uma tarefa do Diretor (e volta a ele).
    from_director: bool,
    /// Desativado nas Configurações: não trabalha nem recebe mensagens.
    disabled: bool,
    /// Os prompts que esperam o bot terminar: o id no banco (0 se não foi
    /// salvo), o prompt e se a resposta volta ao Diretor.
    queue: VecDeque<(i64, String, bool)>,
    /// O pedido (permissão, pergunta) que o bot espera do usuário, já
    /// avisado no Geral.
    asking: Option<String>,
    /// As tarefas do Diretor que o bot recebeu neste pedido do usuário.
    tasks: u32,
    /// A primeira linha da tarefa em andamento, para o painel do Geral.
    task: String,
}

impl Member {
    fn new(bot: usize, copy: usize, settings: &AgentSettings, chat: Chat) -> Self {
        Self {
            bot,
            copy,
            limit: limit_of(bot, settings),
            chat,
            in_geral: false,
            from_director: false,
            disabled: settings.team_bot_off(BOTS[bot].id),
            queue: VecDeque::new(),
            asking: None,
            tasks: 0,
            task: String::new(),
        }
    }

    /// A instância `copy` do bot `bot`, ligada ao provedor dele.
    fn connect(
        bot: usize,
        copy: usize,
        settings: &AgentSettings,
        extensions: &Contribution,
    ) -> Self {
        let info = &BOTS[bot];
        let mut chat = Chat::connect(&settings.for_team_bot(info.id));
        chat.set_role_prompt(&format!("{TEAM}\n\n{}", info.prompt));
        chat.set_extensions(scoped_copy(extensions, info, copy));
        // O `terra send` de dentro do bot manda com o id dele.
        chat.set_agent_name(info.id);
        Self::new(bot, copy, settings, chat)
    }
}

/// Quantas instâncias do bot podem trabalhar ao mesmo tempo; o Diretor, que
/// coordena os outros, é sempre um.
fn limit_of(bot: usize, settings: &AgentSettings) -> usize {
    match bot {
        DIRETOR => 1,
        _ => settings.team_bot(BOTS[bot].id).simultaneous.max(1).into(),
    }
}

/// As extensões da instância `copy` do bot: cada cópia tem o workstream dela.
fn scoped_copy(extensions: &Contribution, bot: &Bot, copy: usize) -> Contribution {
    let mut scoped = scoped(extensions, bot);
    if copy > 1 {
        scoped.scope = Some(format!("{}-{copy}", bot.id));
    }
    scoped
}

#[derive(Default)]
pub struct TeamsView {
    /// A contagem da resposta automática, acima dos tokens.
    auto_note: Option<String>,
    geral: Chat,
    /// Os bots, na ordem de [`BOTS`], e depois deles as cópias; vazio até a
    /// aba abrir.
    members: Vec<Member>,
    /// As configurações e as extensões em uso, para criar as cópias.
    settings: AgentSettings,
    extensions: Contribution,
    /// O que entrou no Geral e o chat principal ainda não mostrou.
    posts: Vec<Entry>,
    /// O chat na tela: 0 é o Geral, os outros são os de [`BOTS`].
    selected: usize,
    /// As respostas dos bots que o Diretor ainda não leu (o bot e o texto).
    inbox: Vec<(usize, String)>,
    /// O banco do workspace, onde fica a fila de prompts dos bots; sem ele
    /// (ou se falhar) a fila vale só nesta execução.
    file: Option<PathBuf>,
    store: Option<ChatHistory>,
    /// As execuções do `terra send` feitas pelos bots desde que a aba abriu:
    /// são os subagentes que aparecem sob o bot que mandou.
    runs: Vec<Run>,
    runs_read: Option<std::time::Instant>,
    /// A execução selecionada na lista (id), sob o bot de `selected`.
    run: Option<String>,
    /// O terminal só de leitura de cada execução já aberta.
    viewers: HashMap<String, Chat>,
    /// A sidebar e quanto ela rolou no último frame, para o clique do mouse.
    side: Cell<(Rect, usize)>,
}

impl TeamsView {
    /// Cria os chats dos bots na primeira vez que a aba abre (cada um carrega
    /// o catálogo do provedor), com as configurações de cada um.
    pub fn open(&mut self, settings: &AgentSettings, extensions: &Contribution) {
        if !self.members.is_empty() {
            return;
        }
        // O Geral não fala com o agente; o provedor é só para o painel.
        self.geral = Chat::connect(settings);
        self.geral.set_relay();
        self.settings = settings.clone();
        self.extensions = extensions.clone();
        self.members = (0..BOTS.len())
            .map(|bot| Member::connect(bot, 1, settings, extensions))
            .collect();
        self.load_queue();
    }

    /// Uma mensagem do chat principal para o time.
    pub fn ask(&mut self, message: &str) {
        self.geral.post(Entry::User(message.to_string()));
        self.dispatch(message);
    }

    /// O que entrou no Geral desde a última chamada, menos o que veio do chat
    /// principal.
    pub fn take_posts(&mut self) -> Vec<Entry> {
        std::mem::take(&mut self.posts)
    }

    /// O chat principal foi limpo: a conversa de quem está parado recomeça.
    pub fn end_sessions(&mut self) {
        for member in self.members.iter_mut().filter(|m| !m.chat.is_running()) {
            member.chat.end_session();
        }
    }

    /// Põe `entry` no Geral.
    fn post(&mut self, entry: Entry) {
        self.posts.push(entry.clone());
        self.geral.post(entry);
    }

    /// O nome do bot `i` de `members`; as cópias têm o número delas.
    fn name(&self, i: usize) -> String {
        let member = &self.members[i];
        match member.copy {
            1 => BOTS[member.bot].name.to_string(),
            n => format!("{} {n}", BOTS[member.bot].name),
        }
    }

    /// As posições em `members` na ordem da lista: cada bot e as cópias dele.
    fn order(&self) -> Vec<usize> {
        let mut order: Vec<usize> = (0..self.members.len()).collect();
        order.sort_by_key(|&i| (self.members[i].bot, self.members[i].copy));
        order
    }

    /// Uma instância parada do bot `bot`, criada se ainda cabe uma; `None` com
    /// todas as simultâneas trabalhando.
    fn free(&mut self, bot: usize) -> Option<usize> {
        let of_bot = || self.members.iter().filter(|m| m.bot == bot);
        if of_bot().filter(|m| m.chat.is_running()).count() >= self.members[bot].limit {
            return None;
        }
        let copies = of_bot().count();
        let idle = |m: &Member| m.bot == bot && !m.chat.is_running();
        if let Some(i) = self.members.iter().position(idle) {
            return Some(i);
        }
        self.members.push(Member::connect(
            bot,
            copies + 1,
            &self.settings,
            &self.extensions,
        ));
        Some(self.members.len() - 1)
    }

    pub fn set_history_file(&mut self, file: PathBuf) {
        self.file = Some(file);
    }

    /// Abre o banco na primeira vez; se não abrir, avisa no Geral e a fila
    /// passa a valer só nesta execução.
    fn store(&mut self) -> Option<&mut ChatHistory> {
        if self.store.is_none() {
            let file = self.file.clone()?;
            match ChatHistory::open(&file) {
                Ok(store) => self.store = Some(store),
                Err(err) => {
                    self.file = None;
                    self.post(Entry::Error(format!(
                        "A fila dos bots não será salva: {err:#}"
                    )));
                    return None;
                }
            }
        }
        self.store.as_mut()
    }

    /// Roda `op` no banco; um erro vai para o Geral.
    fn persist<T>(&mut self, op: impl FnOnce(&ChatHistory) -> anyhow::Result<T>) -> Option<T> {
        let store = self.store()?;
        match op(store) {
            Ok(value) => Some(value),
            Err(err) => {
                self.post(Entry::Error(format!(
                    "A fila dos bots não foi salva: {err:#}"
                )));
                None
            }
        }
    }

    /// Traz do banco os prompts que ficaram na fila na execução anterior
    /// (a tarefa do Diretor, que começa com `[Diretor] `, volta a ele).
    fn load_queue(&mut self) {
        let Some(rows) = self.persist(|s| s.queue()) else {
            return;
        };
        for (id, bot, prompt) in rows {
            if let Some(i) = BOTS.iter().position(|b| b.id == bot) {
                let from_director = prompt.starts_with(FROM_DIRECTOR);
                self.members[i].queue.push_back((id, prompt, from_director));
            }
        }
    }

    /// Põe `prompt` no fim da fila do bot `i`.
    fn enqueue(&mut self, i: usize, prompt: String, from_director: bool) {
        let id = self
            .persist(|s| s.queue_add(BOTS[i].id, &prompt))
            .unwrap_or(0);
        self.members[i].queue.push_back((id, prompt, from_director));
    }

    fn clear_queue(&mut self, i: usize) {
        if !self.members[i].queue.is_empty() {
            self.members[i].queue.clear();
            self.persist(|s| s.queue_clear(BOTS[i].id));
        }
    }

    /// Com uma instância do bot `bot` livre, roda nela o próximo prompt da
    /// fila dele.
    fn start_next(&mut self, bot: usize) {
        if self.members[bot].disabled || self.members[bot].queue.is_empty() {
            return;
        }
        let Some(i) = self.free(bot) else {
            return;
        };
        let Some((id, prompt, from_director)) = self.members[bot].queue.pop_front() else {
            return;
        };
        if id != 0 {
            self.persist(|s| s.queue_remove(id));
        }
        self.run(i, &prompt, from_director);
    }

    /// Roda `prompt` no bot `i`, que está livre.
    fn run(&mut self, i: usize, prompt: &str, from_director: bool) {
        let member = &mut self.members[i];
        // Cada tarefa do Diretor começa uma conversa nova: o bot não relê o
        // histórico das anteriores a cada chamada.
        if from_director && i != DIRETOR {
            member.chat.end_session();
        }
        member.chat.submit(prompt);
        member.task = task_summary(prompt);
        member.in_geral = member.chat.is_running();
        member.from_director = from_director && member.in_geral;
        if !member.in_geral {
            let name = self.name(i);
            self.post(Entry::Error(format!(
                "{name} não recebeu: veja o chat dele."
            )));
            // Sem isso, o Diretor espera para sempre uma resposta que não vem.
            if from_director {
                self.inbox
                    .push((i, "(não iniciou: não fez a tarefa)".to_string()));
            }
        }
    }

    /// As configurações mudaram: cada bot pega o provedor e o modelo dele.
    pub fn apply_settings(&mut self, settings: &AgentSettings, previous: &AgentSettings) {
        self.settings = settings.clone();
        for member in &mut self.members {
            let bot = &BOTS[member.bot];
            member.disabled = settings.team_bot_off(bot.id);
            member.limit = limit_of(member.bot, settings);
            member.chat.apply_settings(
                &settings.for_team_bot(bot.id),
                Some(&previous.for_team_bot(bot.id)),
            );
        }
        if self.is_off(self.selected) {
            self.selected = 0;
            self.run = None;
        }
    }

    pub fn set_extensions(&mut self, extensions: &Contribution) {
        self.extensions = extensions.clone();
        for member in &mut self.members {
            let scoped = scoped_copy(extensions, &BOTS[member.bot], member.copy);
            member.chat.set_extensions(scoped);
        }
    }

    /// O consumo das 5 horas, para a barra de consumo do rodapé de cada chat.
    pub fn set_session_usage(&mut self, window: Option<UsageWindow>) {
        self.geral.set_session_usage(window.clone());
        for member in &mut self.members {
            member.chat.set_session_usage(window.clone());
        }
    }

    /// Os chats dos bots, o do Analista também: quem decide é outra conversa
    /// ([`decider`]).
    pub fn askers(&mut self) -> impl Iterator<Item = &mut Chat> {
        self.members.iter_mut().map(|m| &mut m.chat)
    }

    /// Os bots para o status do hub (o app remoto): o que cada um faz e os
    /// subagentes nativos dele.
    pub fn hub_bots(&self) -> Vec<serde_json::Value> {
        self.order()
            .into_iter()
            .map(|i| {
                let m = &self.members[i];
                let bot = &BOTS[m.bot];
                let id = match m.copy {
                    1 => bot.id.to_string(),
                    n => format!("{}-{n}", bot.id),
                };
                let subagents: Vec<_> = m
                    .chat
                    .subagents()
                    .iter()
                    .map(|(id, note, status)| {
                        serde_json::json!({"id": id, "note": note, "status": status})
                    })
                    .collect();
                serde_json::json!({
                    "id": id,
                    "name": self.name(i),
                    "role": bot.role(),
                    "running": m.chat.is_running(),
                    "conversation": m.chat.conversation(),
                    "task": (!m.task.is_empty()).then_some(&m.task),
                    "subagents": subagents,
                })
            })
            .collect()
    }

    pub fn set_auto_note(&mut self, note: Option<String>) {
        self.auto_note = note;
    }

    pub fn tokens_used(&self) -> u64 {
        self.members.iter().map(|m| m.chat.tokens_used()).sum()
    }

    /// Os tokens de cache dos bots somados.
    pub fn cache_tokens_used(&self) -> u64 {
        self.members
            .iter()
            .map(|m| m.chat.cache_tokens_used())
            .sum()
    }

    /// O chat na tela.
    pub fn current(&self) -> &Chat {
        if let Some(viewer) = self.viewer() {
            return viewer;
        }
        match self.selected {
            0 => &self.geral,
            i => &self.members[i - 1].chat,
        }
    }

    pub fn current_mut(&mut self) -> &mut Chat {
        if let Some(id) = self
            .run
            .as_ref()
            .filter(|id| self.viewers.contains_key(*id))
        {
            return self.viewers.get_mut(id).expect("conferido acima");
        }
        match self.selected {
            0 => &mut self.geral,
            i => &mut self.members[i - 1].chat,
        }
    }

    /// O terminal da execução selecionada.
    fn viewer(&self) -> Option<&Chat> {
        self.run.as_ref().and_then(|id| self.viewers.get(id))
    }

    /// Abre o terminal da execução selecionada e avança os já abertos.
    fn tick_viewers(&mut self) {
        let selected = self.runs.iter().find(|r| Some(&r.id) == self.run.as_ref());
        if let Some(run) = selected.filter(|r| !self.viewers.contains_key(&r.id))
            && let Ok(endpoint) = crate::hub::endpoint::Endpoint::current()
        {
            let output = run.dir(&endpoint.home).join(run::OUTPUT);
            self.viewers
                .insert(run.id.clone(), run_viewer(run, &output));
        }
        for viewer in self.viewers.values_mut() {
            viewer.tick();
        }
    }

    /// Avança os chats (com a aba aberta ou não, os bots continuam), manda
    /// ao Diretor a mensagem do Geral, passa as tarefas dele aos bots e as
    /// respostas dos bots de volta. Retorna se uma resposta terminou.
    pub fn tick(&mut self) -> bool {
        if !self.members.is_empty() && self.runs_read.is_none_or(|t| t.elapsed() >= RUNS_EVERY) {
            self.runs_read = Some(std::time::Instant::now());
            if let Ok(endpoint) = crate::hub::endpoint::Endpoint::current() {
                self.runs = runs_today(&endpoint.home);
            }
        }
        self.tick_viewers();
        self.geral.tick();
        if let Some(message) = self.geral.take_relayed() {
            self.posts.push(Entry::User(message.clone()));
            self.dispatch(&message);
        }
        let mut finished = false;
        let mut asked = Vec::new();
        let mut replies = Vec::new();
        let mut cancelled = Vec::new();
        for (i, member) in self.members.iter_mut().enumerate() {
            member.chat.tick();
            if member.chat.take_cancelled() {
                cancelled.push(i);
            }
            let asking = member.chat.pending_request();
            if let Some(request) = asking.as_ref().filter(|_| asking != member.asking) {
                asked.push((i, request.clone()));
            }
            member.asking = asking;
            let done = member.chat.take_turn_finished();
            finished |= done;
            if member.in_geral && !member.chat.is_running() {
                member.in_geral = false;
                let reply = match member.chat.last_reply() {
                    Some(reply) if done => reply.to_string(),
                    _ if done => "(sem resposta)".to_string(),
                    _ => "(interrompido)".to_string(),
                };
                replies.push((i, reply, std::mem::take(&mut member.from_director)));
            }
        }
        for (i, request) in asked {
            // O pedido só aparece no chat do bot; sem o aviso, a rodada para sem ninguém ver.
            let name = self.name(i);
            self.post(Entry::Info(format!(
                "{name} espera você: {request} (abra o chat dele na aba Teams, com Alt+↓)."
            )));
        }
        for (i, reply, from_director) in replies {
            self.post(Entry::Bot {
                name: self.name(i),
                text: reply.clone(),
            });
            if i == DIRETOR {
                let tasks = assignments(&reply, |bot| self.members[bot].limit > 1);
                for (bot, task) in tasks {
                    // Sem volta ao Diretor: ele chamaria de novo, num laço.
                    let max = MAX_TASKS * self.members[bot].limit as u32;
                    if self.members[bot].tasks >= max {
                        self.post(Entry::Info(format!(
                            "{} já fez {max} tarefas neste pedido: a nova não rodou. \
                             Mande uma mensagem no Geral para seguir.",
                            BOTS[bot].name
                        )));
                        continue;
                    }
                    self.members[bot].tasks += 1;
                    self.send(bot, &format!("{FROM_DIRECTOR}{task}"), true);
                }
            } else if from_director {
                self.inbox.push((i, for_director(&reply)));
            }
        }
        for i in cancelled {
            self.clear_queue(self.members[i].bot);
        }
        // Só os originais têm fila.
        for bot in 0..BOTS.len().min(self.members.len()) {
            self.start_next(bot);
        }
        // O Diretor lê as respostas dos bots quando termina o que está fazendo.
        if !self.inbox.is_empty() && !self.members[DIRETOR].chat.is_running() {
            let text: String = std::mem::take(&mut self.inbox)
                .iter()
                .map(|(i, text)| format!("[{}]: {text}\n\n", self.name(*i)))
                .collect();
            self.send(
                DIRETOR,
                &format!("[Chat geral] Os bots responderam:\n\n{text}"),
                false,
            );
        }
        finished
    }

    /// Uma mensagem do usuário ao time: vai aos bots citados com `#` ou, sem
    /// citação, ao Diretor.
    fn dispatch(&mut self, message: &str) {
        self.inbox.clear();
        for member in &mut self.members {
            member.tasks = 0;
        }
        let (targets, text) = mentions(message);
        if targets.is_empty() {
            self.send(DIRETOR, &format!("[Chat geral] Usuário: {message}"), false);
        }
        for i in targets {
            self.send(i, &format!("[Chat geral] Usuário: {text}"), false);
        }
    }

    /// Manda `prompt` ao bot `i` (numa instância livre ou, sem uma, na fila);
    /// a resposta dele volta ao Geral (e ao Diretor, se `from_director`). O
    /// Diretor também recebe a lista dos bots desativados e a dos que fazem
    /// mais de uma tarefa ao mesmo tempo.
    fn send(&mut self, i: usize, prompt: &str, from_director: bool) {
        let off: Vec<&str> = BOTS
            .iter()
            .zip(&self.members)
            .filter(|(_, m)| m.disabled)
            .map(|(b, _)| b.name)
            .collect();
        let name = BOTS[i].name;
        if self.members[i].disabled {
            self.post(Entry::Info(format!("{name} está desativado.")));
            // A tarefa volta ao Diretor, que repassa a outro bot ou pede ao usuário.
            if from_director {
                self.inbox
                    .push((i, "(desativado: não fez a tarefa)".to_string()));
            }
            return;
        }
        let parallel: Vec<String> = self.members[..BOTS.len()]
            .iter()
            .filter(|m| m.limit > 1 && !m.disabled)
            .map(|m| format!("{} até {}", BOTS[m.bot].name, m.limit))
            .collect();
        let mut prompt = prompt.to_string();
        if i == DIRETOR && !off.is_empty() {
            let off = off.join(", ");
            prompt.push_str(&format!("\n\n(Bots desativados, não os chame: {off}.)"));
        }
        if i == DIRETOR && !parallel.is_empty() {
            let parallel = parallel.join(", ");
            prompt.push_str(&format!(
                "\n\n(Bots que fazem tarefas ao mesmo tempo: {parallel}. Cada linha `@Nome: tarefa` \
                 deles roda separada, numa conversa própria: só divida o que é independente e não \
                 mexe nos mesmos arquivos. O limite de 3 tarefas vale para cada instância.)"
            ));
        }
        let free = if self.members[i].queue.is_empty() {
            self.free(i)
        } else {
            None
        };
        let Some(free) = free else {
            self.enqueue(i, prompt, from_director);
            let n = self.members[i].queue.len();
            self.post(Entry::Info(format!(
                "{name} está ocupado: a mensagem entrou na fila ({n})."
            )));
            return;
        };
        self.run(free, &prompt, from_director);
    }

    /// Para todos os bots que estão respondendo.
    pub fn stop_all(&mut self) {
        self.inbox.clear();
        for member in &mut self.members {
            member.chat.stop();
        }
        for bot in 0..BOTS.len().min(self.members.len()) {
            self.clear_queue(bot);
        }
    }

    /// As teclas do que está na tela, para o rodapé.
    pub fn help(&self) -> String {
        let chat = self.current();
        let help = chat.help();
        if chat.is_modal() {
            return help.into_owned();
        }
        let mut parts = vec![help.as_ref(), HELP];
        if !self.working().is_empty() || !self.inbox.is_empty() {
            parts.push(HELP_STOP);
        }
        parts.retain(|p| !p.is_empty());
        parts.join(" · ")
    }

    /// `Alt+↑/↓` trocam de chat, `Alt+0` abre o Geral, `Alt+1, 2, 3...` os
    /// bots na ordem da lista e `Alt+S` para todos; o resto vai para o chat
    /// na tela. Retorna se a tecla foi usada.
    pub fn handle_key(&mut self, key: KeyEvent) -> bool {
        if is_stop_all(&key) {
            self.stop_all();
            return true;
        }
        if key.modifiers.contains(KeyModifiers::ALT) {
            match key.code {
                KeyCode::Up => {
                    self.step(false);
                    return true;
                }
                KeyCode::Down => {
                    self.step(true);
                    return true;
                }
                // O AltGr chega como Ctrl+Alt no Windows, e digita.
                KeyCode::Char(c) if !key.modifiers.contains(KeyModifiers::CONTROL) => {
                    let chat = c.to_digit(10).map(|n| n as usize);
                    if let Some(chat) = chat.and_then(|n| self.listed().get(n).copied()) {
                        self.select(chat, None);
                        return true;
                    }
                }
                _ => {}
            }
        }
        // O terminal de uma execução é só de leitura: dele, só a rolagem e a cópia.
        if self.run.is_some()
            && !matches!(key.code, KeyCode::PageUp | KeyCode::PageDown)
            && !is_copy_key(&key)
        {
            return false;
        }
        self.current_mut().handle_key(key)
    }

    /// Passa à linha de baixo ou de cima da lista (o Geral, cada bot e as
    /// execuções dele), pulando os bots desativados.
    fn step(&mut self, down: bool) {
        let mut rows: Vec<(usize, Option<&String>)> = Vec::new();
        for i in self.listed() {
            rows.push((i, None));
            if let Some(bot) = i.checked_sub(1) {
                rows.extend(self.runs_of(bot).map(|r| (i, Some(&r.id))));
            }
        }
        let current = (self.selected, self.run.as_ref());
        let at = rows.iter().position(|row| *row == current).unwrap_or(0);
        let next = (at + if down { 1 } else { rows.len() - 1 }) % rows.len();
        let (selected, run) = (rows[next].0, rows[next].1.cloned());
        self.select(selected, run);
    }

    /// Seleciona o chat `selected` e, com `run`, o terminal dessa execução
    /// (o `tick` o abre).
    fn select(&mut self, selected: usize, run: Option<String>) {
        self.selected = selected;
        self.run = run;
    }

    /// O que cada linha da sidebar seleciona, na ordem de [`Self::sidebar`]:
    /// o bot, os subagentes nativos (só o estado, então o próprio bot) e as
    /// execuções dele.
    fn row_at(&self, line: usize) -> Option<(usize, Option<String>)> {
        let mut rows = Vec::new();
        for i in self.listed() {
            rows.push((i, None));
            if let Some(member) = i.checked_sub(1).and_then(|b| self.members.get(b)) {
                rows.extend(std::iter::repeat_n(
                    (i, None),
                    member.chat.subagents().len(),
                ));
                rows.extend(self.runs_of(i - 1).map(|r| (i, Some(r.id.clone()))));
            }
        }
        rows.into_iter().nth(line)
    }

    /// Clique numa linha da sidebar seleciona o bot ou a execução (como o
    /// `Alt+↑/↓`); o resto do mouse vai para o chat aberto.
    pub fn handle_mouse(&mut self, mouse: MouseEvent) {
        let (side, scroll) = self.side.get();
        if mouse.kind == MouseEventKind::Down(MouseButton::Left)
            && side.contains((mouse.column, mouse.row).into())
        {
            // A primeira linha fica abaixo da borda de cima.
            let line = usize::from(mouse.row.saturating_sub(side.y + 1)) + scroll;
            if let Some((selected, run)) = self.row_at(line).filter(|_| {
                mouse.row > side.y && mouse.row < side.y + side.height.saturating_sub(4)
            }) {
                self.select(selected, run);
            }
            return;
        }
        self.current_mut().handle_mouse(mouse);
    }

    /// As execuções do `terra send` mandadas pelo bot `i` de `members`. As
    /// das cópias aparecem no original: elas mandam com o mesmo nome.
    fn runs_of(&self, i: usize) -> impl Iterator<Item = &Run> {
        let id = BOTS.get(i).map(|b| b.id);
        self.runs
            .iter()
            .filter(move |r| Some(r.from.as_str()) == id)
    }

    /// Os chats da lista, como em `selected`: o Geral e os bots ativos.
    fn listed(&self) -> Vec<usize> {
        std::iter::once(0)
            .chain(self.order().into_iter().map(|i| i + 1))
            .filter(|i| !self.is_off(*i))
            .collect()
    }

    fn is_off(&self, i: usize) -> bool {
        i > 0 && self.members.get(i - 1).is_some_and(|m| m.disabled)
    }

    pub fn draw(&self, frame: &mut Frame, area: Rect) {
        let [side, main] =
            Layout::horizontal([Constraint::Length(SIDEBAR_WIDTH), Constraint::Fill(1)])
                .areas(area);
        // A lista rola para a linha selecionada não sumir embaixo.
        let list = self.sidebar();
        let at = list.iter().position(|line| {
            line.spans
                .first()
                .is_some_and(|s| s.content.trim_start().starts_with(theme::FOCUS_MARKER))
        });
        let scroll = at.map_or(0, |at| {
            (at + 1).saturating_sub(side.height.saturating_sub(7).max(1).into())
        });
        self.side.set((side, scroll));
        let list = Paragraph::new(list).scroll((scroll as u16, 0));
        frame.render_widget(list.block(sidebar_block()), side);
        // Nas três últimas linhas de dentro da box: o total de tokens, sem
        // cache, embaixo os de cache e o consumo das 5 horas (quando o
        // provedor informa).
        let line = |from_bottom| {
            Rect::new(
                side.x + 2,
                side.bottom().saturating_sub(from_bottom),
                side.width.saturating_sub(4),
                1,
            )
        };
        if let Some(note) = &self.auto_note {
            let note = Span::styled(note.clone(), theme::variant(Variant::Warning));
            frame.render_widget(Paragraph::new(note), line(5));
        }
        let total = format!("{} Tokens", compact_count(self.tokens_used()));
        frame.render_widget(Paragraph::new(Span::styled(total, theme::muted())), line(4));
        let cache = format!("{} de cache", compact_count(self.cache_tokens_used()));
        frame.render_widget(Paragraph::new(Span::styled(cache, theme::muted())), line(3));
        if let Some(label) = self.geral.session_usage_label() {
            frame.render_widget(Paragraph::new(Span::styled(label, theme::muted())), line(2));
        }
        let chat = self.current();
        // O terminal de uma execução não tem o painel de entrada.
        let height = self.run.as_ref().map_or_else(|| chat.height(), |_| 0);
        let activity = if self.selected == 0 && self.run.is_none() {
            self.activity_lines()
        } else {
            Vec::new()
        };
        let [header, history, working, panel] = Layout::vertical([
            Constraint::Length(1),
            Constraint::Fill(1),
            Constraint::Length(activity.len() as u16),
            Constraint::Length(height),
        ])
        .areas(main);
        frame.render_widget(Paragraph::new(activity), working);
        frame.render_widget(Paragraph::new(self.header()), header);
        chat.draw_history(frame, history);
        if self.run.is_none() {
            chat.draw(frame, panel);
        }
    }

    /// O painel do Geral: de cada bot trabalhando, o que faz agora e a
    /// tarefa; vazio com todos parados.
    fn activity_lines(&self) -> Vec<Line<'static>> {
        self.working()
            .into_iter()
            .flat_map(|i| self.activity_of(i))
            .collect()
    }

    /// Os bots trabalhando, na ordem da lista.
    fn working(&self) -> Vec<usize> {
        let mut order = self.order();
        order.retain(|&i| self.members[i].chat.is_running());
        order
    }

    /// O painel ao lado do chat principal: os bots chamados e trabalhando,
    /// com os subagentes de cada um.
    pub fn draw_working(&self, frame: &mut Frame, area: Rect) {
        let mut lines: Vec<Line> = self
            .working()
            .into_iter()
            .flat_map(|i| {
                let mut lines = self.activity_of(i).to_vec();
                lines.extend(self.subagent_lines(Some(i)));
                lines
            })
            .collect();
        let mut block = Block::bordered()
            .border_type(BorderType::Rounded)
            .border_style(theme::border())
            .title(" Agentes ");
        if lines.is_empty() {
            lines.push(Line::styled("Nenhum trabalhando.", theme::muted()));
        } else {
            block = block.title_bottom(Line::from(theme::hints(
                format!(" {HELP_STOP} "),
                theme::muted(),
            )));
        }
        frame.render_widget(Paragraph::new(lines).block(block), area);
    }

    /// O que o bot `i` faz agora e, embaixo, a tarefa e a fila.
    fn activity_of(&self, i: usize) -> [Line<'static>; 2] {
        let m = &self.members[i];
        let (doing, color) = match m.chat.pending_request() {
            Some(request) => (format!("espera você: {request}"), Variant::Warning),
            None => (m.chat.doing().unwrap_or_default(), Variant::Success),
        };
        let queued = match m.queue.len() {
            0 => String::new(),
            n => format!(" · fila {n}"),
        };
        [
            Line::from(vec![
                Span::styled(
                    format!(" {} ", m.chat.activity_symbol()),
                    theme::variant(color),
                ),
                Span::styled(self.name(i), theme::section_title()),
                Span::styled(format!(" · {doing}"), theme::text()),
            ]),
            Line::styled(format!("   {}{queued}", m.task), theme::muted()),
        ]
    }

    /// O Geral e os bots, com uma bolinha: verde respondendo, amarela
    /// esperando uma permissão.
    fn sidebar(&self) -> Vec<Line<'static>> {
        self.listed()
            .into_iter()
            .flat_map(|i| {
                let name = i
                    .checked_sub(1)
                    .map_or_else(|| GERAL.to_string(), |i| self.name(i));
                let member = i.checked_sub(1).and_then(|i| self.members.get(i));
                let chat = member.map(|m| &m.chat);
                let queued = member.map_or(0, |m| m.queue.len());
                let dot = match chat {
                    Some(c) if c.pending_request().is_some() => theme::variant(Variant::Warning),
                    Some(c) if c.is_running() => theme::variant(Variant::Success),
                    _ => theme::muted(),
                };
                let symbol = match chat {
                    Some(c) => c.activity_symbol(),
                    None => "●",
                };
                let selected = i == self.selected && self.run.is_none();
                let marker = if selected { theme::FOCUS_MARKER } else { " " };
                let style = if selected {
                    theme::focused()
                } else {
                    theme::text()
                };
                let mut line = vec![
                    Span::styled(format!("{marker} "), style),
                    Span::styled(format!("{} ", symbol), dot),
                    Span::styled(name, style),
                ];
                if queued > 0 {
                    line.push(Span::styled(format!(" fila {queued}"), theme::muted()));
                }
                std::iter::once(Line::from(line))
                    .chain(self.subagent_lines(i.checked_sub(1)))
                    .collect::<Vec<_>>()
            })
            .collect()
    }

    /// Os subagentes do bot `bot` (índice em `members`), indentados embaixo
    /// dele com o status: os nativos do turno e as execuções do `terra send`.
    fn subagent_lines(&self, bot: Option<usize>) -> Vec<Line<'static>> {
        let Some(bot) = bot else { return Vec::new() };
        let native = self.members.get(bot).into_iter().flat_map(|m| {
            m.chat
                .subagents()
                .iter()
                .map(|(_, note, status)| (note.clone(), status.clone()))
        });
        let native = native.map(|(note, status)| (note, status, false));
        let sent = self.runs_of(bot).map(|r| {
            let selected = self.run.as_ref() == Some(&r.id);
            (r.agent.clone(), status_label(r.state).to_string(), selected)
        });
        native
            .chain(sent)
            .map(|(note, status, selected)| {
                let note: String = note.chars().take(14).collect();
                let style = match status.as_str() {
                    "falhou" | "recusado" | "tempo" => theme::variant(Variant::Danger),
                    "concluído" => theme::variant(Variant::Success),
                    _ => theme::muted(),
                };
                let (indent, name) = if selected {
                    (format!("  {} └ ", theme::FOCUS_MARKER), theme::focused())
                } else {
                    ("    └ ".to_string(), theme::text())
                };
                Line::from(vec![
                    Span::styled(indent, name),
                    Span::styled(format!("{note} "), name),
                    Span::styled(status, style),
                ])
            })
            .collect()
    }

    /// O nome do chat e, num bot, o provedor e o modelo que ele usa.
    fn header(&self) -> Line<'static> {
        if let Some(run) = self.runs.iter().find(|r| Some(&r.id) == self.run.as_ref()) {
            return Line::from(vec![
                Span::styled(format!(" ▶ {}", run.agent), theme::section_title()),
                Span::styled(format!(" · {}", status_label(run.state)), theme::muted()),
            ]);
        }
        if self.selected == 0 {
            return Line::from(vec![
                Span::styled(format!(" {GERAL}"), theme::section_title()),
                Span::styled(" · a mensagem vai para todos os bots", theme::muted()),
            ]);
        }
        let chat = self.current();
        let provider = chat.adapter().map_or("Nenhum", |a| a.name());
        let model = chat
            .default_model()
            .map_or_else(|| "Padrão".to_string(), |m| chat.model_label_of(&m));
        Line::from(vec![
            Span::styled(
                format!(" {}", self.name(self.selected - 1)),
                theme::section_title(),
            ),
            Span::styled(format!(" · {provider} · {model}"), theme::muted()),
        ])
    }
}

/// As execuções criadas hoje e as que ainda não terminaram: as concluídas
/// continuam na lista quando o terra abre de novo.
pub(crate) fn runs_today(home: &std::path::Path) -> Vec<Run> {
    let today = run::today();
    run::list(home)
        .into_iter()
        .filter(|r| {
            matches!(r.state, RunState::Queued | RunState::Running)
                || run::local_date(r.created) == Some(today)
        })
        .collect()
}

/// O `Alt+S`, que para todos os bots.
pub(crate) fn is_stop_all(key: &KeyEvent) -> bool {
    key.modifiers.contains(KeyModifiers::ALT) && matches!(key.code, KeyCode::Char('s' | 'S'))
}

fn status_label(state: RunState) -> &'static str {
    match state {
        RunState::Queued => "na fila",
        RunState::Running => "rodando",
        RunState::Done => "concluído",
        RunState::Failed => "falhou",
        RunState::Timeout => "tempo",
        RunState::Rejected => "recusado",
    }
}

fn sidebar_block() -> Block<'static> {
    Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(theme::border())
        .title(" Chat ")
        .padding(Padding::horizontal(1))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::chat::tests::{done, fake_chat};
    use crate::engine::agent::AgentEvent;

    fn alt(code: KeyCode) -> KeyEvent {
        KeyEvent::new(code, KeyModifiers::ALT)
    }

    /// O time com bots de mentira: o Diretor responde `director` e os outros
    /// "feito"; o que cada um recebeu fica em `sent`.
    fn team(director: &str) -> (TeamsView, Vec<crate::cli::chat::tests::Sent>) {
        let (members, sent) = BOTS
            .iter()
            .enumerate()
            .map(|(i, _)| {
                let reply = if i == DIRETOR { director } else { "feito" };
                let events = vec![
                    AgentEvent::TextStart,
                    AgentEvent::TextDelta(reply.into()),
                    done(10),
                ];
                let (chat, sent) = fake_chat(true, events);
                let mut member = Member::new(i, 1, &AgentSettings::default(), chat);
                member.disabled = false;
                (member, sent)
            })
            .unzip();
        let mut view = TeamsView {
            members,
            ..TeamsView::default()
        };
        view.geral.set_relay();
        (view, sent)
    }

    #[test]
    fn bots_sem_contexto_do_session_start_e_com_cache_curto_menos_o_diretor() {
        let hook = |event: &str| crate::extension::Hook {
            event: event.into(),
            matcher: String::new(),
            command: "ai-memory".into(),
        };
        let ext = Contribution {
            hooks: vec![hook("SessionStart"), hook("PostToolUse")],
            ..Default::default()
        };
        for bot in &BOTS {
            let got = scoped(&ext, bot);
            let start = &got.hooks[0].command;
            assert_eq!(start.ends_with("> /dev/null"), cfg!(unix), "{}", bot.name);
            assert_eq!(got.hooks[1].command, "ai-memory", "{}", bot.name);
            let short = got
                .env
                .iter()
                .any(|(k, v)| k == "CLAUDE_CODE_PROMPT_CACHE_TTL" && v == "5m");
            assert_eq!(short, bot.id != "diretor", "{}", bot.name);
        }
    }

    #[test]
    fn cada_bot_tem_o_workstream_so_dele() {
        let ext = Contribution::default();
        let a = scoped(&ext, &BOTS[0]).workstream("claude");
        let b = scoped(&ext, &BOTS[1]).workstream("claude");
        assert_eq!(a, "terra-claude-diretor");
        assert_ne!(a, b);
    }

    #[test]
    fn cada_bot_tem_so_as_ferramentas_do_ai_memory_da_funcao() {
        let ext = Contribution {
            mcp_servers: vec![crate::extension::McpServer {
                name: "ai-memory".into(),
                ..Default::default()
            }],
            ..Default::default()
        };
        for bot in &BOTS {
            let got = scoped(&ext, bot);
            let denied = |tool: &str| {
                got.disallowed
                    .contains(&format!("mcp__ai-memory__memory_{tool}"))
            };
            let access = (denied("query"), denied("write_page"), denied("lint"));
            match bot.id {
                "diretor" => assert_eq!(access, (false, true, true)),
                "analista" => assert_eq!(access, (false, true, true)),
                "docs" => assert_eq!(access, (false, false, true)),
                _ => {
                    assert!(got.mcp_servers.is_empty(), "{}", bot.name);
                    assert_eq!(got.disallowed, ["mcp__ai-memory"], "{}", bot.name);
                    continue;
                }
            }
            assert_eq!(got.mcp_servers.len(), 1, "{}", bot.name);
        }
    }

    #[test]
    fn so_o_analista_tem_os_mcps_skills_e_ferramentas_do_usuario() {
        use crate::engine::agent::adapters::claude::isolation_args;
        let ext = Contribution::default();
        for bot in &BOTS {
            let args = isolation_args(&scoped(&ext, bot));
            if bot.id == ANALISTA {
                assert!(!args.contains(&"--strict-mcp-config".to_string()));
                assert!(!args.contains(&"--tools".to_string()));
            } else {
                assert!(
                    args.contains(&"--strict-mcp-config".to_string()),
                    "{}",
                    bot.name
                );
                assert!(args.contains(&"--tools".to_string()), "{}", bot.name);
            }
        }
    }

    #[test]
    fn cada_tarefa_do_diretor_comeca_uma_conversa_nova() {
        let (mut view, _) = team("feito");
        let bot = DIRETOR + 1;
        let events = vec![
            AgentEvent::Init {
                session_id: "s1".into(),
                model: "sonnet".into(),
                permission_mode: crate::engine::agent::ReportedMode::Unknown(String::new()),
            },
            AgentEvent::TextStart,
            AgentEvent::TextDelta("feito".into()),
            done(10),
        ];
        let (chat, bot_sent) = fake_chat(true, events);
        view.members[bot].chat = chat;
        view.send(bot, "[Diretor] primeira", true);
        view.tick();
        view.send(bot, "[Diretor] segunda", true);
        assert_eq!(bot_sent.borrow()[1].2, None);
    }

    #[test]
    fn resposta_longa_chega_cortada_ao_diretor_com_o_fim() {
        let reply = format!("{}FIM", "a".repeat(5000));
        let short = for_director(&reply);
        assert!(short.chars().count() < 2100);
        assert!(short.ends_with("FIM"));
        assert_eq!(for_director("curta"), "curta");
    }

    #[test]
    fn alt_setas_trocam_de_chat_dando_a_volta() {
        let (mut view, _) = team("ok");
        assert!(view.handle_key(alt(KeyCode::Down)));
        assert_eq!(view.selected, 1);
        assert!(view.handle_key(alt(KeyCode::Up)));
        assert!(view.handle_key(alt(KeyCode::Up)));
        assert_eq!(view.selected, BOTS.len());
    }

    #[test]
    fn alt_baixo_no_bot_seleciona_o_sub_agente_dele() {
        let (mut view, _) = team("ok");
        view.runs = vec![
            Run::from_json(&serde_json::json!({
                "id": "r1", "agent": "terra-dev", "message": "m1",
                "from": BOTS[DIRETOR].id, "state": "running",
                "level": 1, "hops": 1, "note": "n.md",
            }))
            .unwrap(),
        ];
        view.handle_key(alt(KeyCode::Down));
        view.handle_key(alt(KeyCode::Down));
        assert_eq!(view.run.as_deref(), Some("r1"));
    }

    #[test]
    fn so_o_diretor_recebe_o_geral_e_chama_quem_precisa() {
        let (mut view, sent) = team("Vamos.\n@Analista: veja o login");
        view.geral.remote_input("revisem o login");
        view.tick();
        assert_eq!(
            sent[0].borrow()[0].0,
            "[Chat geral] Usuário: revisem o login"
        );
        assert_eq!(sent[1].borrow()[0].0, "[Diretor] veja o login");
        // Os outros bots continuam parados.
        assert!(sent[2..].iter().all(|s| s.borrow().is_empty()));

        // A resposta do Analista volta ao Diretor.
        view.tick();
        assert!(sent[0].borrow()[1].0.contains("[Analista]: feito"));
    }

    #[test]
    fn bot_esperando_permissao_avisa_no_geral() {
        let (mut view, _) = team("@Deployment: faça o merge");
        let ask = vec![AgentEvent::PermissionRequest {
            id: "r1".into(),
            name: "Bash".into(),
            detail: "gh pr merge".into(),
        }];
        view.members[6].chat = fake_chat(true, ask).0;
        view.geral.remote_input("publique");
        view.tick();
        view.tick();
        let avisos = view
            .geral
            .history
            .entries()
            .iter()
            .filter(|e| matches!(e, Entry::Info(t) if t.starts_with("Deployment espera você")))
            .count();
        assert_eq!(avisos, 1);
    }

    #[test]
    fn cerquilha_fala_so_com_o_bot_e_desativado_nao_recebe() {
        let (mut view, sent) = team("ok");
        view.geral.remote_input("#QA confira o login");
        view.tick();
        assert_eq!(
            sent[5].borrow()[0].0,
            "[Chat geral] Usuário: confira o login"
        );
        assert!(sent[0].borrow().is_empty());
        // A resposta do QA não volta ao Diretor.
        view.tick();
        assert!(sent[0].borrow().is_empty());

        view.members[4].disabled = true;
        view.geral.remote_input("#Tester rode os testes");
        view.tick();
        assert!(sent[4].borrow().is_empty());
    }

    #[test]
    fn bot_desativado_nao_esta_na_lista() {
        let (mut view, _) = team("ok");
        view.members[1].disabled = true;
        let names: Vec<String> = view
            .sidebar()
            .iter()
            .map(|l| l.spans.last().unwrap().content.to_string())
            .collect();
        assert!(!names.contains(&BOTS[1].name.to_string()));
        assert!(names.contains(&BOTS[0].name.to_string()));
        // O Alt+↓ do Diretor pula o desativado.
        view.selected = 1;
        view.handle_key(alt(KeyCode::Down));
        assert_eq!(view.selected, 3);
        // O Alt+número segue a lista: 0 é o Geral e o 2, o segundo bot dela.
        view.handle_key(alt(KeyCode::Char('0')));
        assert_eq!(view.selected, 0);
        view.handle_key(alt(KeyCode::Char('2')));
        assert_eq!(view.selected, 3);
    }

    #[test]
    fn bot_roda_no_maximo_3_tarefas_do_diretor_por_pedido() {
        // O Diretor chama o Analista a cada resposta dele.
        let (mut view, sent) = team("@Analista: de novo");
        view.geral.remote_input("oi");
        for _ in 0..10 {
            view.tick();
        }
        assert_eq!(sent[1].borrow().len(), MAX_TASKS as usize);

        // Um pedido novo do usuário libera de novo.
        view.geral.remote_input("siga");
        view.tick();
        assert_eq!(sent[1].borrow().len(), MAX_TASKS as usize + 1);
    }

    #[test]
    fn tarefa_a_bot_desativado_volta_ao_diretor() {
        let (mut view, sent) = team("@Analista: analise");
        view.members[1].disabled = true;
        view.geral.remote_input("oi");
        view.tick();
        view.tick();
        assert!(sent[0].borrow()[1].0.contains("[Analista]: (desativado"));
    }

    #[test]
    fn a_sidebar_se_chama_chat_e_o_rodape_tem_a_barra_de_consumo() {
        let (mut view, _) = team("feito");
        for chat in
            std::iter::once(&mut view.geral).chain(view.members.iter_mut().map(|m| &mut m.chat))
        {
            chat.apply_settings(
                &AgentSettings {
                    usage: crate::settings::UsageSettings {
                        visible: true,
                        ..Default::default()
                    },
                    ..AgentSettings::default()
                },
                None,
            );
        }
        view.set_session_usage(Some(UsageWindow {
            label: "Sessão (5 h)".into(),
            percent: 42.0,
            resets_at: None,
            detail: None,
            session: true,
        }));
        let mut terminal =
            ratatui::Terminal::new(ratatui::backend::TestBackend::new(100, 30)).unwrap();
        terminal.draw(|f| view.draw(f, f.area())).unwrap();
        let buf = terminal.backend().buffer();
        let text: String = (0..30)
            .flat_map(|y| (0..100).map(move |x| (x, y)))
            .map(|(x, y)| buf[(x, y)].symbol().to_string())
            .collect();
        assert!(text.contains(" Chat "), "{text}");
        assert!(text.contains("58% restantes"), "{text}");
    }

    #[test]
    fn bot_parado_mostra_a_bolinha() {
        let (view, _) = team("feito");
        assert_eq!(view.members[0].chat.activity_symbol(), "●");
    }

    #[test]
    fn o_rodape_mostra_o_total_e_embaixo_o_cache() {
        let (mut view, _) = team("feito");
        let events = vec![
            AgentEvent::TextStart,
            AgentEvent::TextDelta("feito".into()),
            AgentEvent::Done {
                is_error: false,
                message: None,
                tokens: 1_500,
                cache_tokens: 90_000,
                denied: 0,
            },
        ];
        view.members[0].chat = fake_chat(true, events).0;
        view.geral.remote_input("oi");
        view.tick();
        let mut terminal =
            ratatui::Terminal::new(ratatui::backend::TestBackend::new(80, 24)).unwrap();
        terminal.draw(|f| view.draw(f, f.area())).unwrap();
        let buf = terminal.backend().buffer();
        let row = |y| (0..22).map(|x| buf[(x, y)].symbol()).collect::<String>();
        assert!(row(20).contains("1.5K Tokens"), "{}", row(20));
        assert!(row(21).contains("90K de cache"), "{}", row(21));
    }

    #[test]
    fn o_rodape_mostra_quanto_resta_das_5_horas() {
        let (mut view, _) = team("feito");
        view.set_session_usage(Some(UsageWindow {
            label: "Sessão (5 h)".into(),
            percent: 42.0,
            resets_at: None,
            detail: None,
            session: true,
        }));
        let mut terminal =
            ratatui::Terminal::new(ratatui::backend::TestBackend::new(80, 24)).unwrap();
        terminal.draw(|f| view.draw(f, f.area())).unwrap();
        let buf = terminal.backend().buffer();
        let row: String = (0..22).map(|x| buf[(x, 22)].symbol()).collect();
        assert!(row.contains("58% restantes"), "{row}");
    }

    #[test]
    fn prompt_para_bot_ocupado_entra_na_fila_e_volta_do_banco() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("w.sql");
        let (mut view, sent) = team("feito");
        view.set_history_file(file.clone());
        let bot = DIRETOR + 1;
        view.send(bot, "primeiro", false);
        view.send(bot, "[Diretor] segundo", true);
        assert_eq!(view.members[bot].queue.len(), 1);
        assert_eq!(sent[bot].borrow().len(), 1);

        // Reaberto, o terra lê a fila de volta do banco, e a tarefa do
        // Diretor continua voltando a ele.
        let (mut reopened, _) = team("feito");
        reopened.set_history_file(file);
        reopened.load_queue();
        assert!(reopened.members[bot].queue[0].1.ends_with("segundo"));
        assert!(reopened.members[bot].queue[0].2);

        // Terminado o primeiro, o próximo da fila roda sozinho.
        view.tick();
        assert!(sent[bot].borrow()[1].0.ends_with("segundo"));
        assert!(view.members[bot].queue.is_empty());
    }

    #[test]
    fn o_subagente_aparece_sob_o_bot_que_o_criou() {
        let (mut view, _) = team("ok");
        let sub = AgentEvent::Subagent {
            id: "a1".into(),
            note: "achar o bug".into(),
            status: "rodando".into(),
        };
        view.members[1].chat = fake_chat(true, vec![sub, done(10)]).0;
        view.members[1].chat.submit("x");
        view.members[1].chat.tick();
        view.runs.push(Run {
            id: "r1".into(),
            agent: "terra-dev".into(),
            message: "m1".into(),
            from: BOTS[1].id.into(),
            level: 1,
            hops: 1,
            note: Default::default(),
            state: RunState::Done,
            created: 0,
            started: None,
            finished: None,
            provider: "claude".into(),
            model: None,
            usage: None,
            error: None,
            summary: None,
        });
        let text: Vec<String> = view
            .sidebar()
            .iter()
            .map(|l| l.spans.iter().map(|s| s.content.as_ref()).collect())
            .collect();
        assert!(text[2].ends_with(BOTS[1].name));
        assert!(text[3].contains("└ achar o bug rodando"));
        assert!(text[4].contains("└ terra-dev concluído"));
        assert!(text[5].ends_with(BOTS[2].name));
    }

    fn done_run(created: u64) -> Run {
        Run {
            id: "r1".into(),
            agent: "terra-dev".into(),
            message: "m1".into(),
            from: BOTS[1].id.into(),
            level: 1,
            hops: 1,
            note: Default::default(),
            state: RunState::Done,
            created,
            started: None,
            finished: None,
            provider: "claude".into(),
            model: None,
            usage: None,
            error: None,
            summary: None,
        }
    }

    #[test]
    fn a_execucao_concluida_aparece_ao_abrir_o_terra_de_novo() {
        let home = tempfile::tempdir().unwrap();
        done_run(crate::hub::protocol::now() - 1)
            .save(home.path())
            .unwrap();
        let runs = runs_today(home.path());
        assert_eq!(runs.len(), 1);
        assert_eq!(runs[0].state, RunState::Done);
    }

    #[test]
    fn o_clique_na_linha_da_execucao_abre_o_terminal_dela() {
        let (mut view, _) = team("ok");
        view.runs.push(done_run(0));
        view.side.set((Rect::new(0, 0, SIDEBAR_WIDTH, 20), 0));
        // Geral, o bot 0, o bot 1 e, embaixo dele, a execução (borda + 3).
        view.handle_mouse(MouseEvent {
            kind: MouseEventKind::Down(MouseButton::Left),
            column: 3,
            row: 4,
            modifiers: KeyModifiers::NONE,
        });
        assert_eq!((view.selected, view.run.as_deref()), (2, Some("r1")));
    }

    #[test]
    fn simultaneos_limita_quantas_instancias_do_bot_trabalham() {
        let (mut view, sent) = team("@QA: um\n@QA: dois\n@QA: três");
        let qa = 5;
        view.members[qa].limit = 2;
        let (chat, copy_sent) = fake_chat(true, vec![done(10)]);
        let copy = Member::new(qa, 2, &AgentSettings::default(), chat);
        view.members.push(copy);

        view.ask("teste");
        view.tick();
        // O original e a cópia trabalham; a terceira tarefa espera na fila.
        assert_eq!(sent[qa].borrow()[0].0, "[Diretor] um");
        assert_eq!(copy_sent.borrow()[0].0, "[Diretor] dois");
        assert_eq!(view.members[qa].queue.len(), 1);
        assert_eq!(view.members.len(), BOTS.len() + 1);
        let names: Vec<String> = view.activity_lines().iter().map(Line::to_string).collect();
        assert!(names[0].contains("QA ·") && names[2].contains("QA 2 ·"));
    }

    #[test]
    fn a_resposta_de_cada_bot_volta_ao_chat_principal_na_caixa_dele() {
        let (mut view, _) = team("@Analista: veja");
        view.ask("oi");
        view.tick();
        view.tick();
        let names: Vec<String> = view
            .take_posts()
            .into_iter()
            .filter_map(|e| match e {
                Entry::Bot { name, .. } => Some(name),
                _ => None,
            })
            .collect();
        assert_eq!(names, ["Diretor", "Analista"]);
    }

    #[test]
    fn geral_shows_what_each_busy_bot_is_doing() {
        let (mut view, _) = team("ok");
        assert!(view.activity_lines().is_empty());
        let events = vec![AgentEvent::ToolUse {
            name: "Bash".into(),
            detail: "cargo test".into(),
        }];
        view.members[1].chat = fake_chat(true, events).0;
        view.send(1, "[Diretor] rode os testes", true);
        view.members[1].chat.tick();
        let text: Vec<String> = view.activity_lines().iter().map(Line::to_string).collect();
        assert!(text[0].contains("Analista · Bash: cargo test"), "{text:?}");
        assert!(text[1].contains("rode os testes"), "{text:?}");
    }
}
