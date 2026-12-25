// Site de documentação do terra. Sem build: lê os .md do repositório (copiados
// para conteudo/ pelo pages.yml; fora do Pages, do raw do GitHub) e mostra
// cada um numa janela, com o sumário dos títulos à esquerda.
"use strict";

const REPO = "Augustowtg/terraforme";
const RAW = `https://raw.githubusercontent.com/${REPO}/main/`;
const BLOB = `https://github.com/${REPO}/blob/main/`;

const DOCS = {
  leiame: { titulo: "Leia-me", arquivo: "README.md", icone: "doc" },
  novidades: { titulo: "Novidades", arquivo: "CHANGELOG.md", icone: "novidades" },
  orquestrador: { titulo: "Orquestrador", arquivo: "docs/infra/orquestrador.md", icone: "doc" },
  provedores: { titulo: "Provedores", arquivo: "docs/features/providers.features.md", icone: "doc" },
  cli: { titulo: "Notas da CLI", arquivo: "docs/cli/cli.feature.md", icone: "doc" },
};

const ATALHOS = [
  { id: "leiame", rotulo: "Leia-me" },
  { id: "instalar", rotulo: "Instalar o terra", icone: "prompt" },
  { id: "novidades", rotulo: "Novidades" },
  { id: "pasta-docs", rotulo: "Docs", icone: "pasta" },
  { id: "github", rotulo: "GitHub", icone: "github", url: `https://github.com/${REPO}` },
];

const $ = (s, el = document) => el.querySelector(s);
const el = (tag, props = {}, ...filhos) => {
  const e = Object.assign(document.createElement(tag), props);
  e.append(...filhos);
  return e;
};
const icone = (nome) => `icones/${nome}.svg`;

// ---------------------------------------------------------------- arquivos
const cache = new Map();
function carregar(arquivo) {
  if (!cache.has(arquivo)) {
    cache.set(arquivo, buscar(`conteudo/${arquivo}`).catch(() => buscar(RAW + arquivo)));
  }
  return cache.get(arquivo);
}
async function buscar(url) {
  const r = await fetch(url, { cache: "no-cache" });
  if (!r.ok) throw new Error(`${r.status} ${url}`);
  return r.text();
}

// Mesmos ids do GitHub, para os links #secao do README funcionarem.
function slugger() {
  const vistos = new Map();
  return (texto) => {
    const base = texto.toLowerCase().trim()
      .replace(/[^\p{L}\p{N}\s_-]/gu, "")
      .replace(/\s/g, "-");
    const n = vistos.get(base) || 0;
    vistos.set(base, n + 1);
    return n ? `${base}-${n}` : base;
  };
}

function resolver(base, rel) {
  const partes = base.split("/").slice(0, -1);
  for (const p of rel.split("/")) {
    if (p === "..") partes.pop();
    else if (p !== "." && p !== "") partes.push(p);
  }
  return partes.join("/");
}

// ---------------------------------------------------------------- janelas
let topo = 10;
const janelas = new Map();

function abrirJanela(id, { titulo, icone: ic, largura = 760, altura = 520, conteudo, dialogo = false }) {
  if (janelas.has(id)) {
    const j = janelas.get(id);
    mostrar(j);
    return j;
  }
  const no = $("#tpl-janela").content.firstElementChild.cloneNode(true);
  no.dataset.id = id;
  no.setAttribute("aria-label", titulo);
  $(".titulo-icone", no).src = icone(ic);
  $(".titulo-texto", no).textContent = titulo;
  $(".corpo", no).append(conteudo);
  if (dialogo) {
    no.style.resize = "none";
    $(".b-min", no).remove();
    $(".b-max", no).remove();
  }

  const area = $("#area").getBoundingClientRect();
  const n = janelas.size;
  const w = Math.min(largura, area.width - 20);
  const h = Math.min(altura, area.height - 20);
  no.style.width = `${w}px`;
  no.style.height = `${h}px`;
  no.style.left = `${Math.max(4, (area.width - w) / 2 + n * 22 - 40)}px`;
  no.style.top = `${Math.max(4, (area.height - h) / 2 + n * 22 - 40)}px`;

  const tarefa = el("button", { className: "botao", title: titulo },
    el("img", { src: icone(ic), alt: "", width: 16, height: 16 }), el("span", { textContent: titulo }));
  const j = { id, no, tarefa };
  janelas.set(id, j);
  $("#janelas").append(no);
  if (!dialogo) $("#tarefas").append(tarefa);

  tarefa.addEventListener("click", () =>
    !no.hidden && no.classList.contains("foco") ? minimizar(j) : mostrar(j));
  no.addEventListener("pointerdown", () => focar(j));
  $(".b-fechar", no).addEventListener("click", () => fechar(j));
  $(".b-min", no)?.addEventListener("click", () => minimizar(j));
  $(".b-max", no)?.addEventListener("click", () => no.classList.toggle("max"));
  arrastavel(j, dialogo);
  focar(j);
  return j;
}

