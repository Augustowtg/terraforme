// Site de documentação do terra. Sem build: lê os .md do repositório (copiados
// para conteudo/ pelo pages.yml; fora do Pages, do raw do GitHub) e mostra um
// por vez, com o sumário dos títulos no menu lateral.
"use strict";

const REPO = "Augustowtg/terraforme";
const RAW = `https://raw.githubusercontent.com/${REPO}/main/`;
const BLOB = `https://github.com/${REPO}/blob/main/`;

const DOCS = {
  leiame: { titulo: "Leia-me", arquivo: "README.md" },
  instalar: { titulo: "Instalar o terra" },
  novidades: { titulo: "Novidades", arquivo: "CHANGELOG.md" },
  orquestrador: { titulo: "Orquestrador", arquivo: "docs/infra/orquestrador.md" },
  provedores: { titulo: "Provedores", arquivo: "docs/features/providers.features.md" },
  cli: { titulo: "Notas da CLI", arquivo: "docs/cli/cli.feature.md" },
};

const $ = (s) => document.querySelector(s);
const el = (tag, props = {}, ...filhos) => {
  const e = Object.assign(document.createElement(tag), props);
  e.append(...filhos);
  return e;
};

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

// ---------------------------------------------------------------- páginas
const LINUX = `curl -fsSL https://raw.githubusercontent.com/${REPO}/main/install.sh | bash`;
const WINDOWS = `irm https://raw.githubusercontent.com/${REPO}/main/install.ps1 | iex`;
const INSTALAR = `
# Instalar o terra

Direto do GitHub, sem clonar o repositório e sem precisar do Rust.

## Linux ou Git Bash

\`\`\`bash
${LINUX}
\`\`\`

## Windows (PowerShell)

Precisa do Git for Windows, que roda o instalador.

\`\`\`powershell
${WINDOWS}
\`\`\`

## Depois

Abra a interface com \`terra cli\`. Para atualizar, \`terra upgrade\`.

Os detalhes (instalar sem perguntar, outra versão, compilar do código) estão no [Leia-me](README.md#instalação).
`;

let atual = null;

async function mostrar(id, secao) {
  const doc = DOCS[id];
  if (atual !== id) {
    atual = id;
    document.querySelectorAll("#docs a").forEach((a) => a.classList.toggle("atual", a.dataset.id === id));
    document.title = `${doc.titulo} — terra`;
    $("#fonte").href = BLOB + (doc.arquivo || "README.md");
    const texto = $("#texto");
    texto.className = id === "instalar" ? "instalar" : "";
    texto.replaceChildren(el("p", { className: "aguarde", textContent: `Carregando ${doc.arquivo || doc.titulo}` }));
    try {
      const md = doc.arquivo ? await carregar(doc.arquivo) : INSTALAR;
      if (atual !== id) return;
      texto.innerHTML = marked.parse(md, { gfm: true });
      preparar(doc.arquivo || "README.md", texto);
    } catch (erro) {
      texto.replaceChildren(
        el("h1", { textContent: "Ops!" }),
        el("p", { textContent: `Não foi possível abrir ${doc.arquivo}. (${erro.message})` }),
        el("p", {}, el("a", { href: BLOB + doc.arquivo, textContent: "Abrir no GitHub" })));
      $("#secoes").replaceChildren();
      return;
    }
  }
  const alvo = secao && document.getElementById(secao);
  if (alvo) alvo.scrollIntoView({ behavior: "instant" });
  else if (!secao) scrollTo(0, 0);
}

