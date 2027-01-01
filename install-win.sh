#!/usr/bin/env bash
# Instala o terraforme no Windows. Rode pelo Git Bash.
set -euo pipefail

BEGIN_MARK="# >>> terraforme >>>"
END_MARK="# <<< terraforme <<<"
BIN_DIR="$HOME/.terraforme/bin"
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

# shellcheck source=install-ui.sh
. "$SCRIPT_DIR/install-ui.sh"

UI_ASSUME_YES=0
DEV=0
for arg in "$@"; do
  case "$arg" in
    -y | --yes) UI_ASSUME_YES=1 ;;
    --dev) DEV=1 ;;
  esac
done

REPO="Augustowtg/terraforme"
ASSET="terra-x86_64-pc-windows-msvc.exe"

# O binário: o baixado pelo install.sh (TERRAFORME_BIN), o da última release
# do GitHub ou, com --dev, o compilado deste repositório com o cargo (mesmo
# com o TERRAFORME_BIN).
PREBUILT="${TERRAFORME_BIN:-}"
BUILT="$SCRIPT_DIR/target/release/terra.exe"
RELEASE=""

# A última release: o /releases/latest redireciona para /releases/tag/<tag>.
latest_release() {
  local url
  url="$(curl -fsSLI -o /dev/null -w '%{url_effective}' "https://github.com/$REPO/releases/latest" 2>/dev/null || true)"
  case "$url" in
    */releases/tag/*) echo "${url##*/}" ;;
  esac
}

if [ "$DEV" -eq 1 ]; then
  PREBUILT=""
elif [ -z "$PREBUILT" ]; then
  if [ "$(uname -m)" != "x86_64" ]; then
    echo "erro: a release só tem o binário para x86_64. Para compilar este repositório, use --dev." >&2
    exit 1
  fi
  if ! command -v curl >/dev/null 2>&1; then
    echo "erro: 'curl' não encontrado; é preciso para baixar a release. Para compilar este repositório, use --dev." >&2
    exit 1
  fi
  RELEASE="$(latest_release)"
  if [ -z "$RELEASE" ]; then
    echo "erro: não foi possível achar a última release em github.com/$REPO. Para compilar este repositório, use --dev." >&2
    exit 1
  fi
  PREBUILT="$(mktemp -d)/$ASSET"
fi

if [ "$DEV" -eq 1 ] && ! command -v cargo >/dev/null 2>&1; then
  echo "erro: 'cargo' não encontrado. Instale o Rust em https://rustup.rs, reabra o Git Bash e rode o script de novo." >&2
  exit 1
fi

build() {
  if [ -n "$RELEASE" ]; then
    curl -fsSL -o "$PREBUILT" "https://github.com/$REPO/releases/download/$RELEASE/$ASSET"
    return
  fi
  if [ -n "$PREBUILT" ]; then
    return
  fi
  cargo build --release --manifest-path "$SCRIPT_DIR/Cargo.toml"
}

# Um terra aberto em outro terminal prende o terra.exe: no Windows ele não
# pode ser sobrescrito, mas pode ser renomeado. Ele sai do caminho como
# terra.exe.old (ou -1, -2... se esse também está em uso), e os antigos que
# já foram liberados são apagados.
move_busy_exe() {
  local exe="$1" old n
  rm -f "$exe.old" "$exe.old-"* 2>/dev/null || true
  [ -e "$exe" ] || return 0
  for n in "" $(seq 1 99); do
    old="$exe.old${n:+-$n}"
    if [ ! -e "$old" ]; then
      mv "$exe" "$old"
      return
    fi
  done
}

install_bin() {
  mkdir -p "$BIN_DIR"
  move_busy_exe "$BIN_DIR/terra.exe"
  cp "${PREBUILT:-$BUILT}" "$BIN_DIR/terra.exe"
  # A pasta temporária do binário baixado da release.
  if [ -n "$RELEASE" ]; then
    rm -rf "$(dirname "$PREBUILT")"
  fi
  # Versões anteriores instalavam como terraforme.exe nesta pasta, o que
  # escondia o terraforme principal no PATH.
  rm -f "$BIN_DIR/terraforme.exe"
  ui_note "Binário instalado em $BIN_DIR/terra.exe"
}

