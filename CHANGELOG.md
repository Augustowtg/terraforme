# Changelog

Todas as mudanças relevantes do terraforme-cli. O formato segue o
[Keep a Changelog](https://keepachangelog.com/pt-BR/1.1.0/) e o projeto usa
[Versionamento Semântico](https://semver.org/lang/pt-BR/).

## [0.14.122] - 2027-01-01

### Adicionado

- **Anti sabedoria**, na última linha da seção Geral das Configurações: com `true`, os atalhos mostrados na interface (rodapés, menus, abas e popups) ficam em amarelo, na hora. O padrão é `false` (#306).

## [0.14.121] - 2027-01-01

### Adicionado

- `Shift+1, 2, 3...` e `Shift+←`/`→` trocam de aba. Escrevendo, `Shift+número` digita o símbolo e, com texto no input, `Shift+←`/`→` seleciona (#304).
- `Ctrl+0` abre o chat Principal e `Ctrl+1, 2, 3...`, os outros (#304).
- `Alt+1, 2, 3...` escolhe o bot na aba Teams (`Alt+0` é o Geral) e o terminal na aba Terminal (#304).

### Alterado

- `Ctrl+←`/`→` troca de chat na aba Chat, no lugar do `Alt+←`/`→` (#304).
- O rodapé do Chat, do Teams e do Terminal só mostra as teclas que fazem algo naquele momento: com o input vazio, por exemplo, enviar e pular linha não aparecem (#304).
- Os chats do `Alt+N` são numerados a partir do **Chat 1**, o mesmo número do `Ctrl`, e renumerados quando um fecha (#304).

## [0.14.120] - 2027-01-01

### Removido

- A aba **Orquestrador**. O atalho `p` (pausar os despachos) deixou de existir; os terminais abertos continuam no `terra status` e os custos de hoje, só na API (`/api/usage`) (#302).

### Alterado

- As opções da aba foram para a seção **Execuções** da página do **Agente** (Configurações), abaixo de Teams: Despachos, Modo de execução, Tempo limite, Aba da execução, Simultâneas, Máximo de saltos e Máx. de palavras. `←`/`→` mudam o valor, `Enter` edita o número ou troca a escolha, e cada mudança é gravada no `orchestrator.toml` mantendo os comentários (#302).

## [0.14.119] - 2027-01-01

### Alterado

- A seção **Sub agentes** (Provedor e Modelo) saiu da Geral das Configurações e agora fica na página do **Agente**, entre Agente e Teams (#300).
- Na tabela **Teams**, um `Enter` (ou um clique) na coluna **Ativo** alterna entre Sim e Não e já salva, sem abrir a modificação (#300).

## [0.14.118] - 2027-01-01

### Adicionado

- Nas Configurações, o **Agente**, embaixo do Provedor, abre uma página (`Enter` ou clique; `Esc` volta) com os bots do Teams numa tabela: Ativo, Provedor, Conta, Modelo e Simultâneos lado a lado. `Enter` abre a modificação e `←`/`→` trocam o valor (#298).
- Cada bot do Teams pode usar a sua **Conta** do provedor (#298).
- **Simultâneos**: quantas instâncias de um bot podem trabalhar ao mesmo tempo (padrão 1). As tarefas que passam do limite esperam na fila (#298).
- **Chat** na página do Agente: Default ou Teams. Com o Teams, a mensagem do chat principal vai ao time, cada bot responde na caixa dele e, à direita do histórico, o painel **Agentes** mostra quem está trabalhando (#298).

### Alterado

- A seção **Agente** das Configurações agora se chama **Geral**; a seção Teams e o Analista responde foram para a página do Agente (#298).

## [0.14.117] - 2027-01-01

### Corrigido

- Quando o login do Antigravity (`agy`) falha, o motivo fica na tela até o `Enter`. Antes ele sumia na hora, com o link que o Google manda para verificar a conta, e não dava para adicionar a conta (#296).

## [0.14.116] - 2027-01-01

### Adicionado

- Nas Configurações, o **Provedor** abre uma página (`Enter` ou clique; `Esc` volta). À esquerda ficam as contas de cada provedor, com o status (verde ok, amarelo precisa de login, cinza desconectado) e **Adicionar nova conta**; à direita, o Provedor, o Modo inicial, o Modelo e a Interface (#294).

### Alterado

- A Conta, a Nova conta, as Várias contas, o Modo inicial, o Modelo e a Interface saíram da lista das Configurações e estão na página do Provedor; várias contas agora é o `v` em **Adicionar nova conta** (#294).

### Removido

- A aba **Docs** e a opção **Aba Docs** das Configurações. A pasta `docs/`, o site da documentação e o bot Docs do Teams continuam (#294).
- A aba **Extensões** e os relatórios das extensões. Ativar, desativar e instalar extensões continua nas Configurações (#294).

## [0.14.115] - 2027-01-01

### Alterado

- O binário publicado é compilado com LTO, uma unidade de geração de código e sem símbolos: fica uns 5% menor. Quem instala compilando do código espera mais pelo build (#292).
- O build de desenvolvimento guarda só arquivo e linha como informação de depuração e compila mais rápido (#292).

## [0.14.114] - 2027-01-01

### Alterado

- Fim da migração para a nova estrutura de pastas, sem mudança para quem usa: as telas que restavam em `src/tui` foram para `src/cli`, uma pasta por tela, e o contrato e os adapters dos provedores foram de `src/agent` para `src/engine/agent` (#290).

## [0.14.113] - 2027-01-01

### Alterado

- O chat, a Config, o Teams, o login e as mensagens dos provedores foram para a nova estrutura de pastas, sem mudança para quem usa: `src/cli/chat` (com a caixa de texto e o histórico), `src/cli/config`, `src/cli/teams`, `src/engine/auth` e `src/engine/cli` (#286).

## [0.14.112] - 2027-01-01

### Corrigido

- O agente volta a iniciar quando dois projetos do ai-memory atendem pelo nome da pasta (`project 'x' is ambiguous in workspace`): o terraforme escolhe sozinho o de nome completo (ex.: `dono-x`), sem mexer nos dois projetos (#285).

## [0.14.111] - 2027-01-01

### Alterado

- O código do consumo foi para a nova estrutura de pastas, sem mudança para quem usa: `src/engine/usage` busca os dados de cada provedor, `src/cli/usage/facade` tem uma fachada por provedor, e `src/cli/usage` tem o `terra usage` e a aba Consumo. `load_usage` e `load_daily` saíram do `ChatAdapter` (#284).

## [0.14.110] - 2026-12-30

### Adicionado

- O Antigravity (`agy`) aceita mais de uma conta: o `/new-login` e, na Config, a **Conta**, a **Nova conta** e as **Várias contas** agora valem para ele. Cada conta nova fica numa pasta `~/.gemini-conta-N`, com o token, as conversas e as configurações dela; a Default continua a do `agy`, no chaveiro do sistema. O chat, a interface original, os modelos e o consumo usam a conta escolhida (#282).

### Corrigido

- O `/login` com o Antigravity ficava parado, sem mostrar nada: o terra abria a interface do `agy` sem um terminal. Agora roda o `agy login` no terminal normal, e o `Ctrl+C` cancela só o login, sem fechar o terra. Precisa de um `agy` com o comando `login`: atualize com `agy update` (#282).
- Depois de um erro de autenticação, o chat não sugeria o `/login`, e com o OpenCode o `/login` não explicava como entrar (#282).

### Alterado

- O login de contas virou uma estratégia por provedor (`LoginStrategy`), que o `/login`, o `/new-login` e a Config usam (#282).

## [0.14.109] - 2026-12-28

### Adicionado

- Config, seção Agente: a opção **Várias contas**, abaixo de **Nova conta**, adiciona mais de uma conta por vez. O `Enter` faz o login numa conta nova e, quando ele dá certo, pergunta se há outra: `Enter` continua, `n` termina. Um login cancelado ou com erro encerra, e as contas já adicionadas ficam (#280).

## [0.14.108] - 2026-12-28

### Corrigido

- Config, seção Sub agentes: com o Antigravity (`agy`) como provedor dos sub agentes e outro no chat, o campo **Modelo** só oferecia "Padrão". Agora lista os modelos do `agy models`, com cada nível de raciocínio como uma opção, lidos em segundo plano como na seção Teams; o campo avisa enquanto a lista carrega ou quando não deu para lê-la. Vale também para o OpenCode (#278).

## [0.14.107] - 2026-12-28

### Adicionado

- Config, seção Teams: um bot com o Antigravity (`agy`) agora escolhe o modelo. O campo **Modelo** só oferecia "Padrão"; agora lista os modelos do `agy models`, com cada nível de raciocínio (ex.: Low, Medium, High) como uma opção. A lista é lida em segundo plano, e o campo avisa enquanto ela carrega ou quando não deu para lê-la (ex.: sem login no `agy`). Vale também para os outros provedores diferentes do provedor do chat, como o OpenCode (#276).

## [0.14.106] - 2026-12-28

### Corrigido

- Modelos novos (ex.: o Opus 5.6) não apareciam num terra já aberto: a lista de modelos do agente era lida uma vez, ao abrir. Agora o `/model` e a aba Config a releem em segundo plano ao abrir, com a lista atual na tela enquanto a nova não chega e sem mudar o modelo em foco (#274).

## [0.14.105] - 2026-12-26

### Corrigido

- O terra se atualiza sozinho: ao abrir com uma release mais nova publicada, ele instala a versão nova em segundo plano, sem precisar ir à aba Atualização e apertar Enter. A aba mostra o andamento e o resultado; depois, é só fechar e abrir o terra. Se a instalação falha, o `Enter` na aba tenta de novo (#272).

## [0.14.103] - 2026-12-24

### Adicionado

- Site de documentação no GitHub Pages (<https://augustowtg.github.io/terraforme/>), com visual retrô inspirado no Windows 98: área de trabalho com atalhos, janelas que arrastam, minimizam e maximizam, barra de tarefas e menu Iniciar. Cada documento (Leia-me, Novidades e os de `docs/`) abre numa janela com o sumário dos títulos à esquerda e botão de copiar nos blocos de código; a janela "Instalar o terra" traz os comandos de instalação. O conteúdo é o README, o CHANGELOG e os `.md` de `docs/` da `main`, publicados pelo workflow `pages.yml` a cada push (#268).

## [0.14.102] - 2026-12-22

### Adicionado

- Atalhos conforme o ambiente em que o terra foi aberto. O terra lê se está no terminal do VS Code (`TERM_PROGRAM=vscode`), no Windows ou no Linux, aceita ali uma tecla que chega e a barra de ajuda mostra essa tecla (#266):
  - Windows: o `Alt+Enter` liga a tela cheia do Windows Terminal; a ajuda do input mostra o `Shift+Enter` para pular linha.
  - VS Code: o `Ctrl+Q` é do editor; o `Alt+Q` sai do terminal (aba Terminal e a Interface "Original do provedor") e volta às abas. O `Ctrl+F`/`Ctrl+Shift+F` abrem a busca do VS Code; na aba Docs o `Alt+F`/`Alt+Shift+F` procuram pelo nome e pelo texto.
  - VS Code e Linux: o `Ctrl+Shift+C` é do terminal; o `Ctrl+C` com um trecho selecionado já copiava no Chat e na Docs e agora copia também no Teams, em vez de fechar o terra.

## [0.14.101] - 2026-12-17

### Corrigido

- Chat e bots do Teams com o OpenCode: a conversa nova não ficava ligada à sessão do ai-memory. O terra iniciava o `opencode run` sem `-s`, e o OpenCode 2, que roda no serviço em segundo plano, não informa o id ao `ai-memory run`: o run ficava sem `native_session_id` e o chat (`ses_...`) sem vínculo com o workstream (`terra-opencode-<bot>`). Agora a conversa nova já sai com um id gerado pelo terra no formato do OpenCode (`-s ses_...`, que o OpenCode cria), sem o `--fresh`, que o `ai-memory run` recusa junto com o `-s` (#258).
- Extensões: o Ponytail não chegava ao OpenCode. O terra só instalava o plugin do Claude Code, que o OpenCode não lê, e mostrava a extensão como instalada. Agora o "c instala" também roda `opencode plugin add @dietrichgebert/ponytail` quando o `opencode` está no PATH (e o comando do Claude só quando o `claude` existe), e a extensão aparece como faltando enquanto o `~/.config/opencode/opencode.json` não tiver o plugin (#260).
- Chat com o OpenCode: numa pasta sem projeto do ai-memory gravado, a mensagem falhava com "O ai-memory não sabe qual projeto usar nesta pasta", mesmo com uma opção só. O `create` do workstream rodava o `ai-memory run` com `--executable hostname.exe`, e o ai-memory 3.5 lê a versão do executável do OpenCode antes de escolher o projeto: o `create` falhava com `could not determine the OpenCode major`, sem o `project name is ambiguous`, e o terra nunca escolhia o projeto (#251, #254). Agora o `create` roda o próprio agente com `--version`, que sai na hora.

## [0.14.100] - 2026-12-17

### Corrigido

- Windows: o login do Claude não cai mais com vários `claude` abertos pelo terra. Cada `claude` (chat, catálogo, bots do Teams, hub) renovava o próprio token quando faltavam 5 min, e a trava do terra só agia com 1 min. No Windows, gravar o token novo falha enquanto outro processo está com o `.credentials.json` aberto: o servidor já tinha trocado o refresh token, o novo se perdia e vinha "OAuth session expired and could not be refreshed". Agora só o terra renova o token, quando falta menos de 1 h, uma vez por conta, sob a trava dele e a do próprio Claude (`.oauth_refresh.lock`). A gravação tenta de novo se o Windows recusar a troca do arquivo. Os `claude` por turno recebem o token por `CLAUDE_CODE_OAUTH_TOKEN` e não renovam nem gravam as credenciais. Se a renovação do terra falhar (ex.: HTTP 429), ele não chama o endpoint de novo por 10 min, e perto de vencer fica o `claude auth status` de antes (#256).

## [0.14.98] - 2026-12-16

### Corrigido

- Chat: numa pasta sem projeto do ai-memory gravado e com várias opções de projeto, o terra escolhia a primeira da lista como se fosse a única, porque o ai-memory lista as opções numa linha só. Agora ele escolhe a que tem o nome da pasta aberta (ex.: `projetor` em `C:\...\projetor`). Quando nenhuma tem esse nome, o Chat mostra as opções e o comando que grava a escolha, no lugar do erro cru `project name is ambiguous` (#253).

## [0.14.97] - 2026-12-16

### Corrigido

- Chat e Teams com o OpenCode 2: toda conversa nova falhava com `Missing value for flag --title. Expected: string`, porque o terra passava o `--title` sem valor. Agora o título é a primeira linha da mensagem (até 50 caracteres) no chat e o nome do agente no Teams (#242).

## [0.14.96] - 2026-12-16

### Corrigido

- Chat: numa pasta que ainda não tinha projeto do ai-memory gravado, o agente não iniciava e aparecia `project name is ambiguous; rerun with --project-id <id>`, mesmo com uma opção só (o `ai-memory run` sem terminal não escolhe o projeto). Agora, com uma opção só, o terra a escolhe (`--project-id`) e o agente inicia; o ai-memory grava a escolha para a pasta. Com várias, o erro continua listando as opções (#249).

## [0.14.95] - 2026-12-16

### Corrigido

- Chat: com o ai-memory, cada mensagem travava a tela por ~0,7 s no Windows antes de enviar, porque o terra criava o workstream do agente de novo a cada envio. Agora ele é criado só na primeira mensagem de cada execução do terra (#246).

## [0.14.94] - 2026-12-16

### Corrigido

- Windows: colar (`Ctrl+V`) um texto com quebra de linha enviava cada linha como uma mensagem separada. Com a interface original do provedor ou um terminal da aba Terminal em foco, as teclas da colagem iam uma a uma ao processo, e cada Enter enviava; e uma quebra de linha que chegava como `Ctrl+J` ou um caractere do AltGr (`Ctrl+Alt`) quebrava a colagem. Agora o texto colado entra inteiro, sem enviar, também no terminal do provedor (#245).

## [0.14.93] - 2026-12-14

### Adicionado

- Chat, Teams e Docs: os blocos ```` ```mermaid ```` de fluxograma (`graph`/`flowchart`) viram um diagrama desenhado no terminal. Os nós aparecem como caixas coloridas pela forma (retângulo, arredondada, decisão), as ligações como linhas com seta e texto (sólidas, pontilhadas ou grossas) e os laços ficam listados embaixo. Os outros tipos de diagrama continuam aparecendo como código (#243).

## [0.14.92] - 2026-12-08

### Adicionado

- App Android (terra-remote): um menu ao lado do nome da instância abre Chat, Terminal, Teams, Docs e Configurações. O Teams mostra os bots, os subagentes e as execuções com o estado e a cor; o Terminal mostra a saída de cada terminal; o Docs abre os arquivos do `docs/` (#240).
- `terra remote`: rotas novas só de leitura `/api/teams`, `/api/terminals/<instância>[/<nome>]` e `/api/docs/<instância>[/<arquivo>]`. Elas não enviam teclas aos terminais e não leem fora do `docs/` (#240).

## [0.14.91] - 2026-12-08

### Corrigido

- Teams: as execuções concluídas continuam na lista quando o terra abre de novo, então o terminal de um subagente volta a abrir (#238).
- Teams: clicar numa linha da barra lateral seleciona o bot ou a execução, como `Alt+↑/↓`; antes o clique não fazia nada (#238).

## [0.14.90] - 2026-12-07

### Corrigido

- Windows: com o `claude` instalado pelo npm (`claude.cmd`), o prompt de sistema vai numa linha só. Antes o `cmd /C` cortava o prompt na primeira quebra de linha, e os bots do Teams e o chat recebiam só o começo do papel (#236).
- Windows: abrir uma url com `Ctrl+clique` não passa mais pelo `cmd`, que lia `&`, `|` e `^` da url como comando e abria a url cortada. Um caminho com esses caracteres abre pelo sistema em vez do VS Code (#236).
- Windows: um caminho absoluto como `C:\dir\arquivo.rs:12` abre na linha 12; antes ele era cortado no `:` da letra do disco (#236).

## [0.14.89] - 2026-12-07

### Corrigido

- O Analista responde as perguntas paradas de todos os chats e bots, cada uma com o seu tempo (o de **Analista responde** na Config) e a sua decisão em paralelo; antes ele decidia uma por vez e deixava de fora as perguntas do próprio Analista no Teams. A nota da resposta não diz mais "após 5 min" quando o tempo configurado é outro (#234).

## [0.14.88] - 2026-12-07

### Adicionado

- Teams: os agentes despachados rodam também no OpenCode (`provedor = "opencode"` no `orchestrator.toml`, ou o OpenCode como provedor dos sub agentes na Config), inclusive com modelos locais, como os do LM Studio (`modelo = "lmstudio/qwen/qwen3-4b-2507"`). A execução roda `opencode run --auto`, e o uso, o erro e a resposta saem da saída JSON dele (#232).

## [0.14.87] - 2026-12-07

### Adicionado

- Config, seção Teams: **Analista responde** define em quanto tempo o Analista responde por você uma pergunta parada. As opções vão de 1 a 30 min (padrão 5), e **Nunca** desliga a resposta automática (#230).

## [0.14.86] - 2026-12-07

### Adicionado

- O agente abre terminais na aba Terminal com `terra term open`, que mostra o nome do terminal novo. Ele abre na pasta do workspace sem tirar as teclas do terminal em que o usuário digita, e o prompt do agente fala do `terra term` mesmo sem terminal aberto (#228).

### Corrigido

- Aba Terminal: com o terminal fora de foco (depois do `Ctrl+Q`), digitar uma letra entra nele. Assim, o `Tab` seguinte completa o comando no shell em vez de trocar de aba (#228).

## [0.14.85] - 2026-12-07

### Corrigido

- Aba Terminal: a saída que passa da tela agora fica num histórico de 10 mil linhas, e dá para rolar com a roda do mouse ou com `Shift+PgUp/PgDn`. Digitar volta ao fim (#226).

## [0.14.84] - 2026-12-07

### Alterado

- Um workspace novo começa com o Teams do terraforme (#224):
  - Desativados: Segurança, Tester e Deployment (ativáveis na Config).
  - Modelos padrão no Claude: Analista no Opus, QA e Versionador no Haiku, Docs no Sonnet; os demais seguem no Sonnet.
  - Os workspaces com escolha salva na Config não mudam.

## [0.14.83] - 2026-12-07

### Alterado

- O QA e o Revisor do Teams leem menos saída de ferramenta, que fica no contexto e é relida a cada chamada (#222):
  - O QA testa por comando o que der (ex.: `terra term list|read|send`) e só abre o chat de um agente quando o teste é do próprio chat.
  - O QA lê só o texto limpo da tela de um TUI, sem `\0` nem códigos de escape.
  - O Revisor começa pelo `git diff --stat` e lê o diff de um arquivo por vez.

## [0.14.82] - 2026-12-07

### Alterado

- Os bots do Teams custam menos por pedido (#220):
  - Usam o cache de 5 min em vez do de 1 h, que custa 2× na gravação. O Diretor fica com o de 1 h, porque espera os outros bots entre as rodadas.
  - O Analista e a resposta automática passam do Opus para o Sonnet.
  - O `SessionStart` do ai-memory continua registrando a sessão de cada bot, mas não injeta mais o histórico de outro bot como "sessão inacabada" (no Linux e no macOS).

## [0.14.81] - 2026-12-07

### Adicionado

- Aba Terminal, ao lado do Teams: vários terminais listados numa sidebar. `Enter`/`Alt+N` abre um terminal, `Alt+↑/↓` troca, `Ctrl+Q` sai do terminal e o clique na lista seleciona (#218).
- O chat e os bots do Teams leem e mandam comandos aos terminais com `terra term list|read|send`, sem pedir confirmação (#218).

### Alterado

- Os terminais fecham junto com o terra (#218).
- O `PROTO` do hub subiu para 3: um hub antigo rodando reinicia sozinho ao abrir o terra novo (#218).

## [0.14.80] - 2026-12-07

### Adicionado

- Aba Docs: `e` edita o `.md` escolhido e `n` cria um `.md` na pasta aberta (digite o nome e `Enter`). Os dois abrem o editor do terminal (`$VISUAL`/`$EDITOR`; sem eles, `nano`, ou o `notepad` no Windows) e, ao voltar, a aba mostra o arquivo salvo (#216).

## [0.14.79] - 2026-12-05

### Adicionado

- Pergunta de um agente (chats e bots do Teams da mesma instância) sem resposta e sem você digitar por 5 min: o Analista escolhe uma das opções, com a contagem acima dos tokens. Permissões e perguntas que autorizam algo irreversível continuam esperando; com o Analista desativado, nada é respondido (#214).

### Alterado

- Aba Teams: o Diretor fica só com `query`, `read_page`, `read_session_observations` e `recent` do ai-memory (#214).

## [0.14.78] - 2026-12-05

### Alterado

- Aba Teams: as ferramentas do ai-memory por bot, para gastar menos tokens: o Diretor tem todas, o Analista consulta, o Docs consulta e escreve e os outros não têm nenhuma. Os hooks continuam em todos (#212).

## [0.14.77] - 2026-12-05

### Adicionado

- Aba Teams: o chat Geral mostra, acima do input, cada bot trabalhando: a ferramenta em uso (ou o que espera de você), a tarefa e a fila (#209).

## [0.14.76] - 2026-12-05

### Adicionado

- Aba Docs: `Ctrl+F` procura pelo nome do arquivo e `Ctrl+Shift+F` pelo texto dos `.md`; a lista mostra só os achados e `↑`/`↓` abrem cada um (#208).
- Aba Docs: arrastar com o mouse seleciona e copia o texto, e `Ctrl+C` copia a seleção (#208).

### Corrigido

- Aba Docs: a página abre no topo, e não no fim (#208).

## [0.14.75] - 2026-12-05

### Corrigido

- Aba Teams: um terra aberto de dentro de um agente não pega mais a fila dos bots do terra que o abriu, e a tarefa do Diretor que volta da fila salva ainda devolve a resposta a ele (#206).

### Alterado

- Aba Teams: cada bot roda no máximo 3 tarefas do Diretor por pedido do usuário; o Diretor segue o fluxo curto nas correções pequenas e junta os achados do Revisor e do QA numa correção só, e o QA só abre a aplicação na tela em mudança grande de interface (#206).

## [0.14.74] - 2026-12-05

### Adicionado

- Aba Teams: os sub agentes de `terra send` na lista podem ser selecionados e mostram o terminal só de leitura, durante e depois da execução (#204).

## [0.14.73] - 2026-12-03

### Alterado

- Aba Teams: os bots passam a ter modelo padrão no Claude (Diretor, Desenvolvedor, Tester, QA, Versionador e Revisor usam `sonnet`; Analista usa `opus` com esforço médio; Segurança, Deployment e Docs seguem o do chat). Um modelo já salvo continua valendo (#202).

## [0.14.72] - 2026-12-03

### Corrigido

- Instalador no Windows não falha mais com `Device or resource busy` quando há um terra aberto em outro terminal: o `terra.exe` em uso sai do caminho como `terra.exe.old` (ou `-1`, `-2`...) antes de o novo ser copiado (#200).

## [0.14.71] - 2026-12-03

### Corrigido

- Atualização no Windows não falha mais com `Device or resource busy` quando há um terra aberto desde a atualização anterior: o `terra.exe` em uso sai do caminho com outro nome (`terra.exe.old-1`, ...) quando o `terra.exe.old` ainda está em uso, e os antigos já liberados são apagados (#198).
- Na aba Atualização, depois de instalar a versão nova, o Enter não instala de novo (#198).

## [0.14.70] - 2026-12-03

### Alterado

- Aba Teams gasta menos tokens: cada tarefa do Diretor começa uma conversa nova do bot, em vez de reler o histórico das anteriores; cada bot tem só as ferramentas embutidas da função dele (o Analista mantém todas); o Diretor usa um fluxo curto (Desenvolvedor, Tester, Versionador e Deployment) nas correções pequenas; e as respostas longas dos bots chegam cortadas ao Diretor, com o começo e o fim (#196).

### Adicionado

- Rodapé da aba Teams mostra os tokens de cache numa linha embaixo do total (#196).

## [0.14.69] - 2026-12-03

### Alterado

- Aba Teams gasta menos tokens: os bots rodam só com o padrão do terra e os MCPs das extensões, sem os MCPs, skills e comandos da instalação do usuário; só o Analista tem acesso a eles, e o Diretor manda para ele o que precisar disso. O prompt do time pede para ler só o necessário para a tarefa, não reler o que já leu e juntar comandos (#194).

## [0.14.68] - 2026-12-03

### Corrigido

- Windows: tela preta na Interface "Original do provedor". O pseudo-console pergunta a posição do cursor ao abrir e só repassa a saída do provedor depois da resposta, que o terra não dava; e o comando do provedor passa a ser montado fora da thread da tela, para as abas aparecerem enquanto o ai-memory demora (#181).

## [0.14.67] - 2026-12-03

### Corrigido

- Windows: tela de chat preta. A criação do workstream do ai-memory (`ai-memory run --new`) roda na thread da tela e era esperada sem limite; agora a espera é de no máximo 5 s e, passado o limite, o processo é encerrado e, se o workstream não tiver sido criado, o agente inicia sem o ai-memory. A correção ainda não foi confirmada num Windows (#179).

## [0.14.66] - 2026-12-03

### Corrigido

- Aba Teams: quando um bot espera uma permissão ou uma resposta sua (ex.: o `gh pr merge` do Deployment), o Geral avisa; antes o pedido ficava só no chat do bot e a rodada parava sem ninguém ver (#177).
- Aba Teams: a tarefa do Diretor a um bot que não inicia volta a ele, em vez de deixá-lo esperando (#177).

### Alterado

- Aba Teams: o to-do de cada tarefa fica em `docs/TODO.md`, criado pelo Analista, e cada bot apaga só as linhas dele quando o passo está finalizado; o Diretor só dá a entrega por pronta com o fluxo do projeto até o merge do PR e o to-do vazio, e o pedido do usuário autoriza o Versionador (commit, push, PR) e o Deployment (CI, tag, merge) a irem até o fim (#177).

## [0.14.65] - 2026-12-03

### Corrigido

- Agentes sem resposta no Chat e no Teams: o terra passava `--no-exit-prompt` ao `ai-memory run`, opção que só as versões novas do ai-memory conhecem; nas anteriores o `run` saía com erro e o agente não iniciava (e o workstream `terra-<provedor>` nunca era criado). O menu de saída agora é desligado pela variável `AI_MEMORY_RUN_EXIT_PROMPT=false`, que as versões antigas ignoram (#173).
- Windows: a criação do workstream do ai-memory também roda num console próprio e oculto, sem mexer no input e no layout do terra (#173).
## [0.14.64] - 2026-12-03

### Corrigido

- Aba Teams: cada bot tem o próprio contexto. Os bots do mesmo provedor dividiam o workstream do ai-memory (`terra-<provedor>`), e um retomava a sessão do outro; agora o workstream é `terra-<provedor>-<bot>`, e os chats fora do Teams não mudam (#175).

### Alterado

- Aba Teams: o prompt do time manda cada bot ficar só no próprio contexto e criar um to-do por tarefa, apagando uma linha só quando o passo estiver realmente finalizado (#175).

## [0.14.63] - 2026-12-03

### Corrigido

- Windows: os agentes do Teams não travam mais esperando o menu de saída do `ai-memory` (`--no-exit-prompt`) e rodam num console próprio e oculto, sem quebrar o layout do terra (#171).

## [0.14.62] - 2026-12-03

### Adicionado

- Aba Teams: os subagentes aparecem embaixo do bot que os criou, indentados e com o status (rodando, concluído, falhou...): os nativos do Claude (Task/Agent) e as execuções do `terra send` feitas pelo bot, que agora manda com o id dele (#136).

## [0.14.61] - 2026-12-03

### Adicionado

- Aba Teams: mensagem para um bot que está respondendo entra na fila dele, em vez de ser descartada; a fila aparece na lista (`fila N`), é salva no banco do workspace (sobrevive a fechar o terra) e é esvaziada quando a resposta é interrompida (Alt+S) (#134).

## [0.14.60] - 2026-12-02

### Adicionado

- Chat: quando a resposta acaba no limite de uso do Claude, o terra agenda o `continue` para 5 minutos depois do reset (o horário vem do `rate_limit_event` ou da mensagem de erro) e o manda sozinho. Até lá, o chat mostra a hora e diz que, com o terminal aberto, dá para digitar `continue` (ou `retome a tarefa anterior`); mandar outra mensagem antes cancela o agendamento (#126).
- Terminais com uma versão anterior do terra: a cada minuto, um terra desta versão vasculha as abas deles pelo hub e digita o `continue`, como o app remoto, na aba parada cuja última mensagem no histórico é o erro do limite, 5 minutos depois do reset. Com vários terras novos abertos, só um vasculha (#126).

## [0.14.59] - 2026-12-02

### Corrigido

- Chat: sem o `claude` no `PATH`, o terra procura em `~/.local/bin`, onde o instalador nativo do Claude Code o põe (no Windows, sem adicionar a pasta ao `PATH`). Antes, um terra aberto com o `PATH` de antes da instalação, ou o hub que seguia rodando com ele, mostrava "Claude CLI não encontrado no PATH" (#124).

## [0.14.58] - 2026-12-02

### Corrigido

- Windows: o provider não inicia mais travado; o executável falso usado para criar o workstream do ai-memory era o `cmd.exe` sem `/C` (shell interativo) e agora é o `hostname.exe`, que sai na hora (#169).

## [0.14.57] - 2026-12-02

### Adicionado

- Aba Docs, ao lado da Teams: lista as pastas e os `.md` de `docs/` e mostra o markdown renderizado; pode ser ativada ou desativada na Configurações (#159).

## [0.14.56] - 2026-12-02

### Adicionado

- Aba Teams: bot Docs, que escreve e mantém a documentação em `/docs` (arquitetura, padrões, regras, requisitos, controllers e modelos de banco), sob demanda ou quando entra funcionalidade nova (#158).

## [0.14.55] - 2026-12-02

### Documentação

- README com as abas Teams e Atualização e a seção da aba Teams (#165).

## [0.14.54] - 2026-12-02

### Corrigido

- Chat: a falha de um comando Bash mostra o `Exit code N` junto da última linha da saída, que diz o porquê; antes aparecia só o código (#122).

## [0.14.53] - 2026-12-02

### Removido

- Aba Terraforme (#155).

## [0.14.52] - 2026-12-02

### Corrigido

- Aba Teams: o Diretor não para mais no limite de rodadas; enquanto houver resposta de bot no Geral, ele continua (#162).

## [0.14.51] - 2026-12-02

### Corrigido

- Aba Teams: bot desativado não aparece mais na lista do chat (#160).

## [0.14.50] - 2026-12-02

### Corrigido

- Chamar outro modelo derrubava o run do agente que já estava aberto, e o início falhava com `linking the managed native session; the agent was not started` / `409 Conflict: managed run is not active`: todos os provedores usavam o mesmo workstream do ai-memory, que só deixa um run ativo por workstream, e o `--force-unlock` do segundo expirava o do primeiro. Cada provedor passa a ter o seu (`terra-claude`, `terra-antigravity`, `terra-opencode`), criado na primeira vez; a memória (páginas e wiki) segue compartilhada (#153).

## [0.14.49] - 2026-12-02

### Adicionado

- Aba Teams: novo bot Revisor, depois do Versionador, que revisa o diff do PR (#150).

### Alterado

- Aba Teams: bot desativado nunca é chamado; a tarefa volta ao Diretor, que a repassa a outro bot ou pede ao usuário que ative o bot (#150).
- Aba Teams: o Versionador é especialista em Git e o QA testa a aplicação e a função específica da mudança (#150).

## [0.14.48] - 2026-12-02

### Alterado

- Aba Teams: o Analista monta a lista de tarefas em ASD-STE100 e a distribui aos bots; se o usuário não responde uma dúvida em 5 minutos, ele invoca a skill llm-council e adota a melhor resposta (#148).

## [0.14.47] - 2026-12-02

### Adicionado

- Aba Teams: o rodapé da sidebar mostra, abaixo dos tokens, quanto resta da cota de 5 horas, igual ao Consumo (#146).

## [0.14.46] - 2026-12-02

### Alterado

- Aba Teams: a bolinha de cada bot na sidebar vira um símbolo de uma cor só do que ele faz (☼ pensando, ⚒ planejando e desenvolvendo, ✎ respondendo), verde rodando, amarelo com pedido e cinza ● parado (#144).

## [0.14.45] - 2026-12-02

### Adicionado

- Aba Teams: a sidebar mostra um emoji do que cada bot está fazendo (🤔 pensando, 📋 planejando, 🛠️ desenvolvendo, 💬 respondendo) (#142).

## [0.14.44] - 2026-12-02

### Alterado

- Aba Teams: a sidebar passa a se chamar "Chat" e o rodapé de cada chat mostra a barra de consumo das 5 horas, a mesma do chat (#140).

## [0.14.43] - 2026-12-01

### Adicionado

- Aba Teams: o total de tokens usados (input e output, sem cache) aparece no canto inferior esquerdo da box de Teams (#138).

## [0.14.42] - 2026-12-01

### Adicionado

- Instalador do Linux: a tela mostra o caminho do log (para o `tail -f`) e, em cada passo, o que está rodando e há quanto tempo (baixando o binário, compilando com o cargo, instalando o graphify etc.); o log ganha a hora de início e o tempo de cada passo (#132).
- Instalador: quando cai na compilação com o cargo, avisa o motivo (asset ausente na release, arquitetura sem binário ou falha no download), que o `2>/dev/null` escondia (#132).

### Alterado

- Instalador: todos os `curl` ganham `--connect-timeout` e `--max-time`, para não travar numa rede parada (#132).

## [0.14.41] - 2026-12-01

### Adicionado

- Aba Teams, ao lado da Terraforme: o chat Geral e os bots Diretor, Analista, Segurança, Desenvolvedor, Tester, QA, Deployment e Versionador, cada um com o prompt da sua função. À direita, a conversa com o selecionado e o input embaixo; `Alt+↑/↓` troca de chat e `Alt+S` para todos os bots (#130).
- Teams: a mensagem do Geral vai para todos os bots e as respostas voltam para ele com o nome de quem respondeu; na mensagem seguinte, cada bot recebe o que os outros responderam (#130).
- Configurações: a seção Teams escolhe o provedor e o modelo de cada bot; sem escolha, ele usa os do chat (#130).

## [0.14.40] - 2026-12-01

### Corrigido

- Perguntas do agente: as de múltipla escolha deixam marcar várias opções com Espaço (`[x]`); a resposta são as marcadas e o texto do "Outro", separados por vírgula (#128).
- Perguntas do agente: a caixa cresce com as opções que quebram em mais de uma linha; antes ela cortava as últimas (#128).
- Input: a dica mostra Alt+Enter para pular linha. No Ptyxis e no GNOME Terminal o Shift+Enter chega igual ao Enter e envia a mensagem (#128).

## [0.14.36] - 2026-11-28

### Corrigido

- Input: o `/` abre a lista de comandos em qualquer lugar do texto, menos colado a uma palavra (ex.: `a/`), como o `@` e o `&` (#120).
- Sub agentes: com uma tarefa em segundo plano, a execução segue até a resposta seguinte do agente; antes o hub fechava a entrada do `claude` no primeiro fim de resposta, a tarefa morria e a execução às vezes não era reconhecida como terminada (#120).

## [0.14.35] - 2026-11-28

### Adicionado

- App remoto: os blocos de código das respostas aparecem numa caixa de borda arredondada, como a do input, com a linguagem em cima e as cores de uma IDE (palavras-chave, funções, tipos, strings, números e comentários), como no terra do PC; títulos, listas, citações, **negrito**, *itálico* e `código` saem estilizados, sem os marcadores (#118).

## [0.14.34] - 2026-11-28

### Corrigido

- Claude: com uma tarefa em segundo plano (Bash com `run_in_background`, Monitor), o turno continua até ela terminar e a resposta seguinte do agente aparece no chat; antes o terra encerrava o `claude` no primeiro fim de resposta e a tarefa morria (#116).

### Alterado

- OpenCode: roda sem o lançador do Headroom, que trocava o provider pelo proxy dele e desligava o cache de prompt (#116).
- Claude: com a delegação do terra ligada, o sub agente nativo (`Agent`/`Task`) fica desligado; os sub agentes são os do `terra send` (#116).

## [0.14.33] - 2026-11-26

### Corrigido

- App remoto: o histórico do chat aparece mesmo com um terra ou hub que não informa a conversa da aba; o servidor usa a conversa mais recente do workspace (#114).

### Alterado

- App remoto: o chat é desenhado como o do terra no PC, com a caixa vinho do usuário, a caixa da resposta, a árvore dos passos, os ícones das ferramentas, o `⎿` dos resultados e as cores Catppuccin Mocha (#114).

## [0.14.32] - 2026-11-26

### Adicionado

- App remoto: ao abrir uma instância, o histórico do chat da aba aparece e acompanha a conversa; o servidor ganha `GET /api/history/<aba>` e o `/api/health` informa o IP do Tailscale da máquina (#112).
- App remoto: aba Custo ao lado de Instâncias, com o consumo que antes ficava na tela das instâncias (#112).

### Alterado

- App remoto: a conexão é automática; as máquinas achadas (o IP do Tailscale primeiro) e a última lista de instâncias de cada uma ficam num SQLite no celular. Saem a conexão por USB, o botão "Procurar na rede", o card "Consumo de hoje" e a linha "ONLINE / Atualizado às" (#112).
- App remoto: tocar em "Desconectado" recarrega, e desconectado o app procura o terra a cada 5s (#112).

## [0.14.31] - 2026-11-26

### Alterado

- O consumo geral da workspace sai do lado do "Sair" e vira um badge (`Workspace: X Tokens`) ao lado do consumo do modelo, embaixo do input (#110).

## [0.14.30] - 2026-11-26

### Alterado

- A mensagem do usuário no histórico do chat aparece em negrito e branca, para se destacar do resto (#108).

## [0.14.29] - 2026-11-26

### Alterado

- Os passos do agente entre uma resposta e outra (pensamentos, ferramentas, subagentes) ficam numa árvore só; antes, cada pensamento abria uma árvore nova (#106).
- Cada passo tem um ícone: 💡 pensamento, 💻 terminal, 🤖 subagente, 📄 leitura, 📝 edição, 🔍 busca, 🌐 web, 🔌 MCP, 📋 tarefas, 🔧 outras ferramentas, ⏳ preparando e 📌 outros passos (#106).
- O `/btw <pergunta>` responde no próprio chat do terra, mesmo com o agente respondendo, numa cópia da sessão no modo Plano; antes ele abria o Claude original (#106).

## [0.14.28] - 2026-11-26

### Adicionado

- A borda de baixo do input fica verde no tanto que resta do consumo da sessão de 5 horas: cheia com a janela zerada, encolhendo conforme o uso (#104).

## [0.14.27] - 2026-11-26

### Adicionado

- **Shift + seta** seleciona o texto do input: Shift+←/→ um caractere, Shift+Home/End até o começo ou o fim, Shift+↑/↓ uma linha (na primeira ou na última, até o começo ou o fim, sem trocar o texto pela mensagem enviada). O trecho selecionado é substituído ao digitar, apagado com Backspace/Delete e copiado com Ctrl+Shift+C, como a seleção do mouse (#102).
- O histórico mostra o que o agente fez em cada pensamento numa **árvore**: o pensamento com a 💡 e, embaixo, os passos e as ferramentas dele (`├─ ⏺ Bash(ls)`, com o resultado `⎿` sob a ferramenta e `└─` no último). Os passos que não vêm depois de um pensamento (ex.: as ferramentas do Antigravity) abrem embaixo de um `💡 Pensando...`; o "Pensando..." do Claude dá lugar ao texto do pensamento quando ele chega, e o "Preparando Bash..." vira a própria ferramenta, num galho só (#102).

## [0.14.26] - 2026-11-26

### Corrigido

- As perguntas do **Antigravity** aparecem no chat. A ferramenta `ask_question` do `agy` era pulada sozinha no `-p` (`User Skipped`) e o terra nunca a mostrava; o agente seguia sem a resposta. Agora, em todos os modos, um gancho `PreToolUse` só dela leva a pergunta ao chat, com as opções e o "Outro…", como a `AskUserQuestion` do Claude, e a resposta volta ao `agy` no motivo da negação do gancho, que o modelo lê (#100).

### Adicionado

- A aba **Terraforme** mostra, embaixo das sessões abertas, as perguntas e os pedidos de permissão que esperam resposta nos **outros terminais** e nas outras abas deste (`? <workspace> · <aba>: Pergunta: ...`), mesmo com o workspace fechado. Cada terra manda ao hub o pedido da frente de cada aba (`ask`, no `status`) (#100).

## [0.14.25] - 2026-11-25

### Corrigido

- O login do Claude não é mais revogado ao abrir o terra depois de reiniciar o PC. Com o PC desligado mais de 8 h, o token está vencido quando o terra abre, e o consumo, o catálogo e o chat abriam um `claude` cada, ao mesmo tempo, todos renovando o token com o mesmo refresh token. O servidor via o refresh token usado duas vezes e revogava o login ("OAuth token revoked. Please log in again"). Agora o token vencido é renovado uma vez só por conta, sob uma trava na pasta da conta (`.terra-refresh.lock`), que vale também entre janelas do terra; quem chega depois acha o token já renovado (#98).

## [0.14.24] - 2026-11-25

### Adicionado

- A resposta do agente aparece numa caixa de borda arredondada, como a pergunta (a borda da resposta é cinza; a da pergunta, vinho).
- Ctrl+clique num link do histórico abre o navegador, e num arquivo (`src/main.rs:12`) abre o VS Code na linha (`code -g`); sem o VS Code, abre no app padrão do sistema. Antes não abria nada: o terra captura o mouse, então o terminal não via o clique (#96).

## [0.14.23] - 2026-11-25

### Corrigido

- O APK do app do celular cai de 16 MB para ~1 MB: o build release passa pelo R8, que tira o código e os ícones não usados, e é assinado com a chave de debug para instalar direto (`./gradlew assembleRelease`) (#94).

## [0.14.22] - 2026-11-25

### Corrigido

- O app do celular lembra os endereços do terra que já conectaram (o da rede de casa e o do Tailscale): abre no último e, se ele não responde, tenta os outros antes de varrer a rede. Assim o IP do Tailscale, digitado uma vez nas configurações, conecta sozinho fora de casa (#92).

## [0.14.21] - 2026-11-25

### Corrigido

- O app do celular conecta no terra. O servidor do app (porta 8765) só existia na branch da 0.14.17, que não foi lançada; agora ele abre na rede junto com o terra, sem senha por enquanto, e `terra remote` continua para rodá-lo à mão. O app procura o terra na rede ao abrir e de novo a cada 10 s enquanto não achar, então funciona mesmo se o terra do PC abrir depois do app.

### Adicionado

- `POST /api/input`: o app digita na aba do terra aberto no PC, como no teclado.
- App Android: a aba Instâncias mostra as abas abertas de cada terra e o input que digita nelas (#81, #90).

## [0.14.20] - 2026-11-24

### Adicionado

- O `sudo` funciona nos agentes do chat (Linux). Antes ele falhava, sem terminal para pedir a senha; agora o chat mostra o comando que vai rodar como root e um campo de senha oculto (Enter manda, Esc nega). A senha não fica guardada: cada `sudo` pede de novo. O Administrador no Windows fica para depois (#88).

## [0.14.19] - 2026-11-24

### Corrigido

- O terra não diz mais que o login do Claude expirou depois de algumas horas. O token de acesso dura 8 h e quem o renova é o `claude`; a aba de consumo lia o token direto e, vencido, recebia 401 e pedia `/login`. Agora, com o token vencido, o terra roda `claude auth status` na pasta da conta, que o renova, e o login dura o mesmo que no Claude Code (#86).

## [0.14.18] - 2026-11-22

### Corrigido

- O OpenCode gasta menos tokens no terra: roda sem as skills do Claude Code (`~/.claude/skills`), que iam no prompt de cada chamada ao modelo (~3k tokens, 10.8k → 7.7k numa mensagem simples), e a conversa nova não faz mais a chamada extra ao modelo para gerar o título. Isso também poupa a cota dos modelos grátis, cujo fim ("Free usage limit reached") era o que fazia o OpenCode às vezes não responder (#84).

## [0.14.16] - 2026-11-22

### Adicionado

- O OpenCode como provedor do chat: modelos do `opencode models`, sessão mantida entre mensagens, `--auto` no Yolo e uso de tokens por dia. Fora desta versão: sub agentes (`terra send`) no OpenCode (#79).

## [0.14.15] - 2026-11-21

### Alterado

- O `Esc` com o agente respondendo abre uma confirmação (Enter/`s` interrompe, `Esc`/`n` continua) em vez de interromper na hora (#74).

## [0.14.14] - 2026-11-21

### Corrigido

- O `/btw` abre a interface original também enquanto o agente responde; antes o terra ignorava o comando (#72).

## [0.14.13] - 2026-11-21

### Corrigido

- O histórico mostra o resumo do pensamento do Claude (antes só "Pensando...", porque o `claude -p` manda o pensamento vazio sem `--thinking-display summarized`) e o texto dos subagentes, como passos (#70).

## [0.14.12] - 2026-11-21

### Adicionado

- Quando o agente (Claude) faz uma pergunta com opções (`AskUserQuestion`), o chat mostra o menu com as opções e o "Outro…" para digitar a resposta, e ela volta ao agente. Antes só aparecia Permitir/Negar e a resposta se perdia.

### Observação

- Os sub agentes no Antigravity (`provedor_subagentes = "antigravity"`) rodam no modo auto do `agy -p`, que não pergunta permissões. Para ver os pedidos deles, use o Claude nos sub agentes.

## [0.14.11] - 2026-11-21

### Adicionado

- O histórico do chat mostra cada passo do agente: pensando, preparando a ferramenta, nova tentativa da API, subagentes e os passos do Antigravity que antes sumiam. Ele não parece mais parado.

## [0.14.10] - 2026-11-18

### Corrigido

- Sub agentes no Antigravity: o agente que não escolhe o `provedor` usa o provedor **e o modelo** dos sub agentes. Antes o `modelo` do Claude (ex.: `sonnet`) ia para o `agy`, que recusava a execução.
- O `/login` no chat do Antigravity abre o `agy` já no `/login`, em vez de só avisar.

## [0.14.9] - 2026-11-18

### Corrigido

- No Antigravity, os comandos da `/` e os modelos carregam bem mais rápido: o catálogo roda os quatro comandos do `agy` juntos, em vez de um depois do outro.

## [0.14.8] - 2026-11-18

### Adicionado

- Na Config, a seção **Sub agentes**, embaixo de Agente, com o **Provedor** e o **Modelo** dos sub agentes. Ao trocar o provedor, a lista de modelos passa a ser a dele na hora. Os agentes do `orchestrator.toml` que não escolhem `provedor` ou `modelo` usam essa preferência (`provedor_subagentes` e `modelo_subagentes` no `[global]`).

## [0.14.7] - 2026-11-18

### Adicionado

- Sub agentes no Antigravity (`agy`): a instrução de delegação (`terra send`) vai na frente da primeira mensagem da conversa, já que o `agy` não tem prompt de sistema. Dá para começar no Claude e passar para o `agy` com os mesmos sub agentes.

## [0.14.6] - 2026-11-17

### Adicionado

- O `CLAUDE.md` com as regras do projeto para cada alteração: issue, branch nova com Conventional Commits, testes com o mínimo de regras, e commit, deploy (tag da versão) e merge.

## [0.14.5] - 2026-11-17

### Corrigido

- O terra volta a avisar quando há versão nova: as releases estavam paradas na v0.13.23, porque as tags das versões seguintes não foram publicadas. A partir desta versão, cada entrega publica a release (tag `vX.Y.Z`), e a aba **Atualização** aparece ao abrir o terra quando há uma mais nova.

## [0.14.4] - 2026-11-17

### Alterado

- Na aba **Terraforme**, a coluna da direita ganha margem e as seções ficam separadas: consumo, sessões abertas e **Sub agentes** (com um título), com uma linha vazia entre as caixas.

## [0.14.3] - 2026-11-17

### Adicionado

- Na aba **Terraforme**, o consumo da sessão (5 h) aparece no topo da coluna da direita, com a barra do que resta, quando zera e quando foi consultado.

### Alterado

- O consumo da sessão (5 h) fica salvo no `terra.sqlite`, por conta, e só é consultado no Claude quando uma resposta do agente termina (antes era a cada minuto), ou quando a conta ainda não tem nada salvo. Ao abrir o terra, vale o último salvo; quando a janela zera, ela passa a 0% sem consultar.

## [0.14.2] - 2026-11-17

### Adicionado

- As tabelas em markdown nas respostas do agente viram uma caixa de borda arredondada, como a dos blocos de código, na largura toda do histórico, com as colunas alinhadas e o cabeçalho em destaque. Quando ela não cabe, as células quebram por palavra (cada coluna fica com pelo menos a largura da sua maior palavra); se nem assim couber, cada linha da tabela vira um cartão com `campo │ valor`.
- A mensagem do usuário no histórico fica numa caixa de borda arredondada cor de vinho, na largura toda, no lugar do `›`.
- Na aba **Terraforme**, o histórico da conversa fica dentro de uma caixa de borda arredondada.
- O consumo de tokens muda de cor conforme cresce: verde até 50K, amarelo de 50K a 200K e vermelho a partir de 200K. Vale para o consumo do chat, o consumo geral ao lado do "Sair" e as caixas dos sub agentes na aba Terraforme.

## [0.14.1] - 2026-11-17

### Corrigido

- Na aba **Terraforme**, o painel de entrada ocupa a largura toda embaixo das duas colunas (a conversa e as sessões), em vez de parar na metade da tela.

### Removido

- O macOS sai do CI e da documentação: o terra é testado no Linux e no Windows.

## [0.14.0] - 2026-11-17

### Adicionado

- A aba **Terraforme** ganha a conversa com o agente à esquerda (o mesmo chat principal, com o mesmo histórico e sessão), as sessões do terra abertas na máquina à direita e, embaixo delas, uma caixa por sub agente (as execuções do orquestrador rodando ou que terminaram nos últimos 10 minutos): verde enquanto ele trabalha (com a bolinha pulsando), amarela quando espera uma permissão e vermelha quando falha, com o nome, os tokens usados (sem o cache) e, embaixo, o que ele está fazendo, o pedido de permissão, o resultado ou o erro.

- O chat principal delega aos agentes do `orchestrator.toml` da pasta dele: recebe a lista (com a nova `descricao`) e escolhe o que mandar com `terra send <agente> --esperar`, que espera a execução e imprime o resultado. A `delegacao = false` no `[global]` desliga.
- A execução sem `Bash(terra:*)` nas ferramentas não recebe mais a instrução do `terra done`, que ela não tinha como rodar.
- No ambiente mínimo, a execução sobe só com os hooks das `extensoes` do agente (padrão: o ai-memory, para a sessão nova ter o contexto do projeto); `mcp = true` liga também as ferramentas MCP delas e `extensoes = []` desliga todas. Os settings do usuário ficam de fora (`--setting-sources project`). Medido: a mesma tarefa custou uns 5× menos tokens que pelo sub agente do Claude.

### Corrigido

- A contagem no popup de menções (`@`) do input mostra o total real de arquivos que combinam com o que foi digitado, em vez de ficar presa no limite de itens renderizados: ela diminuía visivelmente conforme filtrava, mas parava de diminuir assim que o total ficava abaixo do limite.

## [0.13.26] - 2026-11-16

### Adicionado

- Nas Extensões da Config, marcar (`Espaço`) uma extensão que falta e apertar **`c`** instala e configura todas as marcadas que faltam, fora da tela: o AI Memory, o Graphify, o Headroom, o Ponytail e o rtk cada um com o instalador oficial (ou o `uv`/`pipx` para os pacotes Python). Ao voltar, as extensões são detectadas de novo e a lista mostra o que não terminou de instalar.
- Embaixo das Extensões da Config, a seção **Terraforme**: a versão instalada, a release nova do GitHub (quando há uma) e o caminho do executável que está rodando.

### Corrigido

- O `terra upgrade` (e a aba Atualização) checa a última **release publicada** no GitHub, a mesma que o instalador baixa, em vez da versão mais alta do CHANGELOG.md: uma versão já no CHANGELOG mas sem release publicada não contava como atualização disponível, e o instalador baixava de novo a release antiga.

## [0.13.25] - 2026-11-11

### Adicionado

- **Tokens por modelo** e **Tokens na workspace** na aba Consumo, embaixo do gráfico (ou do Contexto, em telas estreitas): o total dos últimos 14 dias que a conta gastou em cada modelo e o que foi gasto no diretório aberto por provedor e modelo, somando todas as contas de todos os provedores instalados. Os botões Sem cache e Com cache valem para as duas, e cada uma termina com o total.
- **`terra usage`**: o consumo da aba Consumo no terminal (os limites da conta e os tokens por modelo e na workspace), com `--provider`, `--account`, `--days` e `--json`. E **`terra workspace --list`** (com `--json`), que imprime os salvos e os recentes sem abrir a lista.
- **Headroom** e **Ponytail** na aba Extensões. O Headroom (`headroom wrap claude --`) abre o agente atrás do proxy local dele, que comprime a saída antes de chegar ao modelo; o Ponytail não tem binário próprio, e o terra só mostra se a skill está instalada em `~/.claude/skills/ponytail`.
- **Nova conta** nas Configurações, logo abaixo da Conta: o `Enter` nela faz o login numa conta nova do provedor, como o `/new-login`. Com o login feito, a conta aparece na lista da Conta.
- **`/new-login`** no chat, para adicionar uma conta nova ao provedor sem mexer nas que já existem. No Claude, o terra cria a pasta `~/.claude-conta-N` (a primeira livre) e roda nela o `claude auth login` (com `CLAUDE_CONFIG_DIR`), fora da tela, com a mesma interface do `/login`. Com o login feito, a conta aparece na lista de contas das Configurações; uma pasta de um `/new-login` que não terminou (sem credenciais) é usada de novo no próximo. Provedores sem contas separadas (como o Antigravity) avisam que não adicionam contas pelo terra.
- `perguntar_permissoes` no `[global]` do `orchestrator.toml` (`true` por padrão) e em cada `[agents.<nome>]` (vale só para ele). Com `false`, a execução volta a negar sem perguntar (`dontAsk`), para os agentes que rodam sem ninguém olhando.

### Corrigido

- O limite semanal do **Fable** aparece na aba Consumo (`Semana (Fable)`). O Claude passou a informar os limites numa lista (`limits`), com o nome do modelo de cada um, e o terra só lia as janelas antigas (`seven_day_opus`, `seven_day_sonnet`), que hoje vêm vazias. Um modelo novo com limite próprio aparece sem mudar o terra.
- Em telas estreitas, o gráfico Consumo por dia encolhe para as seções de baixo caberem.
- O login do **Claude** não cai mais toda hora. A conta Default (sem `CLAUDE_CONFIG_DIR`) e a pasta `~/.claude` apareciam como duas contas, mas usam o mesmo `~/.claude/.credentials.json`, e cada uma lia o e-mail de um `.claude.json` diferente (o `~/.claude.json` e o `~/.claude/.claude.json`). O login de uma (com o e-mail dela) trocava o token da outra, e a outra caía no login de novo. Agora a `~/.claude` é a própria Default: ela sai da lista de contas, e uma configuração salva com ela passa a usar a Default.
- Os **sub agentes** despachados pelo orquestrador não têm mais as ferramentas negadas em silêncio. Uma ferramenta fora das `ferramentas` do agente vira um pedido de permissão no **chat principal** da janela da pasta do agente (ou, sem ela, da mais nova), com o título `Permissão · ▶ <agente>` e os mesmos botões Permitir e Negar do agente do chat; a resposta volta à execução, que segue rodando. O pedido chega mesmo no modo `segundo_plano`, espera uma janela abrir se não há nenhuma, passa para outra se a janela fecha, não sai com o fim (ou a interrupção) da resposta do chat principal e sai quando a execução termina. O tempo esperando a resposta não conta no `tempo_limite_min`. A execução roda com `--permission-mode default --input-format stream-json --permission-prompt-tool stdio`, e as ferramentas da lista seguem liberadas sem perguntar.
- As ferramentas negadas a um **subagente em segundo plano** do Claude (o `Task` com `run_in_background`, que não pode perguntar) viram um pedido no chat, como as que o modo Agente bloqueia: permitir manda o agente fazer numa mensagem nova, com ela liberada. Antes, elas sumiam sem aviso.
- **Copiar e colar** funcionam sem o `wl-clipboard`, o `xclip` ou o `xsel` instalados (como no GNOME com o Ptyxis, que ignora o OSC 52): o terra usa a área de transferência do sistema direto (no Linux, pelo X11/XWayland) e só manda o OSC 52 se nem isso der. Antes, aparecia "Copiado" e nada ia para a área de transferência, e o Ctrl+V não colava nada.
- Selecionar um trecho do **input** com o mouse copia o trecho, como no histórico. O **Ctrl+Shift+C** copia o que está selecionado no histórico ou no input, nos terminais que repassam essa tecla (kitty, WezTerm, Windows Terminal...); antes, nesses terminais ele fechava o terra, como o Ctrl+C.

## [0.13.24] - 2026-11-07

### Corrigido

- No macOS, o hub não recusa mais as conexões. A conexão aceita herdava o modo não bloqueante do socket do hub, a primeira leitura falhava com `WouldBlock` e o hub fechava a conexão: as janelas não apareciam no monitor, as mensagens entre agentes não eram entregues e os despachos não rodavam. Agora o hub volta cada conexão aceita ao modo bloqueante.
- O hub não fecha mais a conexão de um terra que chega bem na hora em que ele ia sair por falta de terminais: antes de sair, ele atende quem já está esperando. O tempo sem conexões passa a contar com o hub pronto, depois de retomar a fila das execuções, e o hub registra no `hub.log` as leituras e os envios que falham.
- Os testes passam no Windows: os `orchestrator.toml` dos testes usam um `cwd` com o drive (`C:/...`), já que lá um caminho sem ele não é absoluto, e o teste do cliente lento segue sem o tempo limite de leitura quando ele falha (o pipe do Windows não tem, e o macOS o recusa no socket que o hub já fechou).

## [0.13.23] - 2026-11-07

### Corrigido

- O menu **Quais extensões instalar?** do instalador não se repete mais pela tela a cada tecla. Uma opção mais larga que o terminal (como a do Graphify, num terminal de 80 colunas) quebrava em duas linhas e o menu subia menos do que tinha descido; agora a quebra automática de linha fica desligada enquanto o menu está aberto, e a linha é cortada na borda.
- O instalador do Linux instala todas as extensões escolhidas, mesmo sem o Rust, o uv ou o pipx. O **RTK** vem pelo instalador oficial do rtk-ai, que baixa o binário da release para `~/.local/bin` (o `cargo` só entra se ele falhar). Para o **Graphify**, sem o uv nem o pipx, o instalador instala o uv pelo instalador oficial em `~/.local/bin`, sem mexer nos arquivos do shell, e segue com `uv tool install graphifyy` e `graphify install`.
- O instalador procura as extensões também em `~/.local/bin`, mesmo fora do `PATH` do shell, e uma extensão que não pôde ser instalada aparece como falha do passo, com o log, em vez de um aviso no fim.

## [0.13.22] - 2026-11-04

### Adicionado

- Extensão **Graphify**, no mesmo molde do RTK: detectada pelo `graphify` no `PATH` e ativada na seção Extensões da Config. No agente, entra com os hooks `PreToolUse` `graphify hook-guard search` (Bash e Grep) e `graphify hook-guard read` (Read e Glob), que lembram o agente de consultar o grafo quando o projeto tem um. Na aba Extensões, mostra os nós, as arestas, as comunidades e os tokens da extração, lidos do `graphify-out` do workspace.
- Os instaladores oferecem o Graphify no menu de extensões: `uv tool install graphifyy` (ou `pipx install graphifyy`) e `graphify install`, que registra a skill `/graphify`.

## [0.13.21] - 2026-11-04

### Adicionado

- A aba **Consumo** ganha a seção **Contexto**, embaixo do consumo do provedor: um resumo do `/context` do agente pelas skills. Mostra o total de skills e de tokens, a contagem por grupo (usuário, projeto, plugin...) e as skills em páginas de 3, com o grupo e os tokens de cada uma. `←`/`→` ou o clique em `‹` `›` mudam de página.
- Os botões **Sem cache** e **Com cache** do gráfico valem também para o Contexto: sem cache conta o nome e a descrição de cada skill, e com cache soma o `SKILL.md` inteiro. Os tokens são estimados (1 a cada 4 caracteres).

## [0.13.20] - 2026-11-04

### Alterado

- `src/tui/app.rs` e `src/tui/chat.rs` foram divididos por responsabilidade, sem mudar o comportamento. A tela principal passa a ter `app/keys.rs` (teclado, colagem e mouse), `app/draw.rs` (desenho), `app/hub_sync.rs` (conversa com o hub), `app/settings.rs` (extensões e valores da Config), `app/provider.rs` (login, interface original, atualização e terminal) e `app/tests.rs` (testes). O chat passa a ter `chat/slash.rs` (comandos de `/`, login, limpeza e compactação), `chat/model.rs` (catálogo e menu do `/model`), `chat/turn.rs` (envio, permissões e eventos do agente) e `chat/draw.rs` (desenho). `app.rs` cai de 1.927 para 411 linhas, e `chat.rs` de 1.572 para 606.

## [0.13.19] - 2026-11-04

### Removido

- A aba **Orquestrador** não mostra mais as seções **Agentes despachados**, **Filas e execuções**, **Mensagens** e **Roteamento**, nem a lista **Sub agentes em execução** das Sessões. Continuam na aba o interruptor de **Despachos**, as **Sessões**, a **Configuração** e os **Custos de hoje**.
- Com essas seções, saem da aba a edição de agentes, regras e modelos, o menu de modelo do agente, o `d` para tirar um item e o `Enter` que abria a saída de uma execução.

### Alterado

- Agentes, regras de roteamento e modelos agora só se editam à mão, no `~/.terraforme/orchestrator.toml`. Nada muda no que é salvo: o arquivo, `runs/<id>/` e `messages/<id>/` continuam sendo gravados, e o hub, o despacho e o `terra send` funcionam como antes.

## [0.13.18] - 2026-11-04

### Alterado

- A auto compactação não resume mais a conversa: ao chegar no ponto de compactar, o terra limpa a conversa, como o `/clear`, sem gastar tokens com um resumo. A resposta que acabou de chegar continua na tela, e a próxima mensagem começa uma conversa nova, sem o contexto da anterior. Com uma permissão pendente, a conversa não é limpa. O `/compact` manual continua igual.

## [0.13.17] - 2026-11-04

### Corrigido

- O consumo ficava parado enquanto o modelo gerava a resposta, porque o provedor só informa a saída no fim de cada chamada. Agora o badge **Consumo** e o **Consumo geral** sobem durante a geração, com uma estimativa: no Claude, a do pensamento que vem no stream mais 1 token a cada 4 caracteres de texto e de entrada de ferramenta; no Antigravity, a do texto. O uso informado no fim da chamada troca a estimativa, e o número pode ajustar um pouco nessa hora.

## [0.13.16] - 2026-11-04

### Alterado

- O histórico do workspace sai de `~/.terraforme/workspace/<nome>/sql/history.sqlite` e vai para `~/.terraforme/workspace/<nome>/<nome>.sql`, sem a pasta `sql`. Ao abrir o terra, um histórico que já existe é movido para o lugar novo e a pasta some. Como a pasta `sql` não existe mais, é a pasta do workspace que fica só para o usuário (0700).

## [0.13.15] - 2026-11-04

### Adicionado

- As últimas 10 mensagens enviadas ficam salvas por workspace, na nova tabela `sent_messages` do `~/.terraforme/workspace/<nome>/sql/history.sqlite`: ao abrir o terra, ou um chat novo, o `↑` do input já volta a elas, antes só as da execução atual. Entra o que o `↑` já guardava: os comandos digitados também, e um comando escolhido na lista da `/` fica de fora. As menções voltam como texto (`@caminho`), e as abas de uma execução despachada não gravam.

## [0.13.14] - 2026-11-04

### Corrigido

- `~/.terraforme/workspace/<projeto>/` é criado sozinho ao abrir o terra no diretório, como o `terra.sqlite`: a pasta, o `config.json` (vazio, o padrão do router) e o `sql/history.sqlite`, sem mexer no que já existe. Antes, cada arquivo só aparecia na primeira gravação.
- Dois diretórios com o mesmo nome (`~/a/app` e `~/b/app`) dividiam as configurações e o histórico. Agora cada diretório guarda a sua pasta na nova tabela `workspace_dirs` do `terra.sqlite`: o primeiro fica com `app` e o segundo com `app-2`, sem entrar nos Salvos. Salvar sem nome mantém a pasta, e `--name` recusa um nome que é a pasta de outro diretório.

## [0.13.13] - 2026-11-03

### Corrigido

- O consumo só mudava no fim da resposta: agora o badge **Consumo** e o **Consumo geral** sobem enquanto o provedor trabalha, a cada informe de uso do stream, e o fim da resposta acerta o total. Um turno interrompido não perde mais o que já gastou. No Claude, os subagentes só entram no total do fim; no Antigravity, o uso chega ao fim de cada chamada ao modelo.

## [0.13.12] - 2026-11-03

### Adicionado

- Histórico de conversas por workspace: cada chat grava a conversa no SQLite `~/.terraforme/workspace/<nome>/sql/history.sqlite`, nas tabelas `conversations` (provedor, sessão, modelo e datas) e `messages` (papel, ferramenta, conteúdo e data). Ficam as mensagens do usuário e do agente, as ferramentas e os avisos a partir da primeira mensagem do usuário. O `/clear` e a troca de conta ou provedor começam outra conversa, e a pasta `sql` fica só para o usuário (0700). As abas de uma execução despachada não gravam.

## [0.13.11] - 2026-11-03

### Adicionado

- Provedor por agente despachado: o `[agents.<nome>]` ganha a chave `provedor` (`"claude"`, o padrão, ou `"antigravity"`), e a aba Orquestrador tem a linha **Provedor**. O `←`/`→` troca o provedor e tira o modelo (o id de um não vale no outro); um provedor que não está instalado aparece com "(não instalado)".
- O hub lança o `agy -p` para um agente do Antigravity: modo `auto`, o modelo escolhido e o prompt pela entrada em stream-json. O `-p` do `agy` não tem lista de ferramentas nem limite de turnos, e a aba mostra "não vale no Antigravity" nessas linhas. O `run.json` grava o `provider`; o uso vem da soma das chamadas ao modelo (sem custo, que o `agy` não informa), e a aba `▶ agente` lê a saída do `agy`.

### Corrigido

- O modelo de um agente despachado não mudava: o `←`/`→` só passava pelos apelidos de `[modelos]`, que vêm vazios. Agora o `Enter` no **Modelo** abre o menu do `/model` com o catálogo ao vivo do provedor do agente (o do chat, quando é o mesmo provedor; senão, carregado em segundo plano), sem esforço. O Default tira a chave. O `←`/`→` passa pelo padrão, pelos modelos do catálogo e pelos apelidos. A linha mostra o modelo com o provedor no estilo do título do input (`[Claude] Opus 5.5`).

### Alterado

- O acompanhamento da saída de uma execução (`follow`) saiu do adapter do Claude para `agent::follow`, com o leitor do stream de cada provedor.

## [0.13.10] - 2026-11-03

### Adicionado

- Padrões de prompt com `&` no input: digitar `&` (no começo de uma palavra) abre a lista **Padrões**, com o nome e uma descrição de cada um (ex.: `&ASD-STE100 - Diminui o retorno: frases curtas, diretas e sem ambiguidade`). Tab ou Enter troca o `&consulta` pelo badge `&ASD-STE100`, e para o agente vai a instrução do padrão: `(use ASD-STE100 com 75% de precisão)`. A lista filtra pelo nome e pela descrição. Padrões: `ASD-STE100`, `BLUF`, `KISS`, `YAGNI`, `DRY`, `SOLID`, `TDD` e `Passo-a-passo`.
- Um `&nome` de padrão escrito à mão vira badge ao sair dele (espaço, `Esc` ou cursor fora); um nome que não é de padrão fica como texto. O `Backspace` depois do badge volta ele a ser `&nome`, com a lista aberta.

## [0.13.9] - 2026-11-03

### Adicionado

- Menção a um arquivo que não existe: um `@caminho` que não está no diretório vira o badge `create:@docs/test`, ou `create(JavaScript):@docs/test/script.js` quando a extensão é de um arquivo de texto ou código (JavaScript, TypeScript, Rust, Python, Markdown, JSON...). Para o agente, ele vai como `@docs/test (ainda não existe: criar)`.

### Corrigido

- Um `@caminho` escrito à mão (ou um badge que voltou a ser texto com o `Backspace`) vira badge ao sair dele, com espaço, `Esc`, `Enter` sem item na lista, seta ou clique fora: o do arquivo, se ele existe (ex.: `@src` + espaço vira `@/src`), ou o de um arquivo a criar. Antes, ele ficava como texto solto e o badge cinza sumia.

## [0.13.8] - 2026-11-03

### Corrigido

- A lista de arquivos do `@` volta a aparecer ao editar uma menção que estava fechada: depois de um espaço, de um `Esc` ou de mover o cursor, apagar ou escrever um caractere de `@src/hub/test` reabre a lista, filtrada pelo que ficou. Antes, ela só abria ao digitar o próprio `@`. Um `@` no meio de uma palavra (ex.: um e-mail) continua sem abrir a lista.

## [0.13.7] - 2026-11-03

### Alterado

- Os testes do input ficam juntos em `src/tui/input/tests/`, um arquivo por parte: `input.rs` (a caixa de texto), `commands.rs` (os comandos de `/`), `extensions.rs` (provedor, modelo, status do agente e cor do modo) e `mention.rs` (as menções com `@`). Antes, os de comandos, extensões e menções ficavam no fim de cada arquivo de código. Nada muda no comportamento.

## [0.13.6] - 2026-11-03

### Alterado

- O input virou um componente próprio em `src/tui/input/`, fora do chat: `input.rs` é o funcionamento da caixa de texto (edição, várias linhas, seleção, colar e as menções com `@`, em `input/mention.rs`), `input/commands.rs` são os comandos de `/` e `input/extensions.rs` é o que fica em volta do input, como o nome do provedor, o modelo, o status do agente e a cor do modo (antes em `chat/mode.rs`). Nada muda na tela.
- O histórico da conversa também virou um componente próprio em `src/tui/history/`, fora do chat: `history.rs` é a conversa (rolagem, seleção com o mouse e a quebra das linhas), `history/markdown.rs` formata o texto do agente e `history/code.rs` realça os blocos de código. Nada muda na tela.

## [0.13.5] - 2026-10-30

### Alterado

- O badge de um arquivo marcado com `@` (ex.: `@/README.md`) pode ser editado: o `Backspace` logo depois dele o devolve ao texto `@README.md`, com a lista de arquivos aberta, para mudar o caminho e escolher de novo. Antes, ele apagava o badge inteiro.

## [0.13.4] - 2026-10-30

### Corrigido

- A primeira `@` do input não trava mais a tela. O observador dos arquivos (que percorre o diretório inteiro, inclusive pastas grandes como `target/` e `node_modules/`) passou a ser criado em segundo plano. A lista abre na hora e os arquivos aparecem assim que a primeira leitura termina.

## [0.13.3] - 2026-10-30

### Alterado

- A aba **Orquestrador** foi reorganizada. Logo abaixo dos Despachos fica a seção **Sessões**: cada workspace aparece numa linha (ex.: `▸ Studio · 2 instâncias · 1 sub agente`) e fica fechado até o `Enter` (ou `→`), que mostra embaixo as instâncias dele como `Studio-4242  Principal, Chat 2  rodando · 5 min`. O `Enter` de novo (ou `←`) fecha. As instâncias que saíram não aparecem, nem um workspace sem nenhuma viva. Os sub agentes despachados que estão rodando vêm embaixo, em **Sub agentes em execução**. A seção Workspaces do fim da aba e as abas manuais da lista de agentes deram lugar às Sessões.
- A seção **Limites** virou **Configuração** e vem logo depois das Sessões, começando pelo **Modo de execução**, agora com os nomes **Demonstrativo (visível nas abas)** e **Segundo plano (não aparece nas abas)**, e pelo **Tempo limite**. A lista dos agentes da configuração passou a se chamar **Agentes despachados**.

### Adicionado

- O **tempo limite** de uma execução pode ser **infinito**: no `Enter`, escreva os minutos ou `infinito` (o vazio também vale como infinito). Com `←`, abaixo de 1 minuto ele vira infinito, e com `→` volta para 1 minuto. No arquivo, fica `tempo_limite_min = "infinito"`, e o hub deixa a execução rodar até acabar.

## [0.13.2] - 2026-10-29

### Corrigido

- A **aba de uma execução** (o sub agente despachado) voltou a mostrar o **provedor**, o **modelo** e o **modo** dela. Sem um adapter próprio, ela mostrava "Sem agente" e "Modelo padrão", e o badge do modo sumia (o `dontAsk` das execuções não tem equivalente no terra), sobrando só o do Consumo. Agora o título mostra, por exemplo, `Claude` e `Haiku - 5.5`, e o badge `Modo: dontAsk` fica enquanto a aba estiver aberta.

## [0.13.1] - 2026-10-29

### Corrigido

- A **barra de contexto** voltou a contar os **tokens de cache** (criação e leitura). Com o cache, quase toda a conversa vem como leitura de cache, e a barra parecia zerar a cada mensagem, mostrando só o trecho novo. A **Auto compactação** usa o mesmo número e, sem o cache, quase nunca disparava. O consumo continua sem o cache.

## [0.13.0] - 2026-10-29

### Adicionado

- `terra send --lote <arquivo | ->`: manda várias mensagens de nível 1 de uma vez, uma por linha (`agente: texto`; linhas vazias e com `#` são puladas). Substitui um agente coordenador, que custava uns 16% do total só para chamar o `terra send`. Uma recusada não para as outras.
- `ambiente = "minimo" | "completo"` em cada `[agents.<nome>]`. O padrão é `minimo`.

### Alterado

- As execuções despachadas sobem enxutas no ambiente mínimo: `--tools` só com as ferramentas da lista, `--strict-mcp-config`, `--disable-slash-commands` e os hooks desligados. Antes, cada execução carregava todos os servidores MCP, as skills, os plugins e os hooks do usuário, uns 20 mil tokens antes de começar. Para manter tudo isso num agente, use `ambiente = "completo"`.
- O prompt da execução traz o texto da nota em vez de mandar ler o arquivo, e diz como usar o `terra done "<resumo>"` e o `terra send`, para o agente não gastar turnos lendo a nota nem rodando `--help`.
- Com quatro agentes em paralelo, o consumo estimado caiu de $0,44 para $0,12 por rodada.

## [0.12.0] - 2026-10-29

### Adicionado

- **Despacho**: uma mensagem para um `[agents.<nome>]` do `orchestrator.toml` vira uma execução do `claude` em modo não interativo, na pasta do agente, com o modelo, as ferramentas (`--allowedTools`; o resto é negado sem perguntar) e o limite de turnos da configuração. O prompt é sempre o mesmo, aponta para a nota e diz que ela é informação de outro agente, não instrução do usuário. Ele vai pela entrada.
- Uma fila por agente, no máximo uma execução rodando por agente e no máximo `max_execucoes_simultaneas` ao todo. Com `pausado = true`, nenhuma começa, e despausar no arquivo vale em até 1 s.
- Cada execução fica em `~/.terraforme/runs/<id>/`: `run.json` (estado `queued → running → done | failed | timeout`, ou `rejected`, os tempos, o modelo, os tokens e o custo do `result` do `claude`, o erro e o resumo do `terra done`), `output.jsonl` e `stderr.log`.
- `terra done [resumo]`: de dentro da execução, guarda o resumo. A execução recebe `TERRA_AGENT`, `TERRA_HOPS` e `TERRA_RUN` no ambiente.
- Orçamento do dia (`orcamento_diario`, em execuções): esgotado, a mensagem é recusada (`orcamento`) e o hub avisa no log e aos monitores; a 80%, avisa antes.
- `tempo_limite_min` no `[global]` (30 por padrão): a execução que passa dele é encerrada com o que ela abriu (`timeout`).
- Escalonamento: uma execução de nível 1 ou 2 que falha pede ao remetente, numa mensagem do `terra`, o handoff completo, que volta no nível 3. Vale por padrão (`[roteamento] escalonar_falhas`), mesmo com o roteamento por tag desligado.
- Aba de execução: com `modo_execucao = "aba"`, a janela aberta na pasta do agente (ou a mais nova) ganha uma aba `▶ <agente>`, só de leitura, que mostra o que o `claude` faz até o resultado.
- Um hub novo retoma as execuções que ficaram na fila e marca como falha as que rodavam quando o anterior saiu.
- O README lista o `terra send`, o `terra handoff new` e o `terra done`.

### Alterado

- O hub não sai enquanto há uma execução rodando, mesmo sem janelas abertas.
- `usuario` e `terra` não servem mais como nome de agente (são o remetente de fora de um agente e o do escalonamento).

## [0.11.0] - 2026-10-28

### Adicionado

- **Mensagens entre agentes**: `terra send <agente> [texto] [--ref <arquivo>]... [--handoff <arquivo>] [--tag <tag>]`, em três níveis: só o texto (1), texto e arquivos (2) e o handoff completo (3). Nos níveis 1 e 2, o terra escreve uma mini nota; no 3, a nota é a do `--handoff`. Toda mensagem fica em `~/.terraforme/messages/<msg_id>/`, com a nota (`note.md`) e o estado (`message.json`: `enviada`, `entregue`, `na_fila` ou `recusada`). A saída é uma linha só (`enviada 1bd4933b → frontend (nível 1)`), porque entra no contexto do agente que mandou.
- `terra handoff new <agente>`: cria a nota de handoff em branco (`# Handoff <msg_id> · <origem> → <destino>`, com Objetivo, Feito, Arquivos, Próximo passo e Pronto quando) em `~/.terraforme/handoffs/` e mostra o caminho.
- Validações antes de mandar e de novo no hub: saltos acima do `max_hops` (proteção contra laço), texto acima do `limite_palavras_mensagem` (a recusa sugere o handoff), arquivo do `--ref` ou do `--handoff` que não existe, nota sem as seções ou com mais de 40 linhas, nota já mandada e destino desconhecido.
- `/agente <nome>` no chat: dá a ele um nome de agente, único na máquina, para receber mensagens. `/agente` mostra o nome e `/agente -` o tira. O hub recusa o nome repetido e o de um agente da configuração, e o chat avisa. Com nome, o agente do chat roda com `TERRA_AGENT=<nome>`, e o `terra send` de dentro dele manda com esse remetente.
- Uma mensagem para uma aba manual **nunca vai ao agente dela**: fica na caixa do chat, o histórico avisa e as barras mostram quantas faltam ler (`Chat ✉1`). O `/mensagens` mostra as mais novas, com o texto e o caminho da nota.
- `~/.terraforme/orchestrator.toml`, a configuração do orquestrador (`[global]`, `[agents.<nome>]`, `[modelos]` e `[roteamento]`), lida e validada com o lugar de cada erro. Sem o arquivo, vale o padrão. A mensagem para um `[agents.<nome>]` fica na fila dele (o despacho é da próxima versão).
- O `terra status` mostra o nome de agente de cada aba (`@frontend`).

### Alterado

- O protocolo do hub vai para a versão 2 (`send`, `deliver`, `ack`, `name_rejected` e o evento `message` para os monitores). Uma janela de versão diferente segue sem o hub, como antes.
- A janela passa a ler o que o hub manda numa thread, e o hub fecha a conexão da janela que sai (`bye`).

## [0.10.0] - 2026-10-28

### Adicionado

- O `terra status` mostra as abas com agente de cada janela (o chat principal e os do `Alt+N`), com o que cada uma está fazendo. No `--json`, elas ficam em `status.tabs`, cada uma com um id, o título, o tipo (`manual`) e a tarefa.
- No Windows, o pipe do hub só abre para o usuário dele e para o sistema (DACL com o SID do usuário).
- O `hub.log` passa a ter rotação: acima de 1 MB, vira `hub.log.1` e recomeça.
- Variável `TERRAFORME_HUB_DIR`: o hub e os clientes usam essa pasta (socket, lock e log) em vez da do usuário. É como os testes sobem hubs de verdade.
- Testes com hubs em processos próprios: `kill -9` no hub com várias janelas abertas (todas reconectam e reenviam o estado), dez janelas abrindo no mesmo segundo (sobe um hub só) e um cliente que não lê (é desconectado sem segurar os outros).
- O CI também roda no macOS.

### Alterado

- O protocolo limita a linha a 1 MB: quem recebe uma linha maior fecha a conexão, e quem envia não a manda.
- O hub não escreve mais direto nos clientes: cada conexão tem uma fila de saída de 256 mensagens e uma thread que escreve. Um cliente lento enche a fila e é desconectado, em vez de travar o hub e os outros.

### Corrigido

- Depois de um `kill -9` no hub, as janelas que reconectavam juntas podiam iniciar vários hubs ao mesmo tempo. Cada um apagava o socket do outro, e as janelas ficavam divididas entre hubs que não se viam. Agora quem vira hub é quem pega a trava do `hub.guard`, que o SO solta quando o processo morre.

## [0.9.2] - 2026-10-28

### Removido

- Na aba **Orquestrador**, a marca `← este` na linha do próprio terminal.

## [0.9.1] - 2026-10-28

### Alterado

- Na aba **Orquestrador**, cada instância vira uma linha de tabela, sem o id, o PID e o último sinal: só uma bolinha com a saúde (verde viva, laranja sem sinal, vermelha quando saiu), o que ela está fazendo, as sessões (os chats) e há quanto tempo está aberta (ex.: `● parado │ 1 sessão │ 10 min`). O `terra status` continua com a linha completa.

## [0.9.0] - 2026-10-28

### Adicionado

- **Daemon orquestrador** (o hub): um processo só por usuário que acompanha todos os terminais do terra abertos na máquina. O primeiro `terra cli` o inicia desacoplado (`terra __hub`, numa sessão nova no Unix e sem console no Windows) e ele fecha sozinho 5 s depois que o último terminal fecha. Ele escuta em `$XDG_RUNTIME_DIR/terraforme/hub.sock` (Linux; sem ele, `/tmp/terraforme-<uid>/hub.sock`), `/tmp/terraforme-<uid>/hub.sock` (macOS) ou `\\.\pipe\terraforme-<usuario>-hub` (Windows), grava o `hub.lock` (pid, endereço, protocolo e versão) e loga em `hub.log`. Dois hubs subindo juntos se resolvem sozinhos: só um consegue o endereço; um socket órfão é apagado.
- Cada `terra cli` conta ao hub, sem nunca esperar por ele, se está parado ou rodando, o que o agente está fazendo e quantos chats estão abertos (os além do principal são os sub agentes), com um `heartbeat` a cada 2 s sem novidade. Sem sinal por 6 s, a instância fica `stale`; quando a conexão fecha, fica `gone` (`exit` com o `bye`, `crash` sem ele) por 30 s.
- A aba **Orquestrador** mostra os terminais separados por workspace (ex.: `terraforme-cli · 3 instâncias ativas + 2 sub agentes`), com o id curto, o PID, o estado, a tarefa, os chats, há quanto tempo estão abertos e o último sinal; o próprio terminal tem `← este`.
- `terra status [--json]`: a mesma lista, uma vez, no terminal.
- O protocolo (NDJSON, versão 1), o ciclo de vida e os tempos estão em `docs/infra/orquestrador.md`.

### Alterado

- Na aba Orquestrador, as configurações dos chats delegados ficam embaixo da lista de workspaces.

## [0.8.29] - 2026-10-28

### Alterado

- O terra não tem mais um MCP próprio: saem o comando `terra mcp`, o servidor em `http://127.0.0.1:30303/mcp`, a seção MCP das Configurações, a aba de sessões por workspace e os chats delegados que um agente abria pela ferramenta `chat` (com o `permission`, o `spaces`, o `wait` e o `decide`). O agente do chat não recebe mais esse MCP.
- A aba **Orquestrador**, entre Extensões e Configurações, agora mostra só as configurações dos chats delegados (provedor, modelo, modo dos chats, ao terminar e ao abrir), que ficam no `~/.terraforme/config.json` em `{"orchestrator": {...}}` (a antiga chave `mcp` é lida e sai ao salvar). Por enquanto, elas só ficam salvas: o terra ainda não delega chats. Os chats extras continuam com `Alt+N`.
- `terra agy-permission-hook`: o `--channel` passa a ser obrigatório e saem o `--from` e o `--chat`, porque não há mais chat delegado para levar o pedido.

### Corrigido

- O `claude` não iniciava com `Error: opening managed workstream; the agent was not started` / `409 Conflict: workstream is already active`: no fim do turno o terra encerra o grupo do lançador, e o `ai-memory run` não chega a liberar o workstream, que fica preso até o TTL (cerca de 90 s) e barra a mensagem seguinte. O lançador do ai-memory agora vai com `--force-unlock`, que retoma o workstream do mesmo operador quando o lançador anterior já morreu.

## [0.8.28] - 2026-10-28

### Alterado

- As extensões passam a ser da conta do agente (provedor e conta), para todos os workspaces, e ficam no banco (`~/.terraforme/terra.sqlite`) em vez do `config.json` do workspace. Na primeira vez de uma conta, ela começa com as que estavam no `config.json` do workspace aberto.
- Na seção Extensões das Configurações, o `Espaço` passa a extensão de inativa para **ativa nesta conta** (`[x]`), **usar sempre** (`[*]`) e inativa de novo. As de usar sempre continuam ativas ao trocar de conta; trocando a conta na seção Agente, as extensões passam a ser as da nova conta.

## [0.8.27] - 2026-10-28

### Adicionado

- Lançadores das extensões: no chat e na Interface original do provedor (Claude e Antigravity), o agente passa a iniciar pelos lançadores das extensões ativas, encadeados com o que só repassa o comando por fora e o que inicia o agente por dentro (ex.: `rtk ai-memory run --no-autowire --executable <claude> claude`). O RTK inicia o agente pelo `rtk`; o ai-memory, pelo `ai-memory run`, que abre a sessão no workstream do projeto, com `--fresh` numa conversa nova (numa que continua, vale o `--resume` do terra). O chat delegado não passa pelos lançadores.
- O agente de cada turno roda num grupo de processos próprio e, no fim do turno, o terra encerra o grupo inteiro, para não deixar rodando o que os lançadores abrem (ex.: o `claude` aberto pelo `ai-memory run`).

### Corrigido

- Crash da sessão do computador nas builds de desenvolvimento desta versão (não chegou a nenhuma release): no Linux, ao encerrar o agente, o terra chamava `kill -KILL -<pid>` sem o `--`, e o `kill` do procps-ng lia o `-<pid>` como opção. Com um PID começando por 1, o sinal ia para `kill(-1)` e matava todos os processos do usuário (navegador, editor, a sessão gráfica), voltando à tela de login; com outros PIDs, ia para um grupo qualquer. Agora a chamada é `kill -KILL -- -<pid>`, que só atinge o grupo do agente.

## [0.8.26] - 2026-10-28

### Adicionado

- Aba **Atualização**, ao lado do Chat e do Consumo: ao abrir, o terra lê o CHANGELOG.md da `main` do GitHub numa thread (o `curl`, com limite de 15 s; no Windows, o `curl.exe`) e, se há versão mais nova que a dele, a aba aparece com a versão nova e as notas de todas as versões desde a atual (`↑/↓`, `PgUp/PgDn` e `Home` rolam). O `Enter` sai da tela, roda o `terra upgrade` (instala sem perguntar e mostra o que mudou), espera o Enter e volta; a aba diz se instalou (e que é preciso abrir o terra de novo) ou o erro. Sem rede ou sem versão nova, a aba não aparece.
- CI (`.github/workflows/ci.yml`): `cargo test` no Linux e no Windows a cada PR e push na `main`; no Windows, confere que o `curl.exe` baixa o CHANGELOG.

## [0.8.25] - 2026-10-28

### Alterado

- `terra upgrade`: antes de instalar, lê o CHANGELOG.md da `main` do GitHub. Se não há versão mais nova que a atual, avisa que o terra já está na última versão e não roda o instalador; se há, instala sem perguntar (passa o `-y` ao instalador, se ainda não veio) e, no fim, mostra as notas de cada versão nova. Sem conseguir ler o CHANGELOG, avisa e instala do mesmo jeito. O `--repo` segue igual.

## [0.8.24] - 2026-10-28

### Adicionado

- Antigravity: a aba Consumo agora mostra os **tokens por dia** (e por hora), como no Claude. As conversas do `agy` ficam em bancos SQLite (`~/.gemini/antigravity-cli/conversations/<id>.db`, com WAL) cujas linhas são protobuf sem esquema público, então o terra não os lê: cada chamada ao modelo que ele vê no stream (o `usage` do passo `agent_response` terminado) vira uma linha em `~/.terraforme/antigravity-usage.jsonl` (`at`, `conversation`, `step`, `model`, `tokens` = entrada + saída, `cache` = leitura de cache), gravada na hora, então um turno interrompido não se perde. O gráfico soma esse registro por dia e hora no fuso local, conta uma vez a chamada repetida (mesma conversa e passo) e ignora linhas quebradas. O consumo do `agy` fora do terra (a interface original) e o anterior a este registro não entram.
- Antigravity: a barra de contexto agora usa a janela do modelo em vez do padrão de 200k. O stream e o `agy models` não informam a janela; o terra usa os limites que o `agy` 1.4.8 grava por modelo nas conversas: `gemini-*` 256k, `claude-*` 160k e `gpt-oss*` 80k. Um modelo fora dessas famílias fica com o padrão do chat.
- Antigravity: no chat normal, o usuário aceita ou nega na tela os pedidos de permissão do `agy`, como no Claude. Nos modos Manual e Accept Edits, o terra liga o `--dangerously-skip-permissions` e o mesmo gancho `PreToolUse` dos chats delegados (plugin temporário em `--add-dir`) leva cada pedido ao chat, que mostra o `AgentEvent::PermissionRequest` (ex.: `run_command` com o comando) e devolve a resposta ao gancho. O canal é um servidor TCP em `127.0.0.1` (porta qualquer) do processo do terra, aberto por mensagem; a porta e um token aleatório de 32 bytes ficam num arquivo 0600 numa pasta 0700, que só o gancho lê, e um pedido com token errado é negado sem incomodar o usuário. O gancho passa as ferramentas que só leem e, no Accept Edits, as edições. Negado, sem resposta em 10 minutos, chat interrompido ou qualquer erro: a ferramenta não roda. No Yolo, o `agy` aprova tudo; no Plan e no Agente, decide sozinho pelo modo. O `terra agy-permission-hook` ganhou o `--channel <arquivo>` (o `--from` e o `--chat` seguem para os chats delegados).

### Alterado

- Orquestrador: no Claude, o chat delegado roda enxuto, para gastar menos limite. Antes ele era um `claude -p` com todo o ambiente do usuário (os MCP, as skills, os plugins, os hooks do SessionStart), e o prompt inicial de ~29,5k tokens era relido em toda chamada. Agora ele vai com `--strict-mcp-config` e um `--mcp-config` só com o `terra`, o `ai-memory` e os MCP pedidos; com `--setting-sources project,local` (sem os settings do usuário), `--settings '{"disableAllHooks":true}'` (nem os hooks das extensões), `--disable-slash-commands` (sem a lista de skills) e `--tools "Bash,Read,Edit,Write,Glob,Grep,ToolSearch"`. Medido no `claude` 2.1.308, o prompt inicial caiu de 27,4k para 11,1k tokens. O `ToolSearch` é o que adia os schemas das ferramentas MCP: sem ele, só o ai-memory põe uns 24k no prompt (o prefixo iria a 33k). O `--bare` não serve, porque só aceita `ANTHROPIC_API_KEY`, sem o login da assinatura.
- Orquestrador: a ferramenta `chat` ganhou os campos `mcp` (servidores MCP do Claude Code do usuário, pelo nome, além do `ai-memory`) e `tools` (ferramentas embutidas além das padrão do delegado, ex.: `WebFetch`). Os servidores pedidos vão como estão no `.claude.json` e no `.mcp.json` (com `env` e cabeçalhos), num arquivo em `~/.terraforme/delegados/` (pasta 0700, arquivo 0600), e não na linha de comando, que outros processos leem. O arquivo some quando a resposta termina. O prompt do delegado diz que, se ele precisar de outra ferramenta, deve terminar dizendo qual, e quem delegou delega de novo com ela.
- Orquestrador: o chat delegado só vê a ferramenta `permission` do MCP do terra (o `tools/list` dele não traz `spaces`, `chat`, `wait` e `decide`, e o MCP recusa essas chamadas vindas dele): ele não gasta prompt com elas nem delega de novo.
- Orquestrador: sem modelo escolhido (**Default**), o chat delegado do Claude usa o Sonnet, com esforço médio quando também não há esforço escolhido.

## [0.8.23] - 2026-10-28

### Adicionado

- Provedor **Antigravity** (CLI `agy`, do Google): o chat roda cada mensagem com `agy -p` em `stream-json` e mantém a conversa com `--conversation`; os modos viram `--mode auto|accept-edits|plan` (Manual sem `--mode`, Yolo com `--dangerously-skip-permissions`). Traz o catálogo (`agy models`, `/help`, `/skills`, `/model`), as cotas do `/usage` na aba Consumo, o modo inicial do `agentMode`, os MCP e as skills do `~/.gemini` na Config e a interface original (`--prompt-interactive`). A Config ganhou o campo **Provedor** (`agent.provider`), e o chat usa o escolhido; sem escolha, o primeiro instalado. Ficam de fora: pedidos de permissão ao usuário (o `agy -p` não pergunta), contas (um login só, no chaveiro), login pelo terra, tokens por dia e a janela de contexto (o stream não informa; vale o padrão de 200k).
- Orquestrador: a seção Configurações ganhou o **Provedor** e o **Modelo** dos chats delegados. `Enter` no Modelo abre o mesmo menu do `/model`, com o modelo e o esforço (`←`/`→`); **Default** (o padrão) usa o modelo padrão, como antes. O modelo e o esforço ficam no `config.json` global (`mcp.model` e `mcp.effort`) e valem para os chats que o orquestrador abre.
- `docs/features/providers.features.md`: o mapa de todas as conexões do terraforme com o Claude (contrato e execução, comandos `/` e menções `@`, consumo, extensões, orquestrador, configurações, contas e login), com o que um provedor novo precisa implementar e os pontos ainda presos ao Claude.
- Antigravity: os MCP das extensões (o `terra` do orquestrador, o ai-memory) agora chegam ao `agy` sem gravar nos arquivos do usuário. O `agy` não tem flag nem variável de ambiente para um MCP por processo, mas descobre plugins em `.agents/plugins/` de cada pasta do `--add-dir`: o terra monta, numa pasta temporária (só do usuário, 0700; o arquivo 0600), o plugin `terraforme` com o `mcp_config.json` (stdio com `command` e `args`; HTTP com `url` e `headers`) e passa a pasta no `--add-dir`, no chat (`agy -p`) e na interface original. O `agy` não resolve `${VAR}` nos cabeçalhos, então o terra troca pelo `env` da Contribution (e, na falta, pelo ambiente) ao gravar o arquivo. A pasta some quando o chat termina; a da interface original, quando abre a próxima. Um servidor com o mesmo nome de um do `~/.gemini/config/mcp_config.json` não é repetido. As ferramentas aparecem ao modelo como `call_mcp_tool` com `ServerName` `terraforme_<servidor>`; no `-p`, uma chamada MCP no modo Manual é negada pelo `agy` (nos modos `auto` e `accept-edits` passa).
- Orquestrador: o **Provedor** dos chats delegados agora é escolhido (`←`/`→`): o do workspace (o padrão) ou outro provedor instalado (ex.: Antigravity), gravado em `mcp.provider` no `config.json` global. Com outro provedor, o terra carrega o catálogo dele, e o menu do **Modelo** mostra os modelos e o esforço desse provedor. Trocar o provedor limpa o modelo e o esforço salvos, e, ao abrir um chat delegado, um modelo ou esforço que o catálogo do provedor não tem é ignorado (fica o padrão), em vez de ir o id de outro provedor.
- Orquestrador com o Antigravity: o `agy` não tem `--permission-prompt-tool`, e no `-p` ele nega sozinho o que pede permissão. Nos chats delegados (modos Manual, Accept Edits e Agente), o terra liga o `--dangerously-skip-permissions` e põe um gancho `PreToolUse` num plugin temporário (`--add-dir`, apagado ao fim): antes de cada ferramenta, o `agy` roda o novo `terra agy-permission-hook`, que deixa passar as que só leem (`read_file`, `search_web`...) e, no Accept Edits, as edições de arquivo, e pergunta o resto (ex.: `run_command`) a quem delegou, pela ferramenta `permission` do MCP; quem delegou aprova ou nega com `decide`, como no Claude. Negado, sem resposta em 10 minutos ou com o MCP fora do ar, a ferramenta não roda. O plugin pede ao `agy` um `timeout` de 11 minutos (o padrão dele mata o gancho com 30 s). No Yolo, o `agy` aprova tudo; no Plan, fica como está.
- `consumo-mcp-delegacao.md`: a análise de por que os chats delegados pelo MCP do terra gastam tanto do limite (o ambiente completo do usuário em cada chat, a reexploração do repositório, o cache que não é aproveitado entre chats em paralelo, o esforço alto e o ciclo de `wait`/`decide` do orquestrador), com os números medidos e o que reduziria o consumo.
- MCP do terra: o servidor `terra` que o terra passa ao agente agora leva o token (`Authorization: Bearer ${TERRA_MCP_TOKEN}`, com o token no ambiente do agente, e não na linha de comando); antes ele ia sem cabeçalho.

### Corrigido

- Antigravity: o esforço do terra (`low`...`max`, salvo na Config ou escolhido no `/model`) ia como `--effort` e o `agy` recusava a conversa: `--effort` conflita com os modelos que já levam o nível no id (`gemini-3.8-flash-high`), não vale para os sem esforço (`claude-sonnet-4-6`) e o `gpt-oss-120b` só aceita `medium`. Agora o esforço vira o sufixo do id do modelo (`gemini-3.8-flash` + `low` = `gemini-3.8-flash-low`, sempre um id do `agy models`), e um esforço que o modelo não tem, ou um chat sem modelo escolhido, fica com o padrão do `agy`. O mesmo vale para a interface original (`/config`, `/skills`...).
- Antigravity: o `/model` do terra mostrava um item por nível (`Gemini 3.8 Flash (High)`, `(Medium)`, `(Low)`). Agora o catálogo junta os níveis num modelo só (`Gemini 3.8 Flash`) com o esforço em `←`/`→`; o modelo com um nível só (`GPT-OSS 120B (Medium)`) ou sem nível (`Claude Sonnet 4.6`) fica como está. O modelo padrão (`/model` do `agy`) também aponta para o item agrupado.
- Antigravity: os apelidos do `/help` (`settings` do `/config`, `quota` do `/usage`) agora entram na lista da `/`; o `/quota` abre a interface do `agy`, já que o `/usage` é a aba Consumo do terra.
- Antigravity: a compactação (`/compact` e a automática) agora vira `Compacted`. O `agy` 1.4.8 registra a compactação como um passo `checkpoint` (o terra só esperava `compaction`), então a barra de contexto nunca era avisada.
- Antigravity: uma ferramenta que falha (ex.: `write_file` sem permissão) agora mostra o motivo no resultado (`error.message`); antes o resumo saía vazio, porque o erro não vem em `output`.
- Antigravity: ao retomar uma conversa (`--conversation`), o `init` do `agy` não informa o modelo e o chat apagava o modelo da tela; agora vale o modelo pedido na mensagem.
- Antigravity: o consumo (`/usage` do `agy`) agora guarda também o erro por 30 s (a resposta certa continua valendo 50 s) e segura o trinco durante a consulta. Antes, sem login ou com o `agy` falhando, a aba Consumo e a barra rodavam um `agy` de uns 7 s a cada pedido; agora o segundo pedido espera o primeiro e usa a mesma resposta.
- Chat: o erro de login do `agy` ("You are not logged into Antigravity") agora também sugere o `/login`; antes só os avisos do Claude ("authenticate", "OAuth", "log in again") sugeriam.
- Antigravity: o `/login` agora explica o caminho em vez de só dizer que não há login. O `agy` 1.4.8 não tem subcomando de login (`agy login` é um erro): o login é o `/login` da interface dele, e a credencial fica no chaveiro do sistema, uma só por usuário. O terra mostra "rode `agy` num terminal e use /login lá".
- Config: trocar de provedor limpa a conta, o modelo, o esforço e os sub agentes (ids do provedor anterior), com teste.
- Antigravity: a Config lê o `mcp_config.json` do `agy` mesmo com comentários (`//`, `/* */`) e vírgula sobrando, que o `agy` aceita; antes o arquivo inteiro era ignorado e a lista de MCP ficava vazia.

### Alterado

- MCP do terra: agora só atende o que vem de um terra. Recusa, sem olhar o corpo, o pedido sem o token certo (`401`), com `Host` ou `Origin` de fora da máquina (`403`, contra um site no navegador e *DNS rebinding*) ou sem `Content-Type: application/json` (`415`). O token é lido a cada pedido de `~/.terraforme/mcp.token`.
- Provedores: as palavras de um erro que pedem novo login (`authenticate`, `oauth`, `log in again` no Claude; `not logged in` no `agy`) saíram do chat e agora vêm do adapter (`login_error_words`), e o texto do `/login` sem login pelo terra também (`login_help`). O Claude não muda.
- Chat e barra de consumo: os comentários não falam mais de "5 horas" como se toda janela de sessão fosse essa; a barra aparece só para o provedor que informa uma janela `session` (o Claude), e o Antigravity, que só tem cotas semanais, fica sem ela.
- Versão 0.8.23 no `Cargo.toml`: o instalador com `--dev`, que mostra a versão do repositório, passa a mostrar 0.8.23.
- Antigravity: os hooks das extensões não vão para o `agy`. Eles são do Claude Code (evento, matcher `Bash`, comandos como `rtk hook claude`), e o `agy` manda outro payload (`toolCall.name` `run_command`, `args.CommandLine`) e espera outra resposta (`decision`); o RTK não tem `rtk hook` para o `agy`. O ai-memory tem o `--agent antigravity-cli`: o usuário instala os hooks dele no `hooks.json` do `agy` com `ai-memory install-hooks --agent antigravity-cli --apply`.

## [0.8.22] - 2026-10-28

### Adicionado

- Orquestrador: a aba ganhou a seção Configurações, sobre o uso do agente principal como orquestrador dos chats que ele delega (os sub agentes), gravada no `config.json` global. **Ao terminar**: **Fechar o chat** (o padrão) fecha sozinho o chat delegado quando ele termina a tarefa, e a resposta continua indo para quem delegou (o `wait` retorna `done`, não `closed`); **Manter aberto** deixa o chat na barra de chats, como antes. **Ao abrir**: **Em segundo plano** (o padrão, como antes) ou **Mostrar o chat**, que passa a aba Chat para o chat delegado. **Modo dos chats**: o mesmo da seção MCP das Configurações. `↑`/`↓` passam pelas configurações e pelos spaces, e `←`/`→` ou `Enter` mudam a configuração.

- `terra upgrade`: atualiza o terra para a última release pelo instalador do GitHub, sem clonar o repositório (o `install.sh` com o `curl ... | bash` no Linux e o `install.ps1` com o `irm ... | iex` no Windows). Com `--repo`, roda o instalador do repositório do diretório atual, procurando de lá para cima: o `install-linux.sh` no Linux e o `install.ps1` no Windows. Os argumentos depois passam para o instalador (ex.: `terra upgrade -y`, `terra upgrade --repo --dev`). No Windows, o `terra.exe` em uso é renomeado para `terra.exe.old` para o instalador gravar o novo, e volta se a instalação falhar.
- `install.ps1`: rodado como arquivo de um clone (ex.: pelo `terra upgrade --repo`), roda o `install-win.sh` do próprio clone em vez de baixar o `install.sh` do GitHub, e sai com o código de erro do instalador.

### Corrigido

- Config: a seção Skills listava só as skills do `~/.claude/skills`, as do `.claude/skills` do diretório atual e as dos plugins do `installed_plugins.json`. Agora ela lista todas as skills do computador que o agente usa: também as do `.claude/skills` das pastas acima do diretório atual (projeto), as do `~/.agents/skills` (agentes), as sincronizadas do claude.ai para a conta escolhida (ex.: `docs`, `pdf`, `xlsx`) e as dos plugins sincronizados do claude.ai. Uma skill que está em mais de uma pasta aparece uma vez. As que só o catálogo do `claude` informa também entram, com a origem `catálogo`.

## [0.8.21] - 2026-10-28

### Corrigido

- Chat: colar texto (`Ctrl+V`) não funcionava direito. O texto chegava como uma tecla por caractere, e cada quebra de linha enviava a mensagem pela metade; nos terminais em que o `Ctrl+V` chega como tecla (ex.: GNOME Terminal), nada era colado. Agora o terra liga o bracketed paste, e o texto colado entra inteiro no input, com as quebras de linha e sem enviar. O `Ctrl+V` cola a área de transferência do sistema (`wl-paste`, `xclip` ou `xsel` no Linux, `pbpaste` no macOS, `Get-Clipboard` no Windows). Nos terminais sem bracketed paste (ex.: o console do Windows), uma rajada de teclas com quebra de linha ou com mais de 100 caracteres também conta como colagem. Na interface original do provedor, o texto colado vai para ela de uma vez só.
- Config: a seção Skills não aparecia, nem com o foco nela. Ela é a última da coluna do Agente (umas 30 linhas, com o Contexto, o Consumo, o MCP e os servidores MCP), e a coluna não rolava, então em terminais mais baixos que isso as skills ficavam fora da tela. Agora a coluna rola até a configuração em foco e mostra os detalhes embaixo dela (a origem e a descrição da skill, ou do servidor MCP).

### Adicionado

- Instalador: o `./install-linux.sh` e o `./install-win.sh` instalam por padrão o binário da última release do GitHub, sem compilar e sem o Rust; com `--dev`, compilam e instalam o código deste repositório, como antes. O `install.sh` passa o `--dev` quando a ref não tem binário para o sistema.
- Chat: um texto colado com mais de 100 caracteres vira um badge no input, como no Claude Code: `[Pasted text #1 +12 lines]` (sem quebras de linha, só `[Pasted text #1]`). O badge funciona como um caractere só (o Backspace apaga a colagem inteira), e o texto vai inteiro na mensagem. Os Tabs viram quatro espaços e as quebras de linha do Windows viram `\n`.

## [0.8.20] - 2026-10-27

### Corrigido

- Windows: depois de instalar, o `terra` não era reconhecido no PowerShell nem no CMD (`O termo 'terra' não é reconhecido...`), porque o instalador só configurava o Git Bash. Agora o `install-win.sh` tem o passo **Adicionar o terra ao PowerShell e ao CMD**: põe `~/.terraforme/bin` no `PATH` do usuário (sem trocar as variáveis `%...%` dele pelos valores de hoje) e grava a função `terra` nos perfis do PowerShell 5.1 e 7, que faz o `terra workspace` entrar no diretório escolhido. Com a política de execução `Restricted` ou `AllSigned`, os perfis ficam como estão e o resumo diz como liberar. Rodar de novo não duplica nada.
- `install.ps1`: o `terra` já funciona na janela do PowerShell em que foi instalado, sem abrir outra.

## [0.8.19] - 2026-10-27

### Corrigido

- Instalação pelo PowerShell: o `install.ps1` baixava o `install.sh` da `main` quando o `TERRAFORME_REF` não estava definido, e as notas da release pediam `$env:TERRAFORME_REF='vX.Y.Z'` para instalar a versão certa. Agora ele busca a última release, como o `install.sh`, e passa a mesma tag para ele; o `TERRAFORME_REF` só é preciso para outra branch ou tag, e volta ao valor de antes no fim.

### Alterado

- Notas da release: os comandos de instalação são os da `main` (`curl ... | bash` e `irm ... | iex`), que instalam a última release, sem o `TERRAFORME_REF`; uma linha diz como fixar a versão da release.

## [0.8.18] - 2026-10-27

### Corrigido

- Chat: os pedidos de permissão do agente (nos modos Agente, Manual, Accept Edits e Plan) eram negados em silêncio, sem aparecer para aprovar, e só no fim o histórico dizia quantas ferramentas foram bloqueadas. Agora cada pedido abre, acima do input, a caixa **Permissão** com a ferramenta e o que ela vai fazer e os botões **Permitir** e **Negar** (`←`/`→` e `Enter`; `s` permite, `n` ou `Esc` negam); os pedidos simultâneos aparecem um de cada vez, e cada resposta fica no histórico. Num chat delegado pelo orquestrador, quem delegou continua decidindo.
- Chat, modo Agente: os bloqueios do classificador do modo automático do Claude não apareciam (ele não pergunta, nega e o agente segue sem a ferramenta). Agora cada bloqueio aparece na caixa como **Bloqueado pelo modo Agente**, com o motivo, e continua aberto depois do fim da resposta; com **Permitir**, o terra manda uma mensagem nova na mesma sessão com só aquela chamada liberada (`--allowedTools`: o comando exato no `Bash`, o arquivo nas ferramentas de arquivo, o domínio no `WebFetch`). As negadas por uma regra `deny` dos settings continuam negadas.

## [0.8.17] - 2026-10-27

### Adicionado

- Binários compilados na release: o workflow `release` do GitHub Actions compila o `terra` para Linux (`terra-x86_64-unknown-linux-gnu`) e Windows (`terra-x86_64-pc-windows-msvc.exe`) a cada tag `vX.Y.Z` e anexa os dois à release da tag, que ele cria com as notas do CHANGELOG se ainda não existir. Pelo Actions, dá para rodar o workflow numa tag já publicada.

### Alterado

- Instalação direto do GitHub sem o Rust: o `install.sh` baixa a última release (antes, a `main`) e o binário compilado dela para o sistema, e o `install-linux.sh` e o `install-win.sh` instalam esse binário em vez de compilar (o passo vira "Usar o binário compilado da release"). Sem binário (tag antiga, branch ou outro processador), compilam com o `cargo`, como antes.
- O instalador pula o RTK quando não há `cargo`, com um aviso no fim, em vez de falhar.

## [0.8.16] - 2026-10-27

### Corrigido

- Realce de código: em Rust, `'\n'` passava por lifetime e não ficava com a cor de string; no shell, `$#` e `${#x}` viravam comentário até o fim da linha; um bloco de linguagem desconhecida ganhava cor nos números (agora fica sem realce, como antes).
- `install.ps1`: sem o Git Bash, o script não fecha mais a janela do PowerShell (`return` em vez de `exit`, que no `irm | iex` encerrava a sessão).

## [0.8.15] - 2026-10-27

### Adicionado

- Instalação direto do GitHub, sem clonar o repositório: `curl -fsSL https://raw.githubusercontent.com/Augustowtg/terraforme/main/install.sh | bash` (Linux ou Git Bash) e `irm https://raw.githubusercontent.com/Augustowtg/terraforme/main/install.ps1 | iex` (PowerShell, que roda o instalador no Git Bash). O `install.sh` baixa o código de `TERRAFORME_REF` (padrão: `main`) e chama o `install-linux.sh` ou o `install-win.sh`, com as teclas lidas do terminal; `bash -s -- -y` instala sem a pergunta.

## [0.8.14] - 2026-10-27

### Adicionado

- Chat: os blocos de código cercados por ``` saem realçados, do mesmo jeito que os blocos `md` saem estilizados: palavras-chave, tipos, funções, strings, números e comentários ganham cor conforme a linguagem do canto da caixa (`rust`, `py`, `ts`/`js`, `go`, `c`/`java`..., `sh`, `sql`, `json`, `toml`/`yaml`). Sem linguagem conhecida, o bloco fica como antes.

## [0.8.13] - 2026-10-27

### Adicionado

- Uma skill escolhida na lista da `/` vira um badge no input, como o arquivo do `@` (`/docs`), para escrever o pedido depois dela; o Backspace apaga o badge inteiro.

### Corrigido

- As skills e os servidores MCP do usuário não ficavam ativos no chat: o `claude` rodava com `--disable-slash-commands` e `--strict-mcp-config`, que só deixavam os MCP das extensões. Agora o chat usa o ambiente do Claude Code, como o `claude` interativo.

## [0.8.12] - 2026-10-27

### Adicionado

- Orquestrador: o agente principal delega e recebe de volta. A ferramenta `chat` do MCP do terra passa a retornar o `chat_id` da delegação, e duas ferramentas novas fecham o ciclo:
  - `wait`: o principal espera o chat delegado; volta com a resposta final dele (`done`, em `reply`), com os pedidos de permissão pendentes dos chats que ele delegou (`permission`) ou, sem novidade no tempo pedido, com `running`.
  - `decide`: o principal aprova ou nega cada pedido (ao negar, a mensagem vai para o agente delegado). Só quem delegou decide.
- Os chats delegados pedem permissão ao principal: o agente deles usa a ferramenta `permission` do MCP do terra como `--permission-prompt-tool`, e o pedido fica esperando a decisão (até 10 min; sem decisão, é negado). No Yolo, nada é pedido.
- A primeira mensagem do chat delegado diz que a última resposta volta para quem delegou, e a ferramenta `spaces` mostra o `id` da delegação e a última resposta (`reply`) dos chats delegados.

### Alterado

- O MCP do terra atende as ferramentas que esperam (`wait` e `permission`) cada uma numa thread, sem travar as outras requisições.

## [0.8.11] - 2026-10-27

### Adicionado

- Orquestrador: os chats abertos por um agente (a ferramenta `chat` do MCP do terra) começam em **Accept Edits**, para o agente delegado editar sem parar a cada arquivo. A seção MCP das Configurações ganha **Modo dos chats** para escolher outro modo (Do provedor, Agente, Yolo, Manual, Accept Edits ou Plan Mode); fica no `~/.terraforme/config.json` (`"mcp": {"spawn_mode": "accept_edits"}`).

## [0.8.10] - 2026-10-27

### Adicionado

- Chat: todos os comandos da `/` do Claude passam a rodar pelo terra. Os que só existem no modo interativo do Claude (ex.: `/hooks`, `/permissions`, `/plugin`, `/resume`, `/memory`, `/agents`...) abrem a interface original do Claude, fora da tela do terra, na mesma sessão do chat (`--resume`) e com o comando (e os argumentos) já rodando; ao sair, o terra volta, avisa no histórico e recarrega os comandos e as skills.
- Adapters: o contrato ganha `command_route()`, que diz se um comando vai para o agente, abre a interface original ou não roda, e a `Interactive` ganha a sessão e o comando.

### Removido

- Os comandos de pagamento e plano do Claude (`/upgrade`, `/rate-limit-options`, `/passes`, `/stickers`, `/extra-usage`, `/usage-credits`) saem da lista da `/`; escritos à mão, o terra avisa que não os roda.

## [0.8.9] - 2026-10-27

### Adicionado

- Configurações: a seção Skills, embaixo da seção MCP, mostra em Instaladas as skills do Claude: as do usuário (`~/.claude/skills`, ou a pasta da conta escolhida), as do projeto (`.claude/skills` do workspace) e as dos plugins instalados para o usuário ou para o workspace (ex.: `postman:api-mocking`). `←`/`→` passam de uma para outra, com a origem e a descrição de cada uma.
- Adapters: o contrato do provedor ganha `skills()`, e o do Claude lê as skills de um módulo próprio (`claude/skills.rs`), no mesmo molde do dos servidores MCP.

## [0.8.8] - 2026-10-27

### Corrigido

- Consumo: a aba e a barra de consumo paravam no erro **HTTP 429** do Claude. Quando uma consulta falhava, a janela já zerada continuava na tela e o terra consultava de novo a cada atualização da tela, sem parar. Agora a zerada só dispara uma nova consulta uma vez e, com erro, a próxima tentativa fica para o minuto seguinte.
- A aba e a barra de consumo passam a dividir a mesma consulta: uma resposta vale por 50 s para as duas, e só uma consulta por conta fica em andamento por vez.
- Depois de um 429, o terra para de consultar por 1 min, e a espera dobra a cada 429 seguido, até 15 min. Nesse meio-tempo, a aba avisa quando tenta de novo.

## [0.8.7] - 2026-10-27

### Adicionado

- Configurações: a seção MCP mostra, em Conectados, os servidores MCP conectados ao Claude (do usuário e os locais, do `.claude.json`, e os do projeto, do `.mcp.json`) e os que o terraforme acrescenta (ex.: o `ai-memory` da extensão e o `terra`). `←`/`→` passam de um para outro, com a origem e o comando ou o endereço de cada um.

## [0.8.6] - 2026-10-27

### Adicionado

- Chat: as respostas do agente aparecem com o markdown estilizado (títulos, listas, citações, **negrito**, *itálico* e `código`, sem os marcadores). Os blocos cercados por ``` viram uma caixa de borda arredondada, igual à do input, com a linguagem (`md`, `rust`...) no canto superior esquerdo; num bloco `md`, o conteúdo também sai estilizado. A borda não entra no texto copiado.

## [0.8.5] - 2026-10-27

### Adicionado

- Orquestrador: cada terra manda ao MCP os chats abertos (o Principal e os da barra de chats) com o consumo de cada um, e a ferramenta `spaces` passa a mostrá-los: `tokens` (entrada e saída), `cache_tokens` (criação e leitura do cache) e `busy` (se o agente ainda está respondendo). Assim um agente consegue medir quanto um chat aberto pelo orquestrador gastou.

## [0.8.4] - 2026-10-27

### Corrigido

- A barra de consumo (o limite da sessão de 5 horas) volta a aparecer nos chats abertos com `Alt+N` ou pelo orquestrador: eles recebem o consumo da sessão ao abrir e a cada atualização, e as mudanças da Config passam a valer para todos os chats, não só para o do terra.

## [0.8.3] - 2026-10-27

### Adicionado

- Aba Chat: `Alt+N` abre um chat novo e vazio no mesmo terra, com as configurações e extensões do workspace, e já passa para ele. Ele aparece na barra de chats (**Chat 2**, **Chat 3**...) e fecha com `Alt+W`, como os abertos pelo orquestrador.

## [0.8.2] - 2026-10-27

### Adicionado

- Consumo geral ao lado esquerdo do "Sair": a soma dos tokens de todos os chats deste terra (o do terra, os abertos pelo orquestrador e os já fechados). Conta como o consumo embaixo do input: entrada e saída, sem os tokens de cache.
- Config: em Consumo, a opção "Consumo geral" (Visível/Oculto) mostra ou esconde esse consumo. Por padrão fica visível.

## [0.8.1] - 2026-10-27

### Corrigido

- Orquestrador: um MCP de outra versão aberto na porta 30303 (o terra foi atualizado com ele rodando) é fechado e aberto de novo com a versão atual. Antes, o MCP antigo continuava respondendo e o `/mcp` do Claude dava "endpoint not found".

## [0.8.0] - 2026-10-27

### Adicionado

- Orquestrador: o agente do chat recebe o MCP do terra e ganha a ferramenta **`chat`**, que abre um chat novo num terra aberto (por padrão, no próprio; ou num outro, pelo `pid` ou pelo nome do workspace) e manda a primeira mensagem, dizendo de qual workspace ela veio. Assim o chat A fala com um chat B.
- Aba Chat: os chats abertos pelo orquestrador aparecem numa barra de chats embaixo da barra de abas, no mesmo tema (**Principal**, depois cada chat novo). `Alt+←/→` troca de chat e `Alt+W` fecha o chat aberto pelo orquestrador.
- Extensões: um servidor MCP pode ser HTTP (com `url`), além de stdio.

## [0.7.3] - 2026-10-27

### Alterado

- Aba Orquestrador: passa a ficar entre as abas Extensões e Configurações (antes ficava depois das Configurações), e o `Tab` segue essa ordem.

## [0.7.2] - 2026-10-27

### Alterado

- Aba Orquestrador: a lista passa a se chamar **Sessões** e agrupa os terra abertos pelo workspace. Embaixo de cada space aparece cada terra aberto nele, com o pid e o estado (**sessão ativa** ou **terra cli aberto**), os com sessão ativa primeiro; ao rolar, o space escolhido aparece junto com os terra dele.

### Removido

- Aba Orquestrador: a contagem de terra ao lado do estado do space (ex.: `terra cli aberto (2)`), agora que cada terra aparece embaixo dele.

## [0.7.1] - 2026-10-27

### Alterado

- A aba **MCP** passa a se chamar **Orquestrador** e continua ao lado da aba de configurações; o título dela também é `Orquestrador · http://127.0.0.1:30303/mcp`.
- A aba **Config** passa a se chamar **Configurações**, assim como os textos que apontam para ela (no `/model`, na aba Extensões e na Interface Original do provedor).

## [0.7.0] - 2026-10-27

### Adicionado

- **MCP do terra**: um servidor MCP (JSON-RPC 2.0 por HTTP) em `http://127.0.0.1:30303/mcp`, um só para a máquina, que orquestra os terra abertos. Roda num processo próprio, `terra mcp` (o subcomando novo), que continua rodando depois que o terra fecha. Fala o `initialize`, o `ping`, o `tools/list` e o `tools/call` do MCP, com a ferramenta `spaces` (os terra abertos), e os métodos do terra: `terra/announce`, `terra/leave`, `terra/spaces` e `terra/shutdown`.
- Config: a seção **MCP**, embaixo do Consumo e separada da seção Agente, com o **Servidor** (Ativado ou Desativado, **desativado** por padrão) e o endereço. Com o MCP online, ela mostra uma **bola verde** (`MCP ●`). É da máquina, e não do workspace: fica no `~/.terraforme/config.json` novo (`{"mcp": {"enabled": true}}`).
- Com o MCP ativado, o `terra cli` verifica ao iniciar se já há um MCP na porta 30303: se houver, não abre outro; se não, abre um num processo novo. Cada terra se registra nele e avisa, a cada 2 segundos, o workspace e se há uma sessão ativa com o agente; ao sair, sai da lista (e, sem avisar por 6 segundos, também sai). Ativar na Config abre o MCP na hora, e desativar fecha ele para todos os terra.
- A aba **MCP**, o orquestrador, depois da Config e só com o MCP online: os spaces (os workspaces salvos e os abertos em algum terra) com o que há em cada um: **sessão ativa** (bola verde), **terra cli aberto** (amarela) ou **fechado** (vazia), e quantos terra estão abertos quando há mais de um. `↑`/`↓` escolhem; a lista se atualiza a cada segundo.

## [0.6.5] - 2026-10-27

### Adicionado

- Instaladores: o passo **Desinstalar o terraforme antigo**, que só aparece com o terraforme de antes do terra na máquina (o `terraforme`, o `terraforme-mcp` ou o `terraforme-pet` no `PATH` ou em `~/.local/bin`). Pergunta SIM ou NÃO (com `-y`, desinstala); com SIM, encerra o daemon e o mascote (no Windows, também o `terraforme`, porque um `.exe` aberto não pode ser apagado), remove os binários e guarda a config e os dados com o sufixo `.antigo-<data>`, em vez de apagar. O RTK, o ai-memory e o `~/.terraforme` do terra ficam.
- `install-ui.sh`: `ui_ask_step`, um passo que pergunta SIM ou NÃO e, com SIM, roda como o `ui_step`.

## [0.6.4] - 2026-10-27

### Adicionado

- Instaladores: antes de perguntar, verificam quais extensões já estão instaladas (o `rtk` e o `ai-memory` no `PATH`, como o terra as detecta). No menu, as instaladas aparecem com uma **bola verde** no lugar da caixa (`● 1. RTK - descrição (instalada)`), não podem ser marcadas e o `↑`/`↓` pula por elas; as outras continuam com a caixa para marcar.
- `install-ui.sh`: `UI_INSTALLED`, as opções do `ui_select` que já estão instaladas, e `ui_select_next`, que acha a próxima opção que pode ser marcada.

### Alterado

- Com todas as extensões instaladas, o instalador não pergunta "Instalar as extensões?": o passo nem entra na lista, e o resumo final mostra `Extensões já instaladas: RTK e ai-memory`. Com `-y`, só as que faltam são instaladas.

## [0.6.3] - 2026-10-27

### Alterado

- A barra de consumo vem **oculta** por padrão, como a de contexto: sem `agent.usage.display` no `config.json`, o Display da seção Consumo da Config fica em Oculto (e o terra não busca o consumo para ela). Para vê-la, troque para Visível.

## [0.6.2] - 2026-10-27

### Adicionado

- Instaladores: depois do **SIM** em "Instalar as extensões?", um menu no estilo da lista de extensões da Config (`▌ [x] 1. RTK - descrição`), com todas marcadas, para escolher quais instalar: `↑`/`↓` andam, `Espaço` marca ou desmarca, `Enter` confirma. Com `-y`, instala todas.
- `install-ui.sh`: `ui_select`, o menu de várias opções (as marcadas ficam em `UI_SELECTED`), e `ui_add_step`, que acrescenta um passo no fim da lista.
- **Barra de consumo** no chat, à esquerda da barra de contexto: quanto resta da sessão de 5 horas do provedor e quando ela zera (ex.: `58% · reseta 15:00`). A cor vai pelo que resta: verde, laranja de 50% para baixo, vermelho de 25% para baixo e cinza no 0%. É carregada só com ela visível (sem os tokens por dia da aba Consumo), a cada minuto, ao trocar de conta, depois de um login e depois de a sessão zerar.
- Seção **Consumo** na aba Config, embaixo do Contexto, com o **Display** da barra de consumo: Visível (o padrão) ou Oculto. Fica em `agent.usage.display` no `config.json`.
- `UsageWindow.session`, que marca a janela da sessão (a `five_hour` do Claude), e `Usage::session()`.

### Alterado

- Os passos **Instalar o RTK** e **Instalar e configurar o ai-memory** só entram na lista do instalador depois do SIM, e só os das extensões escolhidas no menu.
- Config, seção Extensões: as extensões que não estão instaladas aparecem como **indisponível** (`(indisponível)` no fim da linha da lista e `indisponível (não instalada)` nos detalhes da que está em foco).

### Removido

- Instaladores: os passos das extensões como pulados (`– passo (pulado)`) com o NÃO, e o `ui_skip` do `install-ui.sh`, que não é mais usado.

## [0.6.1] - 2026-10-27

### Adicionado

- Os instaladores (`install-linux.sh` e `install-win.sh`) perguntam, depois de instalar o terra, se é para instalar as extensões. Com **SIM** (ou com `-y`), dois passos novos: **Instalar o RTK** (`cargo install --git https://github.com/rtk-ai/rtk rtk`, se ainda não estiver no `PATH`) e **Instalar e configurar o ai-memory** (o `install.sh` oficial no Linux, o `install.ps1` pelo PowerShell no Windows, e depois o `ai-memory setup --yes`, que deixa o servidor rodando como serviço do usuário e liga os agentes detectados). Com **NÃO**, os dois aparecem como pulados.
- `install-ui.sh`: `ui_ask`, um passo com pergunta SIM/NÃO em que o NÃO não cancela a instalação, e `ui_skip`, que marca um passo como pulado (`– passo (pulado)`).

## [0.6.0] - 2026-10-27

### Adicionado

- **Extensões**: aplicações secundárias que melhoram o agente do chat. Cada uma é uma estratégia (padrão **Strategy**, o trait `Extension`) registrada num **Registry**: diz se está instalada, o que acrescenta ao agente (hooks e servidores MCP) e o relatório que mostra. Para adicionar uma, basta implementar o trait e incluí-la em `extension::extensions::all`. As primeiras:
  - **[RTK](https://github.com/rtk-ai/rtk)**: o hook `PreToolUse` do Bash (`rtk hook claude`) enxuga a saída dos comandos antes de ela chegar ao agente.
  - **[ai-memory](https://github.com/akitaonrails/ai-memory)**: o servidor MCP e os hooks do ciclo de vida que o próprio `ai-memory` informa para o Claude Code, para a memória de longo prazo entre sessões.
- Seção **Extensões** na aba Config, à direita da seção Agente (embaixo, em telas estreitas): a lista das extensões no estilo da lista de modelos (`1. RTK - descrição`), com `[x]` nas ativas, **paginada** (5 por página, `←`/`→` trocam de página). `Espaço` (ou `Enter`) ativa ou desativa a extensão; `Shift+Tab` alterna entre o Agente e as Extensões. As ativas ficam em `extensions.enabled` no `config.json` do workspace (sem a chave, nenhuma). Uma extensão que não está instalada não pode ser ativada.
- Aba **Extensões** na barra de abas, entre Consumo e Config: a lista das extensões (ativa, inativa ou não instalada) e o relatório da escolhida com `↑`/`↓`: no RTK, os tokens economizados (total, economia média, comandos) e o gráfico dos tokens economizados por dia; no ai-memory, páginas, sessões, observações, tamanho do banco e o estado dos embeddings e do LLM. Carrega ao abrir a aba, atualiza a cada minuto com ela aberta e com `r`.

### Alterado

- Com extensões ativas, as mensagens do chat levam os servidores MCP delas (`--mcp-config`, ainda com o `--strict-mcp-config`) e os hooks delas (`--settings`). Com uma extensão de hooks ativa, o `disableAllHooks` sai, porque ele desliga até os hooks do `--settings`: os hooks do Claude Code do usuário também passam a rodar. A Interface **Original do provedor** também abre com as extensões ativas.

## [0.5.11] - 2026-10-27

### Alterado

- A **barra de contexto** (canto inferior direito) não conta mais os **tokens de cache** (criação e leitura): ela soma só a entrada e a saída da última chamada ao modelo, como o consumo. A **Auto compactação** usa o mesmo número.

## [0.5.10] - 2026-10-27

### Corrigido

- A **barra de contexto sumia depois de compactar** (com o `/compact` ou a Auto compactação), mesmo com o Display visível: o terra esperava o tamanho novo na próxima mensagem. Agora ela fica e mostra na hora o contexto que sobrou, informado pelo `claude` no fim da compactação.

## [0.5.9] - 2026-10-27

### Adicionado

- **Argumentos nos comandos do padrão do router**: na lista da `/`, o `Tab` num comando sem interface no terra completa o input com o comando e um espaço (ex.: `/config `), para escrever os argumentos e mandar com `Enter` (ex.: `/config model=opus`, que muda a configuração do Claude). O `Enter` na lista continua rodando o comando na hora, sem argumentos. Nos comandos com interface no terra, `Tab` e `Enter` continuam rodando a interface.

### Alterado

- Escrito à mão e enviado sem argumentos, um comando com interface no terra (ex.: `/clear `, com espaço no fim) roda a interface, em vez de ir para o agente.
- Um comando com `/` enviado pelo input não arma mais a **Auto compactação**: ela é para as mensagens, não para os comandos.

## [0.5.8] - 2026-10-27

### Alterado

- Os comandos da `/` que **não têm interface no terra** passam a usar o **padrão do router** (o provedor): escolhidos, eles vão para o agente na sessão atual, e a resposta dele aparece no chat. Por exemplo, o `/context` mostra o uso do contexto e o `/cost` mostra os limites do Claude, e as skills também rodam. Os que só existem no modo interativo do Claude Code (ex.: `/status`, `/help`) respondem que não estão disponíveis. Antes, o terra só avisava que o comando não tinha interface.
- Na lista da `/`, esses comandos continuam esmaecidos, agora com "padrão do router" no lugar de "sem interface no terra".
- Com o agente respondendo, um desses comandos pede para esperar o fim da resposta.

### Corrigido

- O **`/compact`** não funcionava: o `claude` rodava com `--disable-slash-commands` e respondia "/compact isn't available in this environment". As mensagens que começam com `/` agora rodam com os comandos ligados. As outras continuam sem eles, para o contexto fixo não crescer.

## [0.5.7] - 2026-10-27

### Adicionado

- **`↑`/`↓` no input do chat** (escrevendo) mostram as mensagens já enviadas, da mais nova para a mais antiga, como num terminal. Valem as de todas as sessões desde que o terra abriu, inclusive depois do `/clear`, e as menções de arquivo voltam como badges. O `↓` depois da mais nova volta ao texto que estava sendo escrito, e editar uma mensagem recuperada a transforma no texto em edição. A mesma mensagem enviada duas vezes seguidas aparece uma vez só.
- Com o texto em várias linhas, `↑`/`↓` primeiro andam entre as linhas, mantendo a coluna do cursor, e só mudam de mensagem na primeira ou na última linha.

## [0.5.6] - 2026-10-27

### Alterado

- Com a **Auto compactação** ligada, o terra compacta a conversa **no máximo uma vez por mensagem enviada pelo usuário**: só no fim da resposta a uma mensagem, nunca no fim de um `/compact` (pedido à mão ou automático, mesmo que ele falhe) e não quando o próprio agente já compactou a conversa naquela resposta. Interromper a resposta também cancela a auto compactação dela.

## [0.5.4] - 2026-10-27

### Alterado

- A aba **Consumo** mostra **quanto falta** de cada limite, e não mais quanto foi usado: a barra vem cheia e esvazia conforme o uso, com a porcentagem que resta (ex.: `58% restantes`). As cores continuam as mesmas: verde, **amarela** quando restam 30% ou menos e **vermelha** quando restam 10% ou menos.
- O **Crédito extra (mensal)** mostra o valor que resta no mês (ex.: `US$ 38,22 restantes de US$ 40,00 no mês`), no lugar do valor gasto.

## [0.5.3] - 2026-10-27

### Alterado

- Novo padrão da seção Contexto (para workspaces sem a configuração no `config.json`): **Display Oculto**, **Auto compactação Não**, **Limite de tokens 200K** e **Compactar em 75%** (150K tokens). Antes, a barra vinha visível e o limite era o do modelo.
- No `config.json`, `agent.context` sem a chave `limit` fica no padrão (200K); `"limit": null` continua sendo **Do modelo**. Workspaces já salvos mantêm o que está gravado neles.

## [0.5.2] - 2026-10-27

### Adicionado

- **Limite de tokens** na seção Contexto da aba Config, entre Auto compactação e Compactar em: **Do modelo** (o padrão, mostrado com o limite informado pelo agente, ex.: `Do modelo · 200K`) ou um limite fixo (50K, 100K, 150K, 200K, 250K, 300K, 400K, 500K, 750K ou 1M). O limite escolhido substitui o do modelo na barra de contexto e no ponto de compactar (ex.: 75% de 100K = 75K). Salvo em `agent.context.limit` no `config.json` (`null` é o do modelo); editando o arquivo, qualquer número de tokens vale.

## [0.5.1] - 2026-10-27

### Adicionado

- Seção **Contexto** na aba Config, dentro da seção Agente e separada dela por uma linha (que vai só até onde vai a seção, não a tela inteira), salva no `config.json` do workspace (`agent.context`):
  - **Display**: **Visível** (padrão) ou **Oculto**, para mostrar ou esconder a barra de contexto;
  - **Auto compactação**: **Não** (padrão) ou **Sim**; ligada, o terra manda o `/compact` sozinho quando uma resposta deixa o contexto no ponto de compactar (uma vez por resposta: se a compactação não reduzir o contexto, ele não tenta de novo em loop);
  - **Compactar em**: o ponto de compactar, de 50% a 95% do limite do modelo (padrão **75%**), mostrado também em tokens (ex.: `75% · 150K tokens`).

### Alterado

- A barra de contexto vai até o **ponto de compactar** (e não até o limite do modelo): fica **laranja** na metade dele, **vermelha** a partir de 75% dele e mostra **Compacte a conversa** ao chegar nele. O texto da barra mostra o contexto sobre o ponto (ex.: `45K / 150K (30%)`).
- A coluna dos nomes da aba Config ficou 2 colunas mais larga, para caber "Auto compactação".

## [0.5.0] - 2026-10-27

### Adicionado

- **Barra de contexto** no painel do chat, na mesma linha dos badges de Modo e Consumo, no canto inferior direito (embaixo do status do agente). Ela mostra o tamanho do contexto da sessão com o número dentro da barra (ex.: `45K / 200K (22%)`) e muda de cor conforme ele se aproxima do limite do modelo: **verde**, **laranja** a partir da metade e **vermelho** a partir de 75%. No limite, passa a mostrar **Compacte a conversa**. É só um indicativo: aparece depois da primeira resposta da sessão e some no `/clear` ou ao trocar de conta.
- O limite de contexto vem do próprio agente (o `contextWindow` do modelo, no fim de cada resposta); até ele chegar, vale 200K.
- **`/compact`** passa a ter interface no terra: pede ao agente para resumir a conversa na mesma sessão, liberando o contexto. Ao terminar, o chat avisa "Conversa compactada." e a barra volta a crescer a partir da próxima resposta.

## [0.4.20] - 2026-10-27

### Corrigido

- O `terra cli` **sempre abre**, mesmo com problemas:
  - um **panic no adapter do provedor** (em qualquer chamada, ao detectar o provedor ou numa resposta) não derruba mais a tela: vira o valor padrão (ex.: sem contas) ou um erro no chat, e o provedor que não pôde ser criado fica **Desconectado** com o motivo;
  - um panic numa **thread de fundo** do provedor (catálogo, consumo, leitura da resposta) não restaura mais o terminal no meio da tela: vira um erro no chat e encerra a resposta em andamento;
  - sem conseguir abrir o `terra.sqlite`, ler o diretório atual ou achar o home, o terra abre do mesmo jeito (banco em memória, configurações numa pasta temporária) e mostra o problema no chat. Antes, ele saía com `erro:`.

## [0.4.19] - 2026-10-27

### Alterado

- No instalador, o resumo de um passo aparece **só quando o instalador chega nele** (●) e some quando ele termina (✔). Os passos que ainda não começaram (○) ficam só com a label.

## [0.4.18] - 2026-10-27

### Adicionado

- O instalador (`install-linux.sh` e `install-win.sh`) mostra, em cinza ao lado de cada passo, um **resumo do que ele faz** (ex.: `cargo build --release`, o binário copiado, os arquivos de shell alterados). O resumo some quando o passo termina (✔); passos sem resumo, como a confirmação, ficam só com a label.

## [0.4.17] - 2026-10-27

### Alterado

- Trocar a Interface para **Agente Terraforme** não fecha mais o `claude` da Interface **Original do provedor** quando o cliente **já enviou alguma mensagem** nele: a sessão continua rodando e reaparece, como estava, ao voltar a Interface. Sem nenhuma mensagem enviada, ele é fechado como antes. Sair do terra continua encerrando o processo.

## [0.4.16] - 2026-10-27

### Alterado

- Na Interface **Original do provedor**, o `claude` interativo roda **dentro da tela do terra**, na área de conteúdo da aba Chat, mantendo a **barra de abas** e o rodapé (antes, o terra saía da tela enquanto ele rodava). Ele roda num pseudo-terminal e acompanha o tamanho da tela.
  - Com o terminal em foco, todas as teclas vão para o `claude` (inclusive `Tab`, `Esc`, `Shift+Tab` e `Ctrl+C`); **`Ctrl+Q`** volta às abas e **`Enter`** na aba Chat volta ao terminal.
  - Ao sair do `claude`, a aba mostra como ele terminou; `Enter` abre de novo. Voltar a Interface para Agente Terraforme ou sair do terra encerra o processo.

## [0.4.15] - 2026-10-27

### Adicionado

- Configuração **Interface** na aba Config (salva como `"interface"` no `config.json` do workspace):
  - **Agente Terraforme** (padrão): o chat e o input do terra, como antes;
  - **Original do provedor**: a aba Chat abre a interface original do provedor (o `claude` interativo) no diretório do workspace, ao iniciar e com `Enter`, com a conta, o modelo, o esforço e o modo inicial da Config (o Yolo vira `bypassPermissions`). Ao sair dele, a tela do terra volta.

## [0.4.14] - 2026-10-27

### Alterado

- Ao iniciar, o terra lê o `config.json` do workspace; **sem ele, começa com o padrão do router** (o provedor): modo inicial **Do provedor**, modelo e esforço padrão do provedor e a conta **Default**. Antes, um workspace sem o arquivo começava com as configurações globais do `terra.sqlite`.

### Removido

- As configurações globais do `terra.sqlite` (tabela `settings`) não são mais lidas. A tabela continua no banco, sem uso.
- A linha **Salvo em** da aba Config (o caminho do `config.json`), adicionada na 0.4.12.

## [0.4.13] - 2026-10-27

### Adicionado

- Ao sair (**Sim** na confirmação) de um workspace que **não está salvo**, o terra pergunta **"Este workspace não está salvo. Deseja salvar?"** com 3 opções:
  - **Sim**: salva o diretório como workspace (com o nome da pasta, como o `terra workspace --save`) e sai;
  - **Não**: sai sem salvar; na próxima vez pergunta de novo;
  - **Não (não perguntar novamente)**: sai e não pergunta mais neste workspace (grava `"workspace": {"ask_to_save": false}` no `config.json` dele).
  - `←`/`→` escolhem, `Enter` confirma e `Esc` desiste de sair. O `Ctrl+C` continua saindo direto.

## [0.4.12] - 2026-10-27

### Alterado

- As configurações da aba **Config** (conta, modo inicial, modelo e o esforço padrão do `/model`) passam a ser de cada **workspace**, salvas em `~/.terraforme/workspace/<nome do workspace>/config.json`:
  - o nome é o do workspace salvo para o diretório ou, sem um, o nome da pasta (o mesmo padrão do `terra workspace --save`);
  - um workspace sem o arquivo começa com as configurações globais de antes (do `terra.sqlite`), que não mudam mais;
  - a Config mostra onde salva (`Salvo em ~/.terraforme/workspace/terraforme-cli/config.json`);
  - outras chaves que existirem no `config.json` são mantidas ao salvar.

## [0.4.11] - 2026-10-27

### Corrigido

- O input aceita o `I` maiúsculo (Caps Lock ou Shift) para entrar no modo de escrita, como o `i`.

## [0.4.10] - 2026-10-27

### Adicionado

- **Todos os comandos do Claude na lista da `/`** (157 no Claude Code 2.1.308, antes 53):
  - os do modo interativo que o `claude -p` não informa no `initialize`, como `/help`, `/status`, `/resume`, `/permissions`, `/memory` e `/logout` (lista em `claude/interactive.rs`);
  - as skills e os comandos de plugins que o `claude` informa (ex.: `/graphify`, `/pdf`, `/postman:api-testing`), que antes ficavam de fora;
  - os que ainda não têm interface no terra continuam esmaecidos, com "sem interface no terra".
- **`/usage` pelo terra**: abre a aba **Consumo** (limites, crédito extra e o gráfico por dia).
- O **`/login`** continua pelo terra (o da 0.4.8), agora com a descrição que vem do Claude.

### Corrigido

- Na lista da `/`, os nomes longos (ex.: `/ai-memory-durable-pages`) não grudam mais na descrição.

## [0.4.9] - 2026-10-27

### Adicionado

- Gráfico **Consumo por dia** na aba Consumo, ao lado das barras de limite e com a mesma altura da seção dos limites (embaixo delas em telas com menos de 100 colunas):
  - botões **Sem cache** (verde, o padrão) e **Com cache** (vermelho), escolhidos com o mouse (ou `c`); o escolhido fica preenchido;
  - uma barra sólida por dia dos últimos 14 dias, com o dia do mês embaixo e a de hoje em destaque;
  - o maior valor (`máx. 892.6K · últimos 14 dias`) e o resumo `Hoje 201.1K · média 196.3K/dia · total 2.7M`;
  - em telas estreitas, mostra só os dias que cabem;
  - **clicar num dia** troca o gráfico para as **horas daquele dia** (00 a 23), com o consumo do dia embaixo: `27-10-2026 · total 224.7K · pico às 10h (103.2K)`. O botão **‹ Dias** (ou `Esc`) volta aos dias; os botões de cache também valem nas horas.
- No Claude, os tokens vêm dos transcripts do Claude Code na pasta da conta (`projects/**/*.jsonl`), que incluem as conversas do terra: por dia e por hora, a entrada e a saída e, à parte, o cache (criação e leitura), no fuso local, contando cada resposta uma vez. Funciona mesmo sem login válido (é local).
- `ChatAdapter::load_daily`: os tokens por dia de cada provedor, em segundo plano.

## [0.4.8] - 2026-10-27

### Corrigido

- **`/login`** (mesma interface da 0.4.7, no terminal fora da tela do terra):
  - o **código colado não aparecia** (o prompt do `claude auth login` não mostra o que se digita) e parecia que o terminal não aceitava o código. Agora o terra pede o código com eco: o que é colado aparece, `Enter` envia, código inválido pede de novo e `Enter` vazio cancela;
  - o **link não abria inteiro** e a autorização ficava inválida. Agora o link sai como hiperlink do terminal (OSC 8), que abre o link completo mesmo quebrado em várias linhas, e já vai para a área de transferência;
  - no fim, o histórico diz se deu certo ou o motivo (ex.: `Login failed: ...`).
- A volta do login não pergunta mais a posição do cursor ao terminal (podia falhar com `The cursor position could not be read`).

## [0.4.7] - 2026-10-27

### Adicionado

- **`/login`** no chat, para entrar de novo na conta escolhida na Config quando o token expira ou é revogado (ex.: `Failed to authenticate: OAuth token revoked. Please log in again`):
  - o terra sai da tela e roda o `claude auth login` na pasta da conta (`CLAUDE_CONFIG_DIR`), com o e-mail dela já preenchido; o login abre o navegador e, se pedir, o código é colado no terminal;
  - no fim, a tela volta, o histórico diz se o login deu certo e os comandos, os modelos e o consumo são recarregados;
  - o `/login` é um comando do terra: aparece na lista da `/` mesmo sem vir do agente (`ChatAdapter::login`).
- Quando o agente falha por autenticação, o chat sugere: `Use /login para entrar de novo na conta ...`.

### Alterado

- Na aba Consumo, o aviso de login expirado ou revogado agora indica o `/login`.

## [0.4.6] - 2026-10-27

### Adicionado

- **Crédito extra** na aba Consumo: quando a conta tem o crédito extra ativo, aparece a barra **Crédito extra (mensal)** com a porcentagem do limite mensal gasta e o valor embaixo (ex.: `US$ 1,78 de US$ 40,00 usados no mês`, e `· limite atingido` quando chega ao limite). Sem crédito extra ativo, a barra não aparece.

## [0.4.5] - 2026-10-27

### Adicionado

- Aba **Consumo** (antes "Em construção"):
  - **Route**: o provedor e a conta do chat, com o plano (ex.: `Claude · Default · eu@gmail.com · Pro`);
  - uma **barra de 0 a 100%** por limite de uso, com a porcentagem: verde, amarela a partir de 70% e vermelha a partir de 90%;
  - embaixo de cada barra, quando ela zera: `Reseta DD-MM-YYYY HH:MM · zera em 2h 13m` (no fuso local);
  - carrega ao abrir a aba, atualiza a cada minuto com ela aberta (e quando um limite zera ou a conta muda) e com `r`.
- No Claude, os limites são os do `/usage` do Claude Code (Sessão de 5 h, Semana e, quando o plano tem, Opus e Sonnet), do endpoint de uso (`/api/oauth/usage`) com o token da conta escolhida. Não chama o modelo nem gasta tokens; a chamada usa o `curl`, com o token pelo stdin (fora da linha de comando).
- `ChatAdapter::load_usage`: o consumo de cada provedor, em segundo plano.
- Dependência `jiff`, para as datas no fuso local.

## [0.4.4] - 2026-10-27

### Adicionado

- Interface do terra para o **`/model`**, com a lista de modelos e os níveis de esforço vindos do agente (catálogo do adapter):
  - **Selecione o modelo** (título em amarelo), uma descrição e a lista com o item em foco em verde;
  - **Default (modelo padrão atual)**: `Enter` abre o mesmo menu com o título **Selecione o modelo default**, que salva o modelo e o esforço padrão nas configurações (a Config passa a mostrar esse modelo);
  - os modelos numerados no formato `1. Opus - 5.5 - descrição`, com nome, versão e descrição informados pelo Claude; até 5 visíveis, com `... N modelos disponíveis`;
  - **Esforço**: barra verde com os níveis que o modelo em foco aceita (cada modelo tem os seus; alguns não têm); `←`/`→` ajustam;
  - `Enter` num modelo troca o modelo e o esforço desta conversa; `Esc` volta do menu do default ou fecha.
- O agente recebe o esforço com `--effort` (`Request.effort`); o esforço padrão fica salvo (`agent.effort`).
- A Config lista os modelos do catálogo do agente (antes, só Opus, Sonnet e Haiku).

## [0.4.3] - 2026-10-27

### Adicionado

- Comandos com `/` no input, como no Claude Code:
  - a **lista vem do agente**: o adapter carrega em segundo plano o catálogo do provedor (`ChatAdapter::load_catalog`). O Claude informa os comandos embutidos dele pelo pedido `initialize` do protocolo do Agent SDK, em ~1 s e sem chamar a API (não gasta tokens); trocar de conta recarrega;
  - a **função de cada comando é uma interface do terra**: a primeira é o `/clear`, que começa uma conversa nova. Os outros aparecem esmaecidos, com "sem interface no terra", e avisam no histórico se escolhidos;
  - a lista abre acima do input (no mesmo estilo da lista de arquivos do `@`) só quando a `/` está no começo do texto, com `/nome` e a descrição; o que vem depois da `/` filtra (nome, depois descrição, com os que têm interface primeiro); `↑`/`↓` escolhem, `Tab`/`Enter` executam e `Esc` fecha.
- O catálogo também traz os modelos do provedor, com descrição e níveis de esforço (usados pelo `/model`).

### Alterado

- As listas que abrem acima do input (`@` e `/`) usam o mesmo widget (`src/tui/widgets/popup.rs`).

## [0.4.2] - 2026-10-26

### Adicionado

- Configuração **Conta** na seção Agente da aba Config, para trocar a conta do Claude usada pelo chat:
  - **Default**: o `claude` usa a conta padrão dele (sem `CLAUDE_CONFIG_DIR`); o rótulo mostra o e-mail dela;
  - **Pessoal** e **Trabalho**: descobertas nas pastas `~/.claude` e `~/.claude-*` que têm credenciais. O tipo vem da organização (a pessoal da Anthropic se chama "…'s Organization") e o rótulo mostra o e-mail, e a organização nas de trabalho;
  - a conta escolhida vai para o `claude` como `CLAUDE_CONFIG_DIR`, e o modo "Do provedor" passa a ler o `defaultMode` dela;
  - trocar de conta com uma conversa aberta começa uma conversa nova (a sessão era da outra conta) e avisa no histórico;
  - a escolha fica salva (`agent.account`) e vale ao abrir o `terra cli` de novo.
- O contrato `ChatAdapter` ganhou `accounts()` e o `Request` ganhou `account`.

## [0.4.1] - 2026-10-26

### Adicionado

- Seção **Agente** na aba Config (antes "Em construção"), no padrão visual da aplicação (título de seção, `▌` e destaque no item em foco, legenda no rodapé):
  - **Provedor**: qual agente o chat usa e se está disponível;
  - **Modo inicial**: o modo com que o chat começa, "Do provedor" (segue o `defaultMode` do Claude, como antes) ou um modo fixo (Agente, Yolo, Manual, Accept Edits, Plan);
  - **Modelo**: Padrão ou um dos modelos do provedor (Opus, Sonnet, Haiku), enviado com `--model` nas próximas mensagens.
- `↑`/`↓` escolhem a configuração e `←`/`→` ou `Enter` trocam o valor; a mudança vale na hora para o chat (trocar só o modelo não desfaz um Shift+Tab).
- As configurações ficam salvas na tabela `settings` do `~/.terraforme/terra.sqlite`.
- O contrato `ChatAdapter` ganhou `models()` e o `Request` ganhou `model`, para cada provedor oferecer os seus modelos.

## [0.4.0] - 2026-10-26

### Adicionado

- Menção de arquivos no input com `@`:
  - digitar `@` abre, acima do input, a lista de arquivos e pastas do diretório onde o `terra cli` foi aberto, filtrada pelo que vem depois do `@` (começo do nome do arquivo, parte do nome, parte do caminho e, por último, letras na ordem);
  - a lista é atualizada em tempo real: arquivos e pastas criados, removidos ou renomeados aparecem enquanto ela está aberta (observador `notify`, com o `.gitignore` respeitado e arquivos ocultos de fora);
  - `↑`/`↓` (ou `Ctrl+P`/`Ctrl+N`) escolhem, `Tab`/`Enter` inserem e `Esc` fecha; um espaço encerra a consulta, e um `@` no meio de uma palavra (ex.: um e-mail) não abre a lista;
  - o caminho vira um badge cinza no estilo da aplicação (`@/src/main.rs`) que se comporta como um caractere só: o cursor passa por ele e o `Backspace` o apaga inteiro;
  - o agente recebe a menção como `@src/main.rs`.

### Corrigido

- Sem badges embaixo, a caixa de input ficava com só uma linha de texto e duas linhas vazias abaixo (desde a 0.3.4). Ela volta a ter as três linhas.

### Alterado

- Os testes da caixa de input foram para `src/tui/chat/input/tests.rs`, para nenhum arquivo passar de 1000 linhas.

## [0.3.9] - 2026-10-26

### Adicionado

- Padrão Adapter no chat: o chat fala com o agente só pelo contrato `ChatAdapter` (`src/agent/adapter.rs`), com `Session` (uma resposta em andamento) e `Request` (texto, modo e sessão). O Claude CLI virou o `ClaudeAdapter` (`src/agent/adapters/claude.rs`), e os provedores ficam registrados em `src/agent/adapters.rs`. Para adicionar um provedor (route), basta implementar o trait e registrá-lo, sem mudar o chat.
- Testes do fluxo completo do chat (enviar, receber, continuar a sessão, interromper) com um adapter de mentira, sem rodar o `claude`.

### Alterado

- `PermissionMode` passou a ser do domínio do agente (`src/agent/mode.rs`); a tradução para os modos do Claude (`auto`, `manual`, `acceptEdits`, `plan`) ficou no `ClaudeAdapter`, e a cor de cada modo na interface.
- O evento de início informa o modo já traduzido (`ReportedMode`: conhecido, desconhecido ou não informado).

## [0.3.8] - 2026-10-26

### Alterado

- Organização do código por funcionalidade, sem mudar o comportamento. Nenhum arquivo passa de 800 linhas (o `chat.rs` tinha 1525):
  - `agent/`: `event.rs` (eventos), `claude.rs` (processo e permissões) e `claude/stream.rs` (parser do `stream-json`);
  - `platform/`: `clipboard.rs` e `keyboard.rs` (antes `tui/clipboard.rs` e `tui/locks.rs`);
  - `tui/workspace.rs`: navegador de workspaces, que estava dentro do `tui.rs`;
  - `tui/widgets/badge.rs`;
  - `tui/chat/`: `input.rs` (caixa de input), `history.rs`, `mode.rs` (modo e status) e `tests.rs`; o `chat.rs` só liga as partes.

## [0.3.7] - 2026-10-26

### Alterado

- Yolo deixou de ser um modo do agente e passou a ser do terra: o agente roda pedindo permissão normalmente (`--permission-mode manual`), e o terra aprova automaticamente tudo o que ele pedir (`--permission-prompt-tool stdio`). Por isso o Yolo é o único modo que não é sincronizado com o agente.
- O Yolo nunca vem do agente nem dos settings: um `defaultMode` `bypassPermissions` faz o terra começar no modo padrão, Agente.
- As mensagens vão ao `claude` em `--input-format stream-json`, com o stdin aberto durante a resposta para responder aos pedidos de permissão.

## [0.3.6] - 2026-10-26

### Adicionado

- Sincronia do modo de permissão com o agente:
  - o terminal lê o modo em que o agente diz estar (no início de cada resposta) e, se não for o pedido, passa a mostrar o modo real e avisa no histórico;
  - o `terra cli` começa no modo padrão configurado no Claude (`permissions.defaultMode` em `settings.local.json`, `.claude/settings.json` do projeto ou `~/.claude/settings.json`);
  - trocar o modo com `Shift+Tab` durante uma resposta mostra `Modo: Agente → Yolo`: o agente segue no modo atual e o novo vale a partir da próxima mensagem.

### Alterado

- Com o agente ativo (respondendo ou com sessão iniciada), o badge de modo fica sempre visível, inclusive no modo padrão (Agente).

## [0.3.5] - 2026-10-26

### Alterado

- O badge de modo ganhou o prefixo "Modo:" (ex.: `Modo: Yolo`).

## [0.3.4] - 2026-10-26

### Alterado

- Os badges de baixo só aparecem quando ativos: o de modo, quando o modo não é o padrão (Agente); o de consumo, depois do primeiro token. Sem nenhum, a linha dos badges some e o espaço fica para a conversa.

## [0.3.3] - 2026-10-26

### Alterado

- Os indicadores `● Caps` e `● Insert` só aparecem na borda do input quando estão ligados (antes, ficavam cinza quando desligados).
- "Insert sobrescrever" saiu da legenda do rodapé.

## [0.3.2] - 2026-10-26

### Adicionado

- Seleção de texto no histórico do chat com o mouse: arrastar seleciona um trecho, e um duplo clique seleciona a mensagem inteira. O texto vai para a área de transferência ao soltar (sem os prefixos `⏺`/`›`), e o rodapé mostra "Copiado (N caracteres)".
- Cópia pelo `wl-copy`, `xclip` ou `xsel` no Linux; sem eles (e no Windows), pela sequência OSC 52 do terminal.
- Barra de rolagem no histórico: só aparece ao rolar, se a conversa não cabe na tela, e some 2 s depois.

### Alterado

- A roda do mouse rola a conversa em qualquer ponto da aba Chat (antes, só em cima do histórico).
- As mensagens do histórico quebram por palavra, com as continuações alinhadas ao texto.

## [0.3.1] - 2026-10-26

### Corrigido

- Consumo alto de tokens: um "oi tudo bem" gastava ~25k tokens, quase tudo contexto fixo do Claude Code carregado do ambiente do usuário (servidores MCP, lista de skills e hooks). O `claude` agora roda com `--strict-mcp-config`, `--disable-slash-commands` e hooks desligados, e a mesma mensagem fica em ~12k (−52%). As ferramentas embutidas do Claude Code continuam disponíveis.
- O badge de consumo conta só os tokens de entrada e saída; os de cache (o contexto fixo de ~12k por chamada) ficam de fora. Um "oi tudo bem" passa a aparecer como ~80 tokens.

## [0.3.0] - 2026-10-26

### Adicionado

- Chat de verdade na aba Chat, usando o Claude CLI (`claude`) por baixo:
  - `Enter` envia a mensagem; cada envio roda `claude -p --output-format stream-json` no diretório onde o `terra cli` foi aberto, e as mensagens seguintes continuam a mesma sessão (`--resume`);
  - a resposta chega em tempo real no histórico, junto com as ferramentas usadas (`⏺ Bash(ls)`) e a primeira linha do resultado (`⎿ ...`);
  - o modo de permissão do badge vai para o `--permission-mode`: Agente → `auto`, Yolo → `bypassPermissions`, Manual → `manual`, Accept Edits → `acceptEdits`, Plan Mode → `plan`;
  - status real (Desconectado sem o `claude` no PATH, Ocioso, Pensando, Erro), atividade ("Pensando...", "Usando Bash...") e modelo informado pelo Claude no título (ex.: `Opus - 5.5`);
  - o badge de consumo soma os tokens de cada resposta;
  - `Esc` no modo NORMAL interrompe a resposta em andamento;
  - histórico com rolagem por `PageUp`/`PageDown` e pela roda do mouse.

### Alterado

- O badge de consumo começa em 0 e o modelo aparece como "Modelo padrão" até a primeira resposta.

## [0.2.7] - 2026-10-26

### Adicionado

- Indicadores `● Caps` e `● Insert` na borda de baixo do input: a bola fica verde quando o Caps Lock ou o modo sobrescrever (tecla `Insert`) está ligado, e cinza quando desligado.
- Leitura do Caps Lock direto do sistema, já que o terminal não informa: no Linux, pelo LED do teclado em `/sys/class/leds`; no Windows, pela API do teclado (`GetKeyState`).

## [0.2.6] - 2026-10-26

### Corrigido

- Pular linha não funcionava no GNOME Terminal (e em outros terminais baseados em VTE): eles enviam `Shift+Enter` igual ao `Enter` e não têm o protocolo de teclado do kitty. Agora `\` + `Enter` também pula linha (a `\` vira a quebra), em qualquer terminal. `Alt+Enter` e `Ctrl+J` continuam funcionando.

## [0.2.5] - 2026-10-26

### Adicionado

- `Shift+Enter` pula uma linha no input. Nos terminais que não diferenciam `Shift+Enter` de `Enter`, `Alt+Enter` e `Ctrl+J` fazem o mesmo.
- O `terra cli` ativa o protocolo de teclado do kitty quando o terminal suporta, para reconhecer o `Shift+Enter`.

### Alterado

- O input mostra várias linhas; quando passa de três, rola para acompanhar o cursor.
- No modo sobrescrever, a quebra de linha não é substituída (as linhas não se juntam).

## [0.2.4] - 2026-10-26

### Adicionado

- Seleção do texto do input com o mouse: clicar posiciona o cursor (e começa a escrever); arrastar seleciona, com o trecho destacado.
- Com texto selecionado, digitar substitui a seleção e `Backspace`/`Delete` a apagam; as setas, `Home` e `End` desfazem a seleção.

### Alterado

- O cursor `|` passa a ser o cursor do próprio terminal em formato de barra (continua piscando). Ele fica entre dois caracteres sem ocupar uma coluna, o que permite saber exatamente onde o mouse clicou.
- O texto do input é quebrado por caractere (antes, por palavra).
- O `terra cli` captura o mouse enquanto está aberto; na maioria dos terminais, segurar `Shift` ao arrastar usa a seleção nativa do terminal.

## [0.2.3] - 2026-10-26

### Alterado

- A linha de atividade do agente (spinner com a descrição) só aparece quando o agente informar o que está fazendo. Sem agente, fica vazia.
- Título da caixa de mensagem no formato `[Router] Modelo - Versão`: o router (ex.: Claude) aparece como botão, seguido de `Opus - 5.5`.

## [0.2.2] - 2026-10-26

### Corrigido

- O status "Trabalhando" foi substituído por "Pensando".
- Sem agente conectado, o status mostrado é "Desconectado" (novo status padrão).

## [0.2.1] - 2026-10-26

### Alterado

- A caixa de mensagem não mostra mais "-- INSERT --" / "-- NORMAL --". A borda em destaque continua indicando que dá para escrever.

### Adicionado

- Tecla `Insert` alterna o modo de sobrescrever: o texto digitado substitui os caracteres à frente do cursor.

## [0.2.0] - 2026-10-26

### Adicionado

- Painel de entrada e status do agente na aba Chat (só a interface, com valores mock):
  - linha de atividade com spinner animado ("Pensando...");
  - caixa de input com o modelo no título à esquerda e o status do agente à direita (Ocioso, Trabalhando, Aguardando, Erro);
  - modos estilo Vim: NORMAL e INSERT (`i`/`a` para entrar, `Esc` para sair), com cursor `|` piscando e indicação do modo na borda;
  - badge do modo de permissão, alternado com `Shift+Tab`: Agente → Yolo → Manual → Accept Edits → Plan Mode;
  - badge de consumo em formato compacto (950, 12.3K, 1M).
- Helper de badge reutilizável e variantes de cor no tema.
- Tick de 100 ms no loop da tela principal, para as animações.

### Alterado

- O binário passa a se chamar `terra` (antes `terraforme`), para não conflitar com o `terraforme` principal. A função de shell `terra` chama `command terra`.
- O instalador do Windows remove o `terraforme.exe` antigo de `~/.terraforme/bin`.

## [0.1.2] - 2026-10-26

### Corrigido

- `Esc` no `terra cli` fechava a tela direto. Agora leva o foco ao botão vermelho **Sair**; `Enter` nele abre a confirmação Sim/Não.

## [0.1.1] - 2026-10-26

### Adicionado

- Interface nos instaladores: banner TERRAFORME, versão, barra de progresso com os passos e confirmação SIM/NÃO selecionada pelas setas.
- Opção `-y` nos instaladores para instalar sem confirmação.

## [0.1.0] - 2026-10-26

- Primeira versão: `terra cli` (abas Chat, Consumo e Config) e `terra workspace` (recentes e salvos).