function arrastavel({ no }, dialogo) {
  const barra = $(".titulo", no);
  barra.addEventListener("dblclick", (e) => {
    if (!dialogo && !e.target.closest("button")) no.classList.toggle("max");
  });
  barra.addEventListener("pointerdown", (e) => {
    if (e.button !== 0 || e.target.closest("button") || no.classList.contains("max")) return;
    const x0 = e.clientX - no.offsetLeft;
    const y0 = e.clientY - no.offsetTop;
    const area = $("#area").getBoundingClientRect();
    barra.setPointerCapture(e.pointerId);
    const mover = (ev) => {
      no.style.left = `${Math.min(Math.max(ev.clientX - x0, 40 - no.offsetWidth), area.width - 40)}px`;
      no.style.top = `${Math.min(Math.max(ev.clientY - y0, 0), area.height - 20)}px`;
    };
    const soltar = () => {
      barra.removeEventListener("pointermove", mover);
      barra.removeEventListener("pointerup", soltar);
    };
    barra.addEventListener("pointermove", mover);
    barra.addEventListener("pointerup", soltar);
  });
}

function focar(j) {
  for (const o of janelas.values()) {
    o.no.classList.toggle("foco", o === j);
    o.tarefa.classList.toggle("ativo", o === j);
  }
  j.no.style.zIndex = ++topo;
}
function mostrar(j) { j.no.hidden = false; focar(j); }
function minimizar(j) {
  j.no.hidden = true;
  j.no.classList.remove("foco");
  j.tarefa.classList.remove("ativo");
  const outra = [...janelas.values()].filter((o) => !o.no.hidden)
    .sort((a, b) => b.no.style.zIndex - a.no.style.zIndex)[0];
  if (outra) focar(outra);
}
function fechar(j) {
  j.no.remove();
  j.tarefa.remove();
  janelas.delete(j.id);
  if (location.hash.slice(1).split("/")[0] === j.id) history.replaceState(null, "", location.pathname);
  const outra = [...janelas.values()].filter((o) => !o.no.hidden).pop();
  if (outra) focar(outra);
}