function preparar(arquivo, texto) {
  const slug = slugger();
  const raiz = $("#secoes");
  raiz.replaceChildren();
  let pai = null;
  for (const h of texto.querySelectorAll("h1, h2, h3, h4")) {
    h.id = slug(h.textContent);
    if (h.tagName !== "H2" && h.tagName !== "H3") continue;
    const item = el("li", {}, el("a", { href: `#${atual}/${h.id}`, textContent: h.textContent }));
    item.firstChild.dataset.alvo = h.id;
    if (h.tagName === "H2" || !pai) {
      raiz.append(item);
      pai = h.tagName === "H2" ? item : null;
    } else {
      let sub = pai.querySelector("ul");
      if (!sub) pai.append((sub = el("ul")));
      sub.append(item);
    }
  }
  $("#sumario").hidden = !raiz.children.length;

  for (const a of texto.querySelectorAll("a[href]")) {
    const href = a.getAttribute("href");
    if (href.startsWith("#")) {
      a.href = `#${atual}/${decodeURIComponent(href.slice(1))}`;
    } else if (/^[a-z]+:/i.test(href)) {
      a.target = "_blank";
      a.rel = "noopener";
    } else {
      const [caminho, ancora] = href.split("#");
      const alvo = resolver(arquivo, caminho);
      const outro = Object.entries(DOCS).find(([, d]) => d.arquivo === alvo);
      if (outro) a.href = `#${outro[0]}${ancora ? `/${ancora}` : ""}`;
      else { a.href = BLOB + alvo + (ancora ? `#${ancora}` : ""); a.target = "_blank"; a.rel = "noopener"; }
    }
  }

  // O doc da CLI ainda diz "Em construção": ganha a faixa de obras da época.
  for (const p of texto.querySelectorAll("p")) {
    if (p.textContent.trim().toLowerCase() === "em construção") {
      p.replaceWith(el("div", { className: "obras" }, el("span", { textContent: "EM CONSTRUÇÃO" })));
    }
  }

  for (const pre of texto.querySelectorAll("pre")) {
    const b = el("button", { className: "copiar", textContent: "Copiar" });
    b.addEventListener("click", async () => {
      await navigator.clipboard.writeText(pre.querySelector("code")?.textContent ?? pre.textContent);
      b.textContent = "Copiado!";
      setTimeout(() => (b.textContent = "Copiar"), 1500);
    });
    pre.append(b);
  }
  observarSecao(texto);
}

// Destaca no sumário a seção que está no topo da tela.
let observador;
function observarSecao(texto) {
  observador?.disconnect();
  const links = new Map([...document.querySelectorAll("#secoes a")].map((a) => [a.dataset.alvo, a]));
  const visiveis = new Set();
  observador = new IntersectionObserver((entradas) => {
    for (const e of entradas) e.isIntersecting ? visiveis.add(e.target) : visiveis.delete(e.target);
    const primeiro = [...visiveis].sort((a, b) => a.offsetTop - b.offsetTop)[0];
    if (!primeiro) return;
    links.forEach((a) => a.classList.remove("atual"));
    links.get(primeiro.id)?.classList.add("atual");
  }, { rootMargin: "0px 0px -70% 0px" });
  texto.querySelectorAll("h2, h3").forEach((h) => observador.observe(h));
}

// ---------------------------------------------------------------- início
function montarMenu() {
  for (const [id, doc] of Object.entries(DOCS)) {
    const a = el("a", { href: `#${id}`, textContent: doc.titulo });
    a.dataset.id = id;
    $("#docs").append(el("li", {}, a));
  }
}

function lerNovidade() {
  carregar("CHANGELOG.md").then((md) => {
    const m = md.match(/^## \[(\d+\.\d+\.\d+)\] - (\S+)\s+###\s+\S+\s+- (.+)$/m);
    if (!m) return;
    const [, versao, data] = m;
    const resumo = m[3].replace(/[`*]/g, "").replace(/\s*\(#\d+[^)]*\)\.?$/, "").split(/(?<=\.)\s/)[0];
    $("#versao").textContent = `terra v${versao}`;
    $("#novidade").replaceChildren(
      `*** NOVO! v${versao} (${data.split("-").reverse().join("/")}): ${resumo} *** `,
      el("a", { href: "#novidades", textContent: "veja todas as novidades" }), " ***");
  }).catch(() => { $("#novidade").textContent = "*** Bem-vindo à documentação do terra! ***"; });
}

function rotear() {
  const [id, secao] = decodeURIComponent(location.hash.slice(1)).split("/");
  if (DOCS[id]) mostrar(id, secao);
  else if (!id) mostrar("leiame");
}

montarMenu();
if (matchMedia("(max-width: 760px)").matches) $("#sumario").open = false;
lerNovidade();
addEventListener("hashchange", rotear);
rotear();