# O binário é nativo do Windows: recebe o arquivo temporário em formato
# Windows (cygpath -w) e devolve um path Windows, convertido de volta com
# cygpath -u antes do cd.
BLOCK='export PATH="$HOME/.terraforme/bin:$PATH"

terra() {
  local tmp rc dir
  tmp="$(mktemp)" || return 1
  command terra "$@" --cwd-file "$(cygpath -w "$tmp")"
  rc=$?
  if [ -s "$tmp" ]; then
    dir="$(cygpath -u "$(cat "$tmp")")"
    [ -d "$dir" ] && cd "$dir"
  fi
  rm -f "$tmp"
  return $rc
}'

# Remove um bloco antigo (entre os marcadores) e grava o novo no fim do arquivo.
write_block() {
  local file="$1" body="$2" tmp
  touch "$file"
  tmp="$(mktemp)"
  awk -v b="$BEGIN_MARK" -v e="$END_MARK" '
    $0 == b { skip = 1 }
    !skip   { print }
    $0 == e { skip = 0 }
  ' "$file" >"$tmp"
  printf '%s\n%s\n%s\n' "$BEGIN_MARK" "$body" "$END_MARK" >>"$tmp"
  cat "$tmp" >"$file"
  rm -f "$tmp"
  ui_note "Função 'terra' adicionada em $file"
}

setup_shell() {
  write_block "$HOME/.bashrc" "$BLOCK"

  # O Git Bash abre como login shell e lê o ~/.bash_profile; garante que ele
  # carregue o ~/.bashrc.
  if [ ! -f "$HOME/.bash_profile" ] || ! grep -q '\.bashrc' "$HOME/.bash_profile"; then
    printf '\n[ -f ~/.bashrc ] && . ~/.bashrc\n' >>"$HOME/.bash_profile"
    ui_note "~/.bash_profile agora carrega o ~/.bashrc"
  fi
}

# O terra no PowerShell e no CMD: a pasta do binário no PATH do usuário e a
# função `terra` nos perfis do PowerShell. Cada linha da saída do script vira
# uma nota.
setup_powershell() {
  local out line
  out="$(powershell.exe -NoProfile -ExecutionPolicy Bypass \
    -File "$(cygpath -w "$SCRIPT_DIR/install-powershell.ps1")" \
    -BinDir "$(cygpath -w "$BIN_DIR")")"
  while IFS= read -r line; do
    line="${line%$'\r'}"
    [ -n "$line" ] && ui_note "$line"
  done <<<"$out"
}

# As extensões do agente (Extensões, na Config). O terra passa os hooks e o MCP
# delas ao agente; o RTK só precisa do binário, e o ai-memory, do servidor
# que o `ai-memory setup` deixa rodando ao fazer login.
install_rtk() {
  if command -v rtk >/dev/null 2>&1; then
    ui_note "RTK já instalado: $(rtk --version)"
    return
  fi
  if ! command -v cargo >/dev/null 2>&1; then
    ui_note "${C_YELLOW}aviso: o RTK não foi instalado: ele é compilado com o cargo. Instale o Rust em https://rustup.rs e rode o instalador de novo.${C_RESET}"
    return
  fi
  cargo install --locked --git https://github.com/rtk-ai/rtk rtk
  ui_note "RTK instalado em ~/.cargo/bin/rtk.exe"
}

install_ai_memory() {
  local bin
  bin="$(command -v ai-memory || true)"
  if [ -z "$bin" ]; then
    # O instalador do Windows é em PowerShell e põe o ai-memory no PATH do
    # usuário, que só vale para os terminais abertos depois.
    powershell.exe -NoProfile -ExecutionPolicy Bypass -Command \
      "irm https://github.com/akitaonrails/ai-memory/releases/latest/download/install.ps1 | iex"
    bin="$(cygpath -u "$LOCALAPPDATA")/Programs/ai-memory/ai-memory.exe"
    ui_note "ai-memory instalado em $bin"
  else
    ui_note "ai-memory já instalado: $("$bin" --version)"
  fi
  "$bin" setup --yes
  ui_note "ai-memory configurado: servidor ao fazer login e agentes ligados"
}

