# terraforme

CLI multiplataforma (Linux e Windows) para salvar e alternar entre diretórios de trabalho pelo terminal, com interface ratatui no tema Catppuccin Mocha.

Documentação também no site: <https://augustowtg.github.io/terraforme/>.

O binário se chama `terra`. O dia a dia é feito pelo comando `terra`, uma função de shell instalada junto com ele.

## Instalação

A instalação [direto do GitHub](#direto-do-github) baixa o binário já compilado da última release, sem precisar do Rust. Os instaladores rodados de um clone compilam o código: é preciso ter o Rust instalado (`cargo`); se não tiver, instale em <https://rustup.rs>.

Os instaladores mostram o banner TERRAFORME, a versão, uma barra de progresso com os passos e pedem confirmação antes de começar: escolha **SIM** ou **NÃO** com `←`/`→` e confirme com `Enter`. Para instalar sem a pergunta (ex.: fora de um terminal interativo), passe `-y`. Se um passo falhar, o instalador mostra o fim do log de compilação.

Se o **terraforme antigo** (o de antes do terra, com o `terraforme-mcp` e o `terraforme-pet`) estiver na máquina, aparece o passo **Desinstalar o terraforme antigo**, com SIM ou NÃO (com `-y`, desinstala). Com SIM, o instalador encerra o daemon e o mascote (no Windows, também o `terraforme`), remove os binários e guarda a config e os dados dele com o sufixo `.antigo-<data>` (`~/.config/terraforme` e `~/.local/share/terraforme` no Linux; `%APPDATA%\terraforme` e `%LOCALAPPDATA%\terraforme` no Windows), em vez de apagar. O RTK, o ai-memory e o `~/.terraforme` do terra ficam. Sem o antigo, o passo nem aparece.

Depois, o instalador pergunta se é para instalar as [extensões](#extensões) (SIM ou NÃO, como na confirmação; com `-y`, instala as que faltam). Com SIM, aparece um menu no estilo da lista de extensões das Configurações (`[x] 1. RTK - descrição`), com as três marcadas: `↑`/`↓` escolhem, `Espaço` marca ou desmarca e `Enter` confirma. As que já estão instaladas (no `PATH`) aparecem com uma bola verde (`● 1. RTK - descrição (instalada)`), sem a caixa, e não entram na instalação; com todas instaladas, o instalador nem pergunta. Só então os passos das escolhidas entram na lista do instalador. Para cada uma:

- instala o **RTK** com `cargo install --git https://github.com/rtk-ai/rtk rtk` (se o `rtk` ainda não estiver no `PATH`). O RTK não precisa de setup: o terra passa o hook dele ao agente;
- instala o **ai-memory** pelo instalador oficial (`install.sh` no Linux, `install.ps1` pelo PowerShell no Windows), se ainda não estiver no `PATH`, e roda o `ai-memory setup --yes`: o servidor como serviço do usuário (ou ao fazer login, no Windows) e os hooks, o MCP e as skills nos agentes que ele detectar. Rodar de novo não muda nada.
- instala o **Graphify** com `uv tool install graphifyy` (ou `pipx install graphifyy`, sem o `uv`), se o `graphify` ainda não estiver no `PATH`, e roda o `graphify install`, que registra a skill `/graphify` nos agentes;

Com NÃO, os passos das extensões nem aparecem. O LLM do ai-memory (para a consolidação das memórias) continua desligado até você configurar um provedor (`AI_MEMORY_LLM_PROVIDER`, ver a documentação do ai-memory).

### Direto do GitHub

Sem clonar o repositório, um comando baixa a última release (o código e o binário compilado para Linux x86_64 ou Windows x86_64) e roda o instalador do sistema, que instala o binário baixado em vez de compilar. Assim, não precisa do Rust:

```bash
# Linux ou Git Bash
curl -fsSL https://raw.githubusercontent.com/Augustowtg/terraforme/main/install.sh | bash
```

```powershell
# Windows (PowerShell; precisa do Git for Windows, que roda o instalador)
irm https://raw.githubusercontent.com/Augustowtg/terraforme/main/install.ps1 | iex
```

Para instalar sem a pergunta, use `curl ... | bash -s -- -y`. Para outra branch ou tag, defina `TERRAFORME_REF` (ex.: `TERRAFORME_REF=v0.8.17`; no PowerShell, `$env:TERRAFORME_REF='v0.8.17'` antes do `irm`). Numa tag sem binário compilado (as anteriores à v0.8.17), numa branch (como a `main`) ou em outro processador, o instalador compila com o `cargo` o código baixado, como os instaladores abaixo com `--dev`. O RTK das extensões é compilado com o `cargo`: sem o Rust, o instalador pula o RTK e avisa no fim. Os passos são os mesmos dos instaladores abaixo.

Quando há versão nova, o `terra cli` a instala sozinho em segundo plano, e a aba **Atualização** aparece com o andamento e o que mudou; depois de instalada, feche e abra o terra para usar a versão nova. Se a instalação falha, o `Enter` na aba tenta de novo. Para atualizar pelo terminal, rode `terra upgrade`: ele roda o mesmo comando (o `install.sh` no Linux, o `install.ps1` no Windows), sem clonar o repositório: antes, confere no CHANGELOG do GitHub se há versão nova (se não há, avisa e para), instala sem perguntar e, no fim, mostra o que mudou. Com `--repo`, roda o instalador do repositório do diretório atual (ou de um diretório acima): o `install-linux.sh` no Linux e o `install.ps1` no Windows, que, rodado de um clone, chama o `install-win.sh` do próprio clone em vez de baixar. Os argumentos depois passam para o instalador: `terra upgrade -y`, `terra upgrade --repo --dev` (compila e instala o código do repositório).

Os binários vêm do workflow `release` do GitHub Actions: a cada tag `vX.Y.Z`, ele compila o `terra` para Linux (`terra-x86_64-unknown-linux-gnu`) e Windows (`terra-x86_64-pc-windows-msvc.exe`) e anexa os dois à release da tag, criando a release com as notas do CHANGELOG se ela ainda não existir. Para uma tag já publicada, rode o workflow pelo Actions com a tag.

### Linux

```bash
./install-linux.sh        # instala a última release do GitHub
./install-linux.sh --dev  # compila e instala este repositório
```

O script:

- baixa o binário da última release do GitHub (só x86_64) ou, com `--dev`, compila este repositório em modo release (precisa do Rust);
- copia o binário para `~/.local/bin/terra`;
- adiciona a função `terra` ao `~/.bashrc`, ao `~/.zshrc` (se o zsh estiver instalado) e ao `~/.config/fish/config.fish` (se o fish estiver instalado).

O bloco fica entre `# >>> terraforme >>>` e `# <<< terraforme <<<`. Rodar o script de novo substitui o bloco em vez de duplicar.

`~/.local/bin` precisa estar no `PATH`; o script avisa se não estiver.

### Windows (Git Bash)

```bash
./install-win.sh        # instala a última release do GitHub
./install-win.sh --dev  # compila e instala este repositório
```

O script:

- baixa o binário da última release do GitHub ou, com `--dev`, compila este repositório (precisa do Rust);
- copia `terra.exe` para `~/.terraforme/bin`;
- adiciona ao `~/.bashrc` essa pasta no `PATH` e a função `terra`, com os mesmos marcadores;
- garante que o `~/.bash_profile` carregue o `~/.bashrc`;
- põe `~/.terraforme/bin` no `PATH` do usuário, para o `terra` funcionar no PowerShell e no CMD;
- grava a função `terra` nos perfis do PowerShell (5.1 e 7, em `Documentos\WindowsPowerShell` e `Documentos\PowerShell`), com os mesmos marcadores, para o `terra workspace` entrar no diretório escolhido. Com a política de execução `Restricted` ou `AllSigned`, que não carrega o perfil, o passo pula os perfis e avisa: o `terra` funciona, mas o `terra workspace` só mostra o path (`Set-ExecutionPolicy -Scope CurrentUser RemoteSigned` e o instalador de novo resolvem). No CMD, o `terra workspace` também só mostra o path.

Depois, abra um terminal novo (Git Bash, PowerShell ou CMD). Pelo `irm ... | iex`, o `terra` já fica no `PATH` da janela do PowerShell em que você instalou.

## Uso

| Comando | O que faz |
| --- | --- |
| `terra --version` | Mostra a versão |
| `terra cli` | Abre a interface com as abas Chat, Teams, Terminal, Atualização (só com versão nova), Consumo e Configurações e registra o diretório atual em **Recentes** |
| `terra workspace` | Lista Recentes e Salvos; `Enter` entra no diretório escolhido |
| `terra workspace --list` | Só imprime os salvos e os recentes, sem abrir a lista; `--json` para scripts |
| `terra workspace --save` | Salva o diretório atual como workspace |
| `terra workspace --save --name <nome>` | Salva com um nome definido por você |
| `terra upgrade` | Atualiza o terra para a última release pelo instalador do GitHub, sem clonar o repositório, e mostra o que mudou |
| `terra usage` | Mostra o consumo da aba Consumo no terminal: os limites da conta do workspace e os tokens dos últimos 14 dias por modelo e, no diretório atual, por provedor e modelo (com todas as contas). `--provider <id>` e `--account <id>` escolhem outros, `--days <n>` muda o período e `--json` imprime para scripts |
| `terra status` | Mostra os terminais do terra abertos na máquina, separados por workspace, com as abas de cada um (pelo daemon orquestrador); `--json` para scripts |
| `terra send <agente> [texto] [--ref <arquivo>]... [--handoff <arquivo>] [--tag <tag>]` | Manda uma mensagem a outro agente: a uma aba com nome (`/agente`), que só mostra, ou a um agente do `~/.terraforme/orchestrator.toml`, que a processa numa execução do `claude` (veja `docs/infra/orquestrador.md`) |
| `terra send --lote <arquivo \| ->` | Manda várias mensagens de uma vez, uma por linha (`agente: texto`), sem um agente coordenando |
| `terra handoff new <agente>` | Cria uma nota de handoff em branco e mostra o caminho (para o `terra send --handoff`) |
| `terra term open` / `terra term list` / `terra term read <nome>` / `terra term send <nome> <texto>` | Só de dentro de um agente do terra: abre um terminal na aba Terminal da janela (e mostra o nome), lista os terminais, mostra a tela de um ou digita o texto nele e aperta `Enter` |
| `terra done [resumo]` | Dentro de uma execução despachada: guarda o resumo do que foi feito |
| `terra upgrade --repo` | Atualiza pelo instalador do repositório do diretório atual (`install-linux.sh` no Linux, `install.ps1` no Windows). Os argumentos passam para o instalador (ex.: `terra upgrade --repo --dev`) |

### Navegação no `terra cli`

| Tecla | Ação |
| --- | --- |
| `Shift+1`, `2`, `3`... / `Shift+←` / `Shift+→` | Trocam de aba (Chat, Teams, Terminal, Atualização — só com versão nova —, Consumo e Configurações); o `Tab` também passa à próxima. Escrevendo, `Shift+número` digita o símbolo (`!`, `@`...) e, com texto no input, `Shift+←`/`→` seleciona |
| `Ctrl+0`, `1`, `2`... / `Ctrl+←` / `Ctrl+→` (aba Chat) | Trocam de chat: `0` é o Principal e os números, os do `Alt+N`. Alguns terminais ficam com o `Ctrl+número` (ex.: o `Ctrl+0` no Windows Terminal); neles, use as setas |
| `Alt+N` / `Alt+W` (aba Chat) | Abre um chat novo / fecha o chat aberto (o Principal não fecha) |
| `i` / `a` (aba Chat) | Entra no modo INSERT da caixa de mensagem |
| `Enter` (escrevendo) | Envia a mensagem ao Claude |
| `↑` / `↓` (escrevendo) | Mostram as mensagens já enviadas (as 10 últimas guardadas no workspace, de execuções anteriores, e as desta execução), da mais nova para a mais antiga. Com o texto em várias linhas, primeiro andam entre as linhas. Depois da mais nova, o `↓` volta ao que estava sendo escrito |
| `/` no começo do input | Abre a lista de comandos do agente (com descrição), filtrada pelo que vier depois da `/`. `Enter` executa; cada comando é uma interface do terra (hoje, `/clear`: conversa nova; `/compact`: o agente resume a conversa e libera o contexto; `/model`: modelo e esforço; `/login`: login na conta; `/new-login`: conta nova; `/usage`: aba Consumo). A lista tem todos os comandos do Claude: os embutidos, os do modo interativo (ex.: `/help`, `/status`, `/resume`) e as skills e plugins, e os que ainda não têm aparecem esmaecidos, com "padrão do router": escolhidos com `Enter`, eles vão para o agente e a resposta dele aparece no chat (ex.: o `/context` e o `/cost` do Claude); com `Tab`, completam o input (ex.: `/config `) para receber argumentos (ex.: `/config model=opus`). Os que só existem no modo interativo do Claude respondem que não estão disponíveis |
| `/login` | Entra de novo na conta escolhida nas Configurações (token expirado ou revogado). O terra sai da tela e roda o `claude auth login` da conta, com o e-mail dela: o link aparece inteiro e clicável (e já copiado), e o código colado aparece ao digitar; `Enter` envia e `Enter` vazio cancela. No Antigravity, roda o `agy login` no terminal, e o `Ctrl+C` cancela. No fim, o terra volta |
| `/new-login` | Adiciona uma conta nova ao provedor, sem mexer nas que já existem. No Claude, o terra cria a pasta `~/.claude-conta-N` e roda o `claude auth login` nela, com a mesma interface do `/login` (sem e-mail: a página de login pede a conta). No Antigravity, a pasta é a `~/.gemini-conta-N`, com o `agy login`; ela tem conversas, MCP, skills e configurações próprias. No fim, a conta aparece na página do Provedor, nas Configurações, para ser escolhida |
| `/usage` | Abre a aba **Consumo** (limites de uso, crédito extra e o gráfico por dia) |
| `/model` | Escolhe o modelo e o esforço desta conversa (`↑`/`↓` modelo, `←`/`→` esforço, `Enter` escolhe). O item Default abre o menu do modelo padrão, que fica salvo |
| `@` (escrevendo) | Abre a lista de arquivos e pastas do diretório, filtrada pelo que vier depois do `@` e atualizada em tempo real. `↑`/`↓` escolhem, `Tab`/`Enter` inserem o caminho como um badge cinza (`@/src/main.rs`), `Esc` fecha. Um caminho escrito à mão vira badge ao sair dele (espaço, `Esc`, seta ou clique); se ele não existe, o badge é de um arquivo a criar: `create:@docs/test`, ou `create(JavaScript):@docs/test/script.js` num arquivo de texto ou código. O `Backspace` logo depois de um badge o volta a texto (`@src/main.rs`), com a lista aberta, para editar o caminho |
| `Esc` no modo NORMAL, com o Claude respondendo | Interrompe a resposta |
| `PageUp` / `PageDown`, roda do mouse | Rola o histórico do chat (a barra de rolagem aparece ao rolar e some 2 s depois) |
| Arrastar no histórico / duplo clique numa mensagem | Seleciona o trecho ou a mensagem inteira e copia para a área de transferência |
| `Insert` (escrevendo) | Alterna entre inserir e sobrescrever os caracteres à frente do cursor. Quando ligado, `● Insert` aparece na borda do input (assim como `● Caps` com o Caps Lock) |
| `Shift+Enter` (escrevendo) | Pula uma linha. No GNOME Terminal e em outros que não diferenciam o `Shift+Enter`, use `\` + `Enter`, `Alt+Enter` ou `Ctrl+J` (no Windows, o `Alt+Enter` liga a tela cheia e a ajuda mostra o `Shift+Enter`) |
| `Esc` no modo INSERT | Volta ao modo NORMAL |
| Mouse no input (aba Chat) | Clique posiciona o cursor; arrastar seleciona o texto (digitar substitui a seleção) |
| `Shift+Tab` (aba Chat) | Alterna o modo de permissão: Agente → Yolo → Manual → Accept Edits → Plan Mode. Fora do padrão (Agente), aparece o badge `Modo: ...`; o de consumo aparece depois do primeiro token. No canto direito da mesma linha, embaixo do status, a **barra de contexto** mostra o tamanho do contexto da sessão (ex.: `45K / 150K (30%)`): verde, laranja a partir da metade do ponto de compactar e vermelho a partir de 75% dele; no ponto, ela mostra **Compacte a conversa**. A barra vem oculta: para vê-la, troque o Display na seção Contexto da aba Configurações. À esquerda dela, a **barra de consumo** mostra quanto resta da sessão de 5 horas do provedor e quando ela zera (ex.: `58% · reseta 15:00`): verde, laranja de 50% para baixo, vermelha de 25% para baixo e cinza ao chegar em 0%. Ela vem oculta; para vê-la, troque o Display na seção Consumo da aba Configurações. Ela é atualizada quando uma resposta do agente termina e fica salva no `terra.sqlite`; ao abrir o terra, vale a última |
| `Alt+↑` / `Alt+↓` / `Alt+0`, `1`, `2`... (aba Teams) | Trocam de chat: `0` é o Geral e os números, os bots na ordem da lista |
| `Alt+S` (aba Teams, e no Chat com o Teams) | Para todos os bots |
| `Enter` (aba Terminal) | Entra no terminal selecionado (abre um, se não há nenhum); dentro dele, as teclas e o colar vão ao shell e o `Ctrl+Q` sai (`Alt+Q` no terminal do VS Code, que fica com o `Ctrl+Q`) |
| `Alt+N` (aba Terminal) | Abre um terminal novo |
| `Alt+↑` / `Alt+↓` / `Alt+1`, `2`, `3`... (aba Terminal) | Trocam de terminal |
| `Enter`, `↑` / `↓` (aba Atualização) | `Enter` tenta de novo a instalação se ela falhou; `↑`/`↓` rolam as notas |
| `Shift+Tab` (aba Configurações) | Alterna entre a seção Geral e a seção Extensões |
| `Espaço` (aba Configurações, Extensões) | Passa a extensão em foco de inativa para ativa nesta conta, usar sempre e inativa de novo; `←`/`→` trocam de página |
| `r` (aba Consumo) | Atualiza o consumo na hora (ele também se atualiza sozinho a cada minuto com a aba aberta) |
| `c` ou clique nos botões (aba Consumo) | Alterna o gráfico Consumo por dia entre **Sem cache** (padrão) e **Com cache** |
| Clique num dia (aba Consumo) | Mostra o consumo daquele dia por hora; **‹ Dias** ou `Esc` volta |
| `Esc` | Leva o foco ao botão vermelho **Sair**; de novo (ou `Tab`), volta às abas |
| `Enter` em **Sair** | Abre a confirmação de saída |
| `←` / `→` | Alterna entre **Sim** (verde) e **Não** (vermelho) na confirmação |
| `Enter` na confirmação | **Sim** sai; **Não** fecha a caixa |
| Saindo de um workspace não salvo | Pergunta se salva: **Sim** (salva e sai), **Não** (sai) ou **Não (não perguntar novamente)** (sai e não pergunta mais neste workspace). `Esc` desiste de sair |
| `Ctrl+C` | Sai direto, sem confirmação; com um trecho selecionado no Chat ou no Teams, copia o trecho (onde o `Ctrl+Shift+C` é do terminal, como no VS Code e no GNOME Terminal) |

### Aba Teams

Um time de bots que trabalha junto: Diretor, Analista, Segurança, Desenvolvedor, Tester, QA, Deployment, Versionador, Revisor e Docs, cada um com a sua função. À esquerda ficam o chat **Geral** e os bots; à direita, a conversa com o selecionado. No Geral, acima do input, aparece o que cada bot trabalhando faz agora (a ferramenta em uso ou o que espera de você), a tarefa e a fila. Todos os bots ficam online, mas só o Diretor recebe a mensagem do Geral: ele decide quem trabalha, com linhas `@Nome: tarefa` na resposta, e os bots que ele não chama ficam parados. A resposta de cada bot volta ao Geral e ao Diretor, que decide o próximo passo, sem limite de rodadas. Com `#Nome` na mensagem, ela vai só a esse bot. O to-do de cada tarefa fica em `docs/TODO.md` do projeto, e quando um bot espera uma permissão ou uma resposta sua, o Geral avisa. O provedor, a conta, o modelo, se o bot está ativo (os desativados não são chamados) e quantas instâncias dele podem trabalhar ao mesmo tempo ficam na página do **Agente** da aba Configurações, onde o time também pode ir para o chat principal. Uma pergunta de qualquer agente da instância, sem resposta e sem você digitar pelo tempo de **Analista responde** (página do Agente da Config: 1 a 30 min, padrão 5; **Nunca** desliga), é respondida pelo Analista (a contagem aparece acima dos tokens); permissões e perguntas que autorizam algo irreversível continuam esperando. Das ferramentas do ai-memory, o Diretor só tem as de consulta mais usadas, o Analista só consulta, o Docs consulta e escreve e os outros não têm nenhuma (os hooks, que gravam a memória, ficam em todos); o bloqueio por ferramenta vale no Claude.

### Aba Terminal

Ao lado da Teams: à esquerda a lista **Terminais** (`Terminal 1`, `Terminal 2`...) e à direita o selecionado. No `terra term`, o nome é só o número (`terra term read 1`). Cada um é o seu shell (`$SHELL`, ou `%COMSPEC%` no Windows), aberto no diretório do terra. O agente do chat também usa esses terminais pelo `terra term list|read|send`, **sem pedir confirmação**: o prompt dele só fala dos comandos quando há terminal aberto, e cada agente só alcança os terminais da própria janela (pelo hub). Um terminal cujo processo sai some da lista, e todos fecham junto com o terra.

### Aba Atualização

Aparece ao lado do Chat quando a última release do GitHub é mais nova que o terra. Mostra a versão nova e as notas das versões novas (`↑`/`↓` e `PgUp`/`PgDn` rolam); o `Enter` instala, pelo mesmo caminho do `terra upgrade`, fora da tela, e depois é só fechar e abrir o terra.

### Aba Consumo

Mostra o **route** (provedor e conta do chat, com o plano) e, para cada limite de uso da conta, uma barra com **quanto ainda resta** do limite (cheia quando nada foi usado; verde, amarela quando restam 30% ou menos e vermelha quando restam 10% ou menos) com quando ela zera:

```text
 Consumo
  Route           Claude · Default · eu@gmail.com · Pro

  Sessão (5 h)
  ██████████████████████████████████████░░  94% restantes
  Reseta 27-10-2026 14:10 · zera em 4h 52m

  Semana (todos os modelos)
  ██░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░░  4% restantes
  Reseta 27-10-2026 12:00 · zera em 2h 42m

  Crédito extra (mensal)
  ██████████████████████████████████████░░  96% restantes
  US$ 38,22 restantes de US$ 40,00 no mês
```

A barra do **Crédito extra** só aparece quando a conta tem o crédito extra ativo.

Ao lado das barras, com a mesma altura da seção dos limites (embaixo, em telas com menos de 100 colunas), fica o gráfico **Consumo por dia**: os tokens de cada um dos últimos 14 dias, com o de hoje em destaque, o maior valor e o resumo (`Hoje · média/dia · total`). Os botões **Sem cache** (verde, o padrão: entrada e saída) e **Com cache** (vermelho: soma a criação e a leitura de cache) trocam o que é somado, com um clique ou com `c`. **Clicar num dia** mostra as horas daquele dia (00 a 23), com o consumo do dia embaixo (total e o horário de pico); **‹ Dias** ou `Esc` volta aos dias. No Claude, ele soma os transcripts do Claude Code da conta (`projects/**/*.jsonl`, incluindo as conversas do terra), no fuso local; não depende do login.

Embaixo do gráfico (ou do Contexto, em telas estreitas) ficam os totais do mesmo período: **Tokens por modelo**, com o que a conta gastou em cada modelo, e **Tokens na workspace**, com o que foi gasto no diretório aberto (e nas pastas de dentro) por provedor e modelo, somando todas as contas de todos os provedores instalados. Cada seção lista o maior primeiro e termina com o total; os botões Sem cache e Com cache valem para elas também.

No Claude, os limites são os mesmos do `/usage` do Claude Code (sessão de 5 h, semana e a semana de cada modelo que o plano limita à parte, como o Fable), lidos do endpoint de uso com o token da conta escolhida nas Configurações. Não chama o modelo nem gasta tokens; precisa do `curl` no `PATH`.

### Extensões

Extensões são aplicações secundárias que melhoram o agente do chat. Hoje:

| Extensão | O que faz | Como entra no agente |
| --- | --- | --- |
| [RTK](https://github.com/rtk-ai/rtk) | Filtra e comprime a saída dos comandos antes de ela chegar ao agente (60-90% menos tokens) | Hook `PreToolUse` do Bash (`rtk hook claude`), que troca o comando pelo do RTK (ex.: `git status` → `rtk git status`); o agente também inicia pelo `rtk` (`rtk claude`) |
| [ai-memory](https://github.com/akitaonrails/ai-memory) | Memória de longo prazo entre sessões e agentes, num wiki versionado com git | Servidor MCP e hooks do ciclo de vida, os que o próprio `ai-memory install-mcp`/`install-hooks` imprime para o Claude Code; o agente inicia pelo `ai-memory run --no-autowire` (com `--fresh` numa conversa nova), que abre a sessão no workstream do projeto, um por provedor (`terra-<provedor>`) |
| [Graphify](https://github.com/Graphify-Labs/graphify) | Transforma o projeto num grafo de conhecimento que o agente consulta em vez de reler os arquivos | Hooks `PreToolUse` do Bash e do Grep (`graphify hook-guard search`) e do Read e do Glob (`graphify hook-guard read`), que lembram o agente de consultar o grafo quando o projeto tem um; o grafo é gerado com `/graphify .` no agente |

Cada extensão precisa estar instalada e no `PATH` (o instalador oferece instalar as três); o terra em si não muda a configuração do Claude: ele só passa as extensões ativas para o agente, em cada mensagem (e para a Interface original do provedor).

São ativadas, desativadas e instaladas na seção **Extensões** da aba Configurações.

### Aba Configurações

A seção **Geral** reúne as configurações do agente do chat, que são de cada workspace. `↑`/`↓` escolhem e `←`/`→` ou `Enter` trocam o valor; a mudança é salva e vale na hora.

As configurações ficam em `~/.terraforme/workspace/<nome do workspace>/config.json`. A pasta do workspace (com o `config.json` e o histórico `<nome do workspace>.sql`) é criada sozinha na primeira vez que o terra abre no diretório, como o `terra.sqlite`. O nome é o do workspace salvo para o diretório (`terra workspace --save`) ou, sem um, o nome da pasta; dois diretórios com o mesmo nome não dividem a pasta: o segundo vira `projeto-2`. O arquivo é lido ao iniciar; um workspace novo começa com o padrão do router (o provedor): modo **Do provedor**, modelo e esforço padrão e a conta **Default**.

```json
{
  "agent": {
    "start_mode": "accept_edits",
    "model": "sonnet",
    "account": ".claude-trabalho",
    "effort": "high",
    "interface": "terraforme",
    "context": { "display": "hidden", "auto_compact": false, "limit": 200000, "compact_at": 75 },
    "usage": { "display": "hidden" }
  }
}
```

| Configuração | Valores |
| --- | --- |
| Provedor | Qual agente o chat usa. `Enter` (ou um clique na linha) abre a **página do provedor**; `Esc` volta |
| Agente | Com quem o chat fala e os bots do Teams. `Enter` (ou um clique na linha) abre a **página do Agente**; `Esc` volta |
| Anti sabedoria | Na última linha: `true` mostra os atalhos da interface em amarelo; `false` (o padrão) mantém as cores |

Na página do provedor, à esquerda, ficam as contas de cada provedor com uma bola de status: **verde** (ok), **amarela** (precisa de login: as credenciais venceram sem como renovar, o `agy` não responde com o login, ou a última resposta do chat falhou por falta dele) ou **cinza** (desconectado: sem login ou com o provedor não instalado). No Claude, as contas são a Default (a do `claude`, que é a da `~/.claude`) e as encontradas em `~/.claude-*`, como Pessoal e Trabalho; no Antigravity, a Default é a do `agy` (`~/.gemini`) e as outras são as `~/.gemini-conta-N`. `Enter` (ou um clique) usa a conta no chat e, se ela não está verde, faz o login. **Adicionar nova conta** faz o login numa conta nova, como o `/new-login`; com `v`, adiciona várias: quando um login dá certo, o terra pergunta se há outra (`Enter` continua, `n` termina).

À direita (embaixo, em telas estreitas), as configurações do provedor em uso, que `→` ou `Shift+Tab` alcançam:

| Configuração | Valores |
| --- | --- |
| Provedor | O agente do chat e se está disponível |
| Modo inicial | Do provedor (o `defaultMode` do Claude), Agente, Yolo, Manual, Accept Edits ou Plan |
| Modelo | Padrão ou um modelo do provedor (Opus, Sonnet, Haiku), enviado com `--model` |
| Interface | **Agente Terraforme** (o chat e o input do terra, o padrão) ou **Original do provedor**: a aba Chat roda o `claude` interativo no workspace, dentro da tela do terra (abaixo da barra de abas, com o rodapé), aberto ao iniciar e com `Enter`, com a conta, o modelo, o esforço e o modo inicial das Configurações (o Yolo vira `bypassPermissions`). As teclas vão para o `claude` (inclusive `Tab`, `Esc` e `Ctrl+C`); `Ctrl+Q` (`Alt+Q` no VS Code) volta às abas e `Enter` na aba Chat volta ao terminal. Trocar a Interface não fecha o `claude` se já foi enviada alguma mensagem: a sessão reaparece ao voltar |

Na página do Agente, em cima:

| Configuração | Valores |
| --- | --- |
| Chat | **Default** (o agente do chat) ou **Teams**: a mensagem do chat principal vai ao Diretor (ou ao bot do `#Nome`), a resposta de cada bot aparece numa caixa com o nome dele e, à direita do histórico, o painel **Agentes** mostra quem está trabalhando, no quê, e a fila. Os comandos com `/` continuam do chat e os chats do `Alt+N` continuam com o agente. É a mesma conversa do Geral da aba Teams |
| Analista responde | Em quanto tempo o Analista responde uma pergunta parada: 1 a 30 min (padrão **5 min**) ou **Nunca** |

No meio, a seção **Sub agentes**:

| Configuração | Valores |
| --- | --- |
| Provedor | O provedor dos sub agentes (sem escolha, o do chat). Trocar de provedor limpa o modelo |
| Modelo | **Padrão** (o agente escolhe) ou um modelo do provedor dos sub agentes. Com o provedor do chat, `Enter` abre o menu do `/model` |

Embaixo, a seção **Teams** é uma tabela com um bot por linha. As setas andam pelos valores; `Enter` (ou um clique) abre a modificação, `←`/`→` trocam o valor e `Enter` ou `Esc` terminam. Na coluna **Ativo** não há modificação: um `Enter` (ou um clique) alterna entre Sim e Não e já salva:

| Coluna | Valores |
| --- | --- |
| Ativo | Se o bot trabalha; os desativados não são chamados |
| Provedor | **Default** (o do chat) ou um provedor |
| Conta | **Default** (a do chat ou, em outro provedor, a Default dele) ou uma conta do provedor |
| Modelo | O padrão do bot ou um modelo que o provedor informa (no Antigravity, cada nível de raciocínio é uma opção, e é preciso ter entrado na conta do `agy`) |
| Simultâneos | Quantas instâncias do bot podem trabalhar ao mesmo tempo, de 1 (o padrão) a 10. Com mais de uma, o Diretor pode dividir o trabalho em tarefas independentes, e cada uma roda numa conversa própria (`QA`, `QA 2`...); as que passam do limite esperam na fila. O Diretor é sempre um |

Abaixo de Teams, a seção **Execuções** edita o `[global]` do `~/.terraforme/orchestrator.toml`, que vale para os agentes despachados. `←`/`→` mudam o valor e `Enter` edita o número ou troca a escolha. Cada mudança é gravada na hora, mantendo os comentários do arquivo; com um número ou um arquivo inválido, o erro aparece na seção e nada muda.

| Configuração | Valores |
| --- | --- |
| Despachos | **Ativos** ou **Pausados** (nenhuma execução começa) |
| Modo de execução | **Demonstrativo** (visível nas abas) ou **Segundo plano** |
| Tempo limite | Em minutos, ou infinito |
| Aba da execução | Abre em primeiro ou em segundo plano |
| Simultâneas | Número maior que zero |
| Máximo de saltos | Número maior que zero |
| Máx. de palavras | Número maior que zero |

Dentro da seção Geral, separada por uma linha, fica a seção **Contexto**, da barra de contexto do chat:

| Configuração | Valores |
| --- | --- |
| Display | **Oculto** (o padrão) ou **Visível**: mostra ou esconde a barra de contexto |
| Auto compactação | **Não** (o padrão) ou **Sim**: ao fim de uma resposta que deixou o contexto no ponto de compactar, o terra limpa a conversa sozinho, sem resumir: a resposta continua na tela e a próxima mensagem começa uma conversa nova, sem o contexto da anterior (nunca depois de um `/compact`, com uma permissão pendente ou quando o próprio agente já compactou a conversa naquela resposta) |
| Limite de tokens | Um limite fixo, de 50K a 1M (padrão **200K**), ou **Do modelo** (o limite que o agente informa, ou 200K até ele informar). No `config.json`, `"limit"` aceita qualquer número de tokens, e `null` é o do modelo |
| Compactar em | O ponto de compactar, de 50% a 95% do limite de tokens (padrão **75%**), com os tokens que ele representa (ex.: `75% · 150K tokens`). A barra vai até ele: fica laranja na metade, vermelha a partir de 75% dele e mostra **Compacte a conversa** ao chegar nele |

Embaixo do Contexto, também separada por uma linha, fica a seção **Consumo**, da barra de consumo do chat:

| Configuração | Valores |
| --- | --- |
| Display | **Oculto** (o padrão) ou **Visível**: esconde ou mostra a barra de consumo (a sessão de 5 horas). Oculta, o terra não busca o consumo para ela |

À direita da seção Geral (embaixo, em telas com pouca largura), a seção **Extensões** lista as extensões no estilo da lista de modelos do `/model` (`1. RTK - descrição`), com `[x]` nas ativas nesta conta e `[*]` nas de usar sempre, 5 por página (`‹ Página 1/1 ›`). `Shift+Tab` leva o foco do Geral para as Extensões e de volta; nelas, `↑`/`↓` escolhem, `←`/`→` trocam de página e `Espaço` (ou `Enter`) passa a extensão de inativa para **ativa nesta conta**, **usar sempre** e inativa de novo. Embaixo da lista ficam a versão, se está ativa e o link da extensão em foco. Uma extensão que não está instalada aparece como **indisponível** (`(indisponível)` na lista e `indisponível (não instalada)` embaixo) e não pode ser ativada. As extensões são da conta do agente (o provedor e a conta em uso), valem em todos os workspaces e ficam no banco (`~/.terraforme/terra.sqlite`); as de usar sempre continuam ativas ao trocar de conta. Valem a partir da próxima mensagem. Na primeira vez de uma conta, ela começa com as que estavam em `extensions.enabled` no `config.json` do workspace (de antes da v0.8.28).

Embaixo das Extensões, a seção **Terraforme** mostra a **Versão**, a **Nova versão** (quando há uma, com a aba Atualização ou `terra upgrade`) e o **Executável**.

### Orquestrador e Execuções

O **daemon orquestrador** (o hub) é um processo só por usuário que o primeiro `terra cli` inicia e que fecha sozinho quando o último fecha. O `terra status` mostra os terminais do terra abertos na máquina, separados por workspace. As opções dos agentes despachados (o `[global]` do `~/.terraforme/orchestrator.toml`) ficam na seção **Execuções** da página do **Agente**, na aba Configurações. Os agentes, as regras de roteamento e os modelos se editam à mão no arquivo. O protocolo e o ciclo de vida estão em [`docs/infra/orquestrador.md`](docs/infra/orquestrador.md).

### Navegação no `terra workspace`

| Tecla | Ação |
| --- | --- |
| `↑` / `k` | Sobe |
| `↓` / `j` | Desce |
| `Home` / `g` | Primeiro item |
| `End` / `G` | Último item |
| `Enter` | Abre o workspace ou executa "...Mostrar mais" |
| `q` / `Esc` / `Ctrl+C` | Sai sem trocar de diretório |

Cada seção mostra 5 itens. "...Mostrar mais" carrega mais 5 e some quando a lista acaba. Workspaces cujo diretório não existe mais aparecem esmaecidos e não podem ser abertos.

### Regras de nome ao salvar

- O nome padrão é o nome da pasta. Na raiz do disco, o nome é `root`.
- Se o nome já existir para outro diretório, ganha um sufixo: `projeto-2`, `projeto-3`...
- Com `--name`, um nome repetido gera erro (código de saída 1). Espaços nas pontas são removidos, e o nome não pode ficar vazio.
- Um diretório já salvo não é salvo de novo. O comando mostra "Este path já está salvo como [nome]".

## Chat com o Claude

A aba Chat do `terra cli` usa o [Claude CLI](https://claude.com/claude-code) por baixo, então é preciso ter o `claude` instalado, no `PATH` e com login feito. Sem ele, o status fica **Desconectado**.

Cada mensagem roda `claude -p` (entrada e saída em `stream-json`) no diretório onde o `terra cli` foi aberto. As seguintes continuam a mesma sessão com `--resume`. O badge de permissão define o `--permission-mode`:

| Badge | `--permission-mode` |
| --- | --- |
| Agente | `auto` |
| Yolo | `manual`, e o terra aprova automaticamente cada pedido de permissão do agente |
| Manual | `manual` |
| Accept Edits | `acceptEdits` |
| Plan Mode | `plan` |

Para gastar menos tokens, o chat não carrega o ambiente do seu Claude Code: servidores MCP, skills e hooks ficam de fora (`--strict-mcp-config`, `--disable-slash-commands` e `disableAllHooks`). As ferramentas embutidas (Bash, Read, Edit, Write, Grep, WebFetch...) continuam disponíveis.

As extensões ativas (aba Configurações) são a exceção: os servidores MCP delas entram com `--mcp-config` (continuam só eles, pelo `--strict-mcp-config`) e os hooks delas, no `--settings`. Com uma extensão de hooks ativa, o `disableAllHooks` sai (ele desliga até os hooks do `--settings`), então os hooks do seu Claude Code também rodam.

O modo fica sincronizado com o agente, menos o Yolo, que é só do terra: nele o agente pede permissão e o terra aceita tudo. O `terra cli` começa no `permissions.defaultMode` configurado no Claude (settings local, do projeto ou do usuário), e a cada resposta confere o modo em que o agente diz estar; se for outro, o terminal passa a mostrar o modo real. Trocar com `Shift+Tab` durante uma resposta mostra `Modo: atual → próximo`, e o novo modo vale a partir da próxima mensagem. Com o agente ativo, o badge de modo fica sempre visível.

Fora do Yolo, quando o agente pede permissão para uma ferramenta, aparece acima do input uma caixa **Permissão** com a ferramenta e o que ela vai fazer (ex.: `Bash` e o comando), com os botões **Permitir** e **Negar**: `←`/`→` escolhem e `Enter` confirma; `s` permite direto, e `n` ou `Esc` negam. Enquanto a caixa está aberta, ela fica com as teclas (menos o `Tab`, que continua trocando de aba) e a atividade mostra `Aguardando permissão para Bash...`. Pedidos que chegam juntos entram numa fila e aparecem um de cada vez. Cada resposta fica no histórico (`Permitido: Bash (ls).` ou `Negado: ...`), e interromper a resposta descarta os pedidos abertos. Os pedidos chegam pelo `--permission-prompt-tool stdio`.

No modo **Agente** (`auto`), quem decide é o classificador do próprio Claude, que não pergunta: quando ele bloqueia uma ferramenta, o agente segue sem ela. O terra mostra cada bloqueio na mesma caixa, com o título **Bloqueado pelo modo Agente** e o motivo, e ela continua aberta depois do fim da resposta. Com **Permitir**, quando todos os pedidos estiverem respondidos, o terra manda uma mensagem nova na mesma sessão pedindo ao agente para fazer o que foi bloqueado, com só aquela chamada liberada no `--allowedTools`: o comando exato no `Bash`, o arquivo nas ferramentas de arquivo e o domínio no `WebFetch` (nas outras, a ferramenta). O histórico mostra `Fazendo o que foi permitido...`. Ferramentas negadas por uma regra `deny` dos settings continuam negadas, sem caixa.

## Como o `terra` troca de diretório

Um processo não consegue mudar o diretório do shell que o chamou. Por isso `terra` é uma função de shell:

1. cria um arquivo temporário e chama `terra <args> --cwd-file <arquivo>`;
2. ao escolher um workspace, o binário grava o path nesse arquivo e encerra;
3. a função lê o arquivo e, se o diretório existir, faz `cd`. Depois apaga o arquivo.

Rodando o binário direto (`command terra workspace`), o path escolhido é impresso no terminal.

## Dados

Tudo fica em `~/.terraforme/terra.sqlite`, criado na primeira execução.

- `recents`: `id`, `path` (único), `last_used_at` (epoch em ms)
- `workspaces`: `id`, `name` (único), `path` (único), `created_at` (epoch em ms)
- `settings`: as configurações globais de antes da 0.4.12; desde a 0.4.14 não são mais usadas

As configurações de cada workspace ficam em `~/.terraforme/workspace/<nome>/config.json` e as da máquina (as do orquestrador), em `~/.terraforme/config.json` (veja a aba Configurações).

Os paths são canonicalizados antes de serem salvos: ficam absolutos, sem `..` e sem barra no final. No Windows, a comparação de paths não diferencia maiúsculas de minúsculas.

## Desenvolvimento

```bash
cargo check              # só valida tipos e borrow checker: o mais rápido enquanto edita
cargo run -- workspace   # roda sem instalar
cargo test               # testes da camada de banco
cargo build --timings    # relatório de quanto cada crate demora, em target/cargo-timings/
```

Para reaproveitar as dependências já compiladas entre projetos e depois de um `cargo clean`, instale o [sccache](https://github.com/mozilla/sccache) e defina a variável de ambiente `RUSTC_WRAPPER=sccache`.

O código é organizado por funcionalidade: cada módulo tem uma responsabilidade, os testes de unidade ficam junto do código (`#[cfg(test)]`), e módulos com muitos testes os separam num `tests.rs` próprio.

```
src/
├── main.rs, cli.rs, db.rs, theme.rs
├── upgrade.rs            # terra upgrade: roda o instalador do GitHub ou do repositório
├── settings.rs           # configurações da aba Configurações, salvas no banco
├── files.rs              # índice dos arquivos do diretório, atualizado em tempo real
├── hub.rs                # daemon orquestrador: um por usuário, acompanha os terras abertos
│   ├── endpoint.rs       # socket/pipe, hub.lock e hub.log
│   ├── daemon.rs         # o processo do hub (terra __hub)
│   ├── client.rs         # Reporter (a instância), Monitor (a aba) e snapshot (terra status)
│   ├── daemon/mail.rs    # mensagens entre agentes: nomes, send, deliver e ack
│   ├── daemon/dispatch.rs # despachante: filas, execuções do claude, orçamento e escalonamento
│   ├── protocol.rs       # mensagens NDJSON
│   └── view.rs           # a lista por workspace, para a tela
├── orchestrator.rs       # orquestrador de agentes: o orchestrator.toml, as mensagens e as execuções
│   ├── config.rs         # o orchestrator.toml
│   ├── note.rs           # a nota de handoff
│   ├── message.rs        # a mensagem e as regras dela
│   ├── run.rs            # a execução despachada: registro, comando, prompt e resultado
│   └── send.rs           # terra send e terra handoff new
├── extension.rs          # extensões do agente (Strategy + Registry)
│   ├── contract.rs       # Extension (a estratégia), Contribution e Report
│   ├── registry.rs       # Registry: as extensões e o que as ativas acrescentam
│   └── extensions.rs     # registro das extensões conhecidas
│       ├── rtk.rs        # RTK: hook do Bash e o rtk gain
│       ├── ai_memory.rs  # ai-memory: MCP, hooks e o ai-memory status
│       └── graphify.rs   # Graphify: hooks de busca e leitura e o graphify-out
├── platform.rs           # integração com o sistema
│   ├── clipboard.rs      # área de transferência (wl-copy, xclip, xsel ou OSC 52)
│   └── keyboard.rs       # Caps Lock (LED no Linux, API no Windows)
├── engine.rs             # busca e guarda dados, sem desenhar nada
│   ├── agent.rs          # o agente por trás do chat (só o contrato)
│   │   ├── adapter.rs    # ChatAdapter, Session e Request: o contrato
│   │   ├── mode.rs       # PermissionMode
│   │   └── adapters.rs   # registro dos provedores (routes)
│   │       └── claude.rs, antigravity.rs, opencode.rs  # o CLI de cada provedor no contrato
│   ├── auth/             # contas, login e token: login.rs (contrato), claude_*.rs, agy_login.rs
│   ├── cli/              # o que o CLI de cada provedor escreve: message.rs (evento comum), <provedor>_message.rs
│   └── usage/            # limites da conta e tokens por dia de cada provedor
└── cli/                  # os comandos e as abas
    ├── chat/
    │   ├── chat.rs       # aba Chat: liga o adapter, histórico, input e badges
    │   ├── chat_input.rs # caixa de input: edição, cursor, seleção, Insert
    │   ├── input/        # comandos com /, menções com @, padrões e status
    │   ├── history.rs    # histórico: quebra de linha, rolagem, seleção
    │   ├── history/      # markdown, código e diagramas
    │   ├── slash.rs      # comandos de /, login, limpeza e compactação
    │   ├── model.rs      # catálogo, menu do /model e rótulos
    │   ├── model_menu.rs # interface do /model: modelo e esforço
    │   ├── turn.rs       # envio, permissões, eventos do agente e auto compactação
    │   ├── permission.rs # pedidos de permissão do agente: Permitir ou Negar
    │   ├── draw.rs       # histórico, painel de entrada, badges e barras
    │   └── tests.rs      # testes do Chat (com um adapter de mentira)
    ├── config/           # aba Configurações: config.rs (as seções) e providers.rs (a página do provedor)
    ├── teams/teams.rs    # aba Teams: bots e chat Geral
    ├── usage/            # `terra usage` e aba Consumo
    ├── app/
    │   ├── app.rs        # tela principal: abas, Sair e confirmação
    │   ├── screen.rs     # loop da tela principal e do terminal
    │   ├── keys.rs       # teclado, colagem e mouse
    │   ├── draw.rs       # barras, conteúdo da aba e caixas de confirmação
    │   ├── hub_sync.rs   # o que este terra conta ao hub e recebe dele
    │   ├── settings.rs   # extensões, valores da Config e modelo padrão
    │   ├── provider.rs   # login, interface original, atualização e terminal
    │   ├── auto_answer.rs # o Analista responde às perguntas paradas
    │   └── tests.rs
    ├── workspace/        # navegador de workspaces
    ├── terminal/         # aba Terminal: term.rs (um terminal) e terminals.rs (a aba)
    ├── update/           # aba Atualização: aviso de versão nova
    ├── login/            # o /login no terminal normal
    └── widgets/          # badge.rs e popup.rs
```

| Módulo | Responsabilidade |
| --- | --- |
| `src/cli.rs` | Argumentos (clap) e execução dos comandos |
| `src/hub/` | Daemon orquestrador: endpoint, processo do hub, clientes e protocolo (veja `docs/infra/orquestrador.md`) |
| `src/upgrade.rs` | `terra upgrade`: roda o instalador do GitHub ou, com `--repo`, o do repositório |
| `src/db.rs` | SQLite, canonicalização de paths e regras de nome |
| `src/engine/agent/` | Agente do chat: eventos e integração com o Claude CLI |
| `src/extension/` | Extensões do agente: o contrato (Strategy), o Registry e as extensões |
| `src/platform/` | Área de transferência e estado do teclado |
| `src/cli/chat/`, `src/cli/config/`, `src/cli/teams/` | As abas Chat (com a caixa de texto e o histórico), Configurações e Teams |
| `src/cli/usage/` | O `terra usage` e a aba Consumo, com uma fachada por provedor em `facade/` |
| `src/engine/auth/` | Contas, login e token de cada provedor |
| `src/engine/cli/` | Traduz o que o CLI de cada provedor escreve para os eventos do chat |
| `src/engine/usage/` | Busca o consumo de cada provedor: limites da conta e tokens por dia |
| `src/cli/app/` | A tela principal: abas, teclado e mouse, desenho e o loop do terminal |
| `src/cli/orchestrator/`, `terminal/`, `update/`, `workspace/`, `login/`, `widgets/` | As outras telas e os widgets comuns |
| `src/theme.rs` | Cores do Catppuccin; troque `FLAVOR` para mudar de variante |

### Adicionar um provedor (route) ao chat

O chat usa o padrão **Adapter**: ele só conhece o trait `ChatAdapter` (`src/engine/agent/adapter.rs`), e cada provedor o implementa traduzindo o seu protocolo. Para adicionar um:

1. Crie `src/engine/agent/adapters/<provedor>.rs` com uma struct que implemente `ChatAdapter`:
   - `name()`: o nome no botão do título (ex.: `"Claude"`);
   - `is_available()`: se o provedor está instalado ou configurado (sem ele, o chat fica Desconectado com o `unavailable_hint()`);
   - `start(Request)`: começa uma resposta e devolve uma `Session`, cujo `poll()` entrega os `AgentEvent`s até `Done` ou `Failed`. No `PermissionMode::Yolo`, aprove tudo o que o agente pedir; nos outros modos, mande cada pedido de permissão como `AgentEvent::PermissionRequest` e aplique a resposta que o chat der em `Session::respond`;
   - opcionais: `configured_mode()` (modo inicial vindo da configuração do provedor), `model_label()` (nome amigável do modelo), `login_strategy()` (contas e login: uma `LoginStrategy`, de `src/engine/auth/login.rs`, com as contas, o comando do `/login` e o do `/new-login`, que a página do provedor também usa, com o `status()` de cada conta).
2. Declare o módulo e inclua-o na lista de `all()` em `src/engine/agent/adapters.rs`.
3. Para ele aparecer na aba Consumo, busque os dados em `src/engine/usage/`, crie a fachada `src/cli/usage/facade/<provedor>_usage.rs` e inclua-a em `load_usage()` e `load_daily()` de `src/cli/usage/facade.rs`.

Nada mais na interface muda: o histórico, os modos e a sincronia do modo funcionam com qualquer adapter. O `src/cli/chat/tests.rs` tem um `FakeAdapter` que serve de exemplo mínimo.
| `install.sh` / `install.ps1` | Instalação direto do GitHub (`curl ... \| bash` e `irm ... \| iex`); o `terra upgrade` roda os mesmos. Rodado de um clone, o `install.ps1` chama o `install-win.sh` dele |
| `install-powershell.ps1` | Põe o `terra` no `PATH` do usuário e nos perfis do PowerShell (chamado pelo `install-win.sh`) |
| `.github/workflows/release.yml` | Compila o `terra` para Linux e Windows a cada tag e anexa os binários à release |
| `install-ui.sh` | Interface dos instaladores (banner, progresso e confirmação) |