// ---------------------------------------------------------------- documentos
function abrirDoc(id, secao) {
  const doc = DOCS[id];
  const ja = janelas.get(id);
  if (ja) {
    mostrar(ja);
    if (secao) ja.irPara?.(secao);
    return;
  }

  const arvore = el("nav", { className: "arvore afundado", ariaLabel: "Sumário" });
  const texto = el("article", { className: "conteudo afundado", tabIndex: 0 },
    el("div", { className: "aguarde" },
      el("span", { textContent: `Abrindo ${doc.arquivo}...` }),
      el("div", { className: "progresso afundado" }, el("i"))));
  const estado = el("span", { className: "afundado", textContent: "Carregando..." });
  const posicao = el("span", { className: "afundado", textContent: doc.arquivo });

  const sumario = el("button", { className: "botao ativo", textContent: "Sumário", title: "Mostrar ou esconder o sumário" });
  sumario.addEventListener("click", () => {
    arvore.hidden = !arvore.hidden;
    sumario.classList.toggle("ativo", !arvore.hidden);
  });
  const imprimir = el("button", { className: "botao", textContent: "Imprimir" });
  imprimir.addEventListener("click", () => { focar(janelas.get(id)); print(); });

  const corpo = el("div", { className: "corpo" },
    el("div", { className: "ferramentas" },
      sumario, imprimir,
      el("a", { className: "botao", href: BLOB + doc.arquivo, target: "_blank", rel: "noopener", textContent: "Ver no GitHub" }),
      el("span", { className: "sep" }),
      el("label", { className: "endereco" }, "Endereço",
        el("input", { className: "afundado", readOnly: true, value: `C:\\terra\\${doc.arquivo.replaceAll("/", "\\")}` }))),
    el("div", { className: "explorador" }, arvore, texto),
    el("div", { className: "status" }, estado, posicao));

  const area = $("#area").getBoundingClientRect();
  const j = abrirJanela(id, {
    titulo: `${doc.titulo} - ${doc.arquivo.split("/").pop()}`, icone: doc.icone, conteudo: corpo,
    largura: Math.min(1040, area.width * 0.82), altura: area.height * 0.86,
  });
  j.irPara = (slug) => {
    const alvo = texto.querySelector(`[id="${CSS.escape(slug)}"]`);
    if (alvo) texto.scrollTo({ top: alvo.offsetTop - 8, behavior: "instant" });
  };

  carregar(doc.arquivo).then((md) => {
    texto.innerHTML = marked.parse(md, { gfm: true });
    prepararConteudo(id, doc, texto, arvore);
    const n = texto.querySelectorAll("h2, h3").length;
    estado.textContent = `${n} seções`;
    observarSecao(texto, arvore, posicao);
    if (secao) j.irPara(secao);
  }).catch((erro) => {
    texto.replaceChildren(el("div", { className: "dialogo" },
      el("img", { src: icone("ajuda"), alt: "" }),
      el("div", {},
        el("p", { textContent: `Não foi possível abrir ${doc.arquivo}.` }),
        el("p", { textContent: String(erro.message) }),
        el("a", { href: BLOB + doc.arquivo, target: "_blank", rel: "noopener", textContent: "Abrir no GitHub" }))));
    estado.textContent = "Erro";
  });
}

function prepararConteudo(id, doc, texto, arvore) {
  const slug = slugger();
  const raiz = el("ul");
  let pai = null;
  for (const h of texto.querySelectorAll("h1, h2, h3, h4")) {
    h.id = slug(h.textContent);
    if (h.tagName !== "H2" && h.tagName !== "H3") continue;
    const link = el("a", { href: `#${id}/${h.id}`, textContent: h.textContent, title: h.textContent });
    link.dataset.alvo = h.id;
    const item = el("li", {}, link);
    if (h.tagName === "H2" || !pai) {
      raiz.append(item);
      pai = h.tagName === "H2" ? item : null;
    } else {
      let sub = pai.querySelector("ul");
      if (!sub) pai.append((sub = el("ul")));
      sub.append(item);
    }
  }
  arvore.replaceChildren(raiz);
  if (!raiz.children.length) arvore.hidden = true;

  for (const a of texto.querySelectorAll("a[href]")) {
    const href = a.getAttribute("href");
    if (href.startsWith("#")) {
      a.href = `#${id}/${decodeURIComponent(href.slice(1))}`;
    } else if (/^[a-z]+:/i.test(href)) {
      a.target = "_blank";
      a.rel = "noopener";
    } else {
      const [caminho, ancora] = href.split("#");
      const alvo = resolver(doc.arquivo, caminho);
      const outro = Object.entries(DOCS).find(([, d]) => d.arquivo === alvo);
      if (outro) a.href = `#${outro[0]}${ancora ? `/${ancora}` : ""}`;
      else { a.href = BLOB + alvo + (ancora ? `#${ancora}` : ""); a.target = "_blank"; a.rel = "noopener"; }
    }
  }

  for (const pre of texto.querySelectorAll("pre")) {
    const b = el("button", { className: "botao copiar", textContent: "Copiar" });
    b.addEventListener("click", async () => {
      await navigator.clipboard.writeText(pre.querySelector("code")?.textContent ?? pre.textContent);
      b.textContent = "Copiado";
      setTimeout(() => (b.textContent = "Copiar"), 1500);
    });
    pre.append(b);
  }
}