install_graphify() {
  if command -v graphify >/dev/null 2>&1; then
    ui_note "Graphify já instalado: $(graphify --version)"
  elif command -v uv >/dev/null 2>&1; then
    uv tool install graphifyy
  elif command -v pipx >/dev/null 2>&1; then
    pipx install graphifyy
  else
    ui_note "${C_YELLOW}aviso: o Graphify não foi instalado: ele precisa do uv ou do pipx. Instale o uv em https://docs.astral.sh/uv e rode o instalador de novo.${C_RESET}"
    return
  fi
  if ! command -v graphify >/dev/null 2>&1; then
    ui_note "${C_YELLOW}aviso: o graphify foi instalado, mas não está no PATH. Abra um novo terminal e rode 'graphify install'.${C_RESET}"
    return
  fi
  graphify install
  ui_note "Graphify configurado: a skill /graphify nos agentes"
}

# O terraforme antigo, o de antes do terra (com o daemon terraforme-mcp e
# o mascote terraforme-pet): os binários dele no PATH ou em ~/.local/bin. O
# terraforme.exe de BIN_DIR é o terra com o nome antigo, que o install_bin
# já remove.
OLD_BINS=(terraforme terraforme-mcp terraforme-pet)
OLD_PATHS=()
for bin in "${OLD_BINS[@]}"; do
  for path in "$(command -v "$bin" || true)" "$HOME/.local/bin/$bin.exe"; do
    if [ -f "$path" ] && [ "$(dirname "$path")" != "$BIN_DIR" ] &&
      ! printf '%s\n' "${OLD_PATHS[@]}" | grep -qxF "$path"; then
      OLD_PATHS+=("$path")
    fi
  done
done

# Guarda uma pasta do terraforme antigo com o sufixo .antigo-<data>, em vez
# de apagar, para dar para voltar.
backup_dir() {
  local dir="$1" backup
  [ -d "$dir" ] || return 0
  backup="$dir.antigo-$(date +%Y%m%d-%H%M%S)"
  mv "$dir" "$backup"
  ui_note "Pasta do terraforme antigo guardada em $backup"
}

# Encerra o terraforme antigo (no Windows, um .exe aberto não pode ser
# apagado), remove os binários e guarda a config e os dados. O RTK, o
# ai-memory, o Graphify e o ~/.terraforme do terra ficam.
uninstall_old_terraforme() {
  local bin path
  for bin in "${OLD_BINS[@]}"; do
    taskkill //F //IM "$bin.exe" >/dev/null 2>&1 || true
  done
  for path in "${OLD_PATHS[@]}"; do
    rm -f "$path"
    ui_note "Removido o terraforme antigo: $path"
  done
  backup_dir "$(cygpath -u "$APPDATA")/terraforme"
  backup_dir "$(cygpath -u "$LOCALAPPDATA")/terraforme"
}

# As extensões que já estão no PATH (como o terra as detecta): 1 para o RTK,
# o ai-memory e o Graphify, na ordem do menu.
EXT_INSTALLED=(0 0 0)
if command -v rtk >/dev/null 2>&1; then EXT_INSTALLED[0]=1; fi
if command -v ai-memory >/dev/null 2>&1; then EXT_INSTALLED[1]=1; fi
if command -v graphify >/dev/null 2>&1; then EXT_INSTALLED[2]=1; fi

# O passo 2 baixa a última release, usa o binário baixado pelo install.sh ou
# compila (--dev).
if [ -n "$RELEASE" ]; then
  BUILD_LABEL="Baixar o binário da release $RELEASE"
  BUILD_SUMMARY="github.com/$REPO; não precisa compilar"
elif [ -n "$PREBUILT" ]; then
  BUILD_LABEL="Usar o binário compilado da release"
  BUILD_SUMMARY="baixado do GitHub; não precisa compilar"
else
  BUILD_LABEL="Compilar em modo release"
  BUILD_SUMMARY="cargo build --release; pode levar alguns minutos"
fi

ui_init "$SCRIPT_DIR" \
  "Confirmar instalação" \
  "$BUILD_LABEL" \
  "Instalar o binário em $BIN_DIR" \
  "Adicionar a função 'terra' ao Git Bash" \
  "Adicionar o terra ao PowerShell e ao CMD"
# A versão mostrada é a da release baixada, e não a deste repositório.
if [ -n "$RELEASE" ]; then UI_VERSION="${RELEASE#v}"; fi

ui_summaries \
  "" \
  "$BUILD_SUMMARY" \
  "copia o binário.exe e remove o antigo terraforme.exe" \
  "~/.bashrc e ~/.bash_profile" \
  "PATH do usuário e perfis do PowerShell"

# O passo do terraforme antigo só aparece se ele estiver na máquina.
if [ "${#OLD_PATHS[@]}" -gt 0 ]; then
  ui_add_step "Desinstalar o terraforme antigo" "encerra e remove terraforme, terraforme-mcp e terraforme-pet"
fi
# Com todas as extensões instaladas, o instalador nem pergunta.
if [ "${EXT_INSTALLED[0]}" -eq 0 ] || [ "${EXT_INSTALLED[1]}" -eq 0 ] || [ "${EXT_INSTALLED[2]}" -eq 0 ]; then
  ui_add_step "Instalar as extensões?" ""
fi

ui_confirm "Instalar o terraforme CLI?" || exit 0
ui_step build
ui_step install_bin
ui_step setup_shell
ui_step setup_powershell
if [ "${#OLD_PATHS[@]}" -gt 0 ]; then
  ui_ask_step "Desinstalar o terraforme antigo (a config fica guardada como .antigo)?" uninstall_old_terraforme
fi
# Os passos das extensões só entram na lista com o SIM, e só os das
# escolhidas no menu; as já instaladas aparecem nele com a bola verde.
if [ "${EXT_INSTALLED[0]}" -eq 1 ] && [ "${EXT_INSTALLED[1]}" -eq 1 ] && [ "${EXT_INSTALLED[2]}" -eq 1 ]; then
  ui_note "Extensões já instaladas: RTK, ai-memory e Graphify"
elif ui_ask "Instalar as extensões (RTK, ai-memory e Graphify)?"; then
  UI_INSTALLED=("${EXT_INSTALLED[@]}")
  ui_select "Quais extensões instalar?" \
    "RTK - filtra e comprime a saída dos comandos antes de ela chegar ao agente" \
    "ai-memory - memória de longo prazo entre sessões e agentes" \
    "Graphify - grafo de conhecimento do projeto, que o agente consulta antes de ler os arquivos"
  if [ "${UI_SELECTED[0]}" -eq 1 ]; then
    ui_add_step "Instalar o RTK" "cargo install --git https://github.com/rtk-ai/rtk rtk"
  fi
  if [ "${UI_SELECTED[1]}" -eq 1 ]; then
    ui_add_step "Instalar e configurar o ai-memory" "install.ps1 do GitHub e ai-memory setup"
  fi
  if [ "${UI_SELECTED[2]}" -eq 1 ]; then
    ui_add_step "Instalar e configurar o Graphify" "uv tool install graphifyy e graphify install"
  fi
  if [ "${UI_SELECTED[0]}" -eq 1 ]; then ui_step install_rtk; fi
  if [ "${UI_SELECTED[1]}" -eq 1 ]; then ui_step install_ai_memory; fi
  if [ "${UI_SELECTED[2]}" -eq 1 ]; then ui_step install_graphify; fi
fi
ui_finish "Pronto! Abra um terminal novo (Git Bash, PowerShell ou CMD) para usar: terra workspace"