// Destaca no sumário a seção que está no topo do texto.
function observarSecao(texto, arvore, posicao) {
  const titulos = [...texto.querySelectorAll("h2, h3")];
  const links = new Map([...arvore.querySelectorAll("a")].map((a) => [a.dataset.alvo, a]));
  let atual = null;
  const atualizar = () => {
    const topoTexto = texto.getBoundingClientRect().top + 20;
    let h = titulos[0];
    for (const t of titulos) {
      if (t.getBoundingClientRect().top <= topoTexto) h = t; else break;
    }
    const link = h && links.get(h.id);
    if (link === atual) return;
    atual?.classList.remove("atual");
    link?.classList.add("atual");
    link?.scrollIntoView({ block: "nearest" });
    atual = link;
    if (h) posicao.textContent = h.textContent;
  };
  texto.addEventListener("scroll", atualizar, { passive: true });
  atualizar();
}

// ---------------------------------------------------------------- outras janelas
function abrirInstalar() {
  const copiavel = (cmd) => {
    const b = el("button", { textContent: "[copiar]" });
    b.addEventListener("click", async () => {
      await navigator.clipboard.writeText(cmd);
      b.textContent = "[copiado]";
      setTimeout(() => (b.textContent = "[copiar]"), 1500);
    });
    return [el("span", { className: "cmd", textContent: cmd }), " ", b];
  };
  const linux = "curl -fsSL https://raw.githubusercontent.com/Augustowtg/terraforme/main/install.sh | bash";
  const win = "irm https://raw.githubusercontent.com/Augustowtg/terraforme/main/install.ps1 | iex";
  const pre = el("pre", { className: "terminal", tabIndex: 0 },
    "Instalação direto do GitHub, sem precisar do Rust.\n\n",
    "# Linux ou Git Bash\n$ ", ...copiavel(linux), "\n\n",
    "# Windows (PowerShell; precisa do Git for Windows)\nPS> ", ...copiavel(win), "\n\n",
    "Depois, abra a interface:\n$ ", el("span", { className: "cmd", textContent: "terra cli" }), "\n\n",
    "Detalhes em Leia-me > Instalação.\n\n$ ", el("span", { className: "cursor" }));
  abrirJanela("instalar", { titulo: "Instalar o terra", icone: "prompt", largura: 680, altura: 330, conteudo: pre });
}

function abrirPastaDocs() {
  const lista = el("ul", { className: "afundado pasta-lista" });
  for (const id of ["orquestrador", "provedores", "cli"]) {
    lista.append(el("li", {}, iconeBotao({ id, rotulo: DOCS[id].titulo, icone: "doc" }, () => abrir(id))));
  }
  const corpo = el("div", { className: "corpo" }, lista,
    el("div", { className: "status" }, el("span", { className: "afundado", textContent: "3 objeto(s)" })));
  abrirJanela("pasta-docs", { titulo: "Docs", icone: "pasta", largura: 420, altura: 240, conteudo: corpo });
}

function abrirSobre() {
  const ok = el("button", { className: "botao", textContent: "OK" });
  const corpo = el("div", {},
    el("div", { className: "dialogo" },
      el("img", { src: icone("terra"), alt: "" }),
      el("div", {},
        el("p", {}, el("b", { textContent: "terra" }), ` ${versao || ""}`),
        el("p", { textContent: "CLI para Linux e Windows que salva e alterna diretórios de trabalho e conversa com agentes pelo terminal." }),
        el("p", {}, el("a", { href: `https://github.com/${REPO}/releases/latest`, target: "_blank", rel: "noopener", textContent: "Ver a última release" })))),
    el("div", { className: "acoes" }, ok));
  const j = abrirJanela("sobre", { titulo: "Sobre o terra", icone: "ajuda", largura: 380, altura: 200, conteudo: corpo, dialogo: true });
  ok.addEventListener("click", () => fechar(j));
  ok.focus();
}

function abrir(id) {
  if (DOCS[id]) {
    if (location.hash.slice(1).split("/")[0] === id) rotear();
    else location.hash = id;
  }
  else if (id === "instalar") abrirInstalar();
  else if (id === "pasta-docs") abrirPastaDocs();
  else if (id === "sobre") abrirSobre();
}

// ---------------------------------------------------------------- área de trabalho
function iconeBotao(a, acao) {
  const b = el("button", { className: "icone" },
    el("img", { src: icone(a.icone || DOCS[a.id]?.icone || "doc"), alt: "" }),
    el("span", { textContent: a.rotulo }));
  const toque = matchMedia("(pointer: coarse)").matches;
  b.addEventListener("click", () => {
    document.querySelectorAll(".icone.sel").forEach((o) => o.classList.remove("sel"));
    b.classList.add("sel");
    if (toque) acao();
  });
  b.addEventListener("dblclick", acao);
  b.addEventListener("keydown", (e) => { if (e.key === "Enter") acao(); });
  return b;
}

function montarAreaDeTrabalho() {
  for (const a of ATALHOS) {
    const acao = a.url ? () => window.open(a.url, "_blank", "noopener") : () => abrir(a.id);
    $("#icones").append(el("li", {}, iconeBotao(a, acao)));
  }
  $("#area").addEventListener("pointerdown", (e) => {
    if (!e.target.closest(".icone")) document.querySelectorAll(".icone.sel").forEach((o) => o.classList.remove("sel"));
  });
}

function montarMenu() {
  const menu = $("#menu-iniciar");
  const botao = $("#iniciar");
  const item = (rotulo, ic, acao) => {
    const b = el("button", { role: "menuitem" }, el("img", { src: icone(ic), alt: "" }), rotulo);
    b.addEventListener("click", () => { fecharMenu(); acao(); });
    return el("li", {}, b);
  };
  const link = (rotulo, ic, url) => el("li", {},
    el("a", { role: "menuitem", href: url, target: "_blank", rel: "noopener" }, el("img", { src: icone(ic), alt: "" }), rotulo));
  $("#menu-itens").append(
    item("Leia-me", "doc", () => abrir("leiame")),
    item("Instalar o terra", "prompt", () => abrir("instalar")),
    item("Novidades", "novidades", () => abrir("novidades")),
    item("Docs", "pasta", () => abrir("pasta-docs")),
    el("li", { className: "divisor", role: "separator" }),
    link("Repositório no GitHub", "github", `https://github.com/${REPO}`),
    link("Releases", "github", `https://github.com/${REPO}/releases`),
    link("Abrir uma issue", "github", `https://github.com/${REPO}/issues/new`),
    el("li", { className: "divisor", role: "separator" }),
    item("Sobre o terra", "ajuda", () => abrir("sobre")));

  const fecharMenu = () => {
    menu.hidden = true;
    botao.classList.remove("ativo");
    botao.setAttribute("aria-expanded", "false");
  };
  botao.addEventListener("click", () => {
    const abrirAgora = menu.hidden;
    menu.hidden = !abrirAgora;
    botao.classList.toggle("ativo", abrirAgora);
    botao.setAttribute("aria-expanded", String(abrirAgora));
    if (abrirAgora) $("button, a", menu).focus();
  });
  document.addEventListener("pointerdown", (e) => {
    if (!menu.hidden && !e.target.closest("#menu-iniciar, #iniciar")) fecharMenu();
  });
  document.addEventListener("keydown", (e) => {
    if (e.key === "Escape" && !menu.hidden) { fecharMenu(); botao.focus(); }
  });
}

function relogio() {
  const r = $("#relogio");
  const tic = () => { r.textContent = new Date().toLocaleTimeString("pt-BR", { hour: "2-digit", minute: "2-digit" }); };
  tic();
  setInterval(tic, 15000);
}

let versao = "";
function lerVersao() {
  carregar("CHANGELOG.md").then((md) => {
    const m = md.match(/^## \[(\d+\.\d+\.\d+)\]/m);
    if (m) {
      versao = `v${m[1]}`;
      $("#versao").textContent = versao;
    }
  }).catch(() => {});
}

function rotear() {
  const [id, secao] = decodeURIComponent(location.hash.slice(1)).split("/");
  if (DOCS[id]) abrirDoc(id, secao);
}

montarAreaDeTrabalho();
montarMenu();
relogio();
lerVersao();
addEventListener("hashchange", rotear);
if (!location.hash) location.replace("#leiame");
else rotear();
