//! Diagramas Mermaid (`flowchart`/`graph`) desenhados no próprio terminal:
//! cada nó vira uma caixa (retângulo, arredondada ou decisão, cada uma com
//! a sua cor) e as ligações viram linhas com `▼`, camada por camada, de cima
//! para baixo. As ligações que voltam (laços) ficam listadas embaixo.
//! shortcut: `LR`/`RL` também saem de cima para baixo, subgraph, estilos e
//! os outros tipos de diagrama são ignorados; tratar se fizerem falta.

use ratatui::style::{Modifier, Style};
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

use super::Glyph;
use crate::theme::{self, Variant};

#[derive(Debug, Clone, Copy, PartialEq)]
enum Shape {
    Rect,
    Round,
    Decision,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Stroke {
    Solid,
    Dotted,
    Thick,
}

#[derive(Debug)]
struct Node {
    id: String,
    label: String,
    shape: Shape,
}

#[derive(Debug)]
struct Edge {
    from: usize,
    to: usize,
    label: String,
    stroke: Stroke,
    arrow: bool,
}

#[derive(Debug, Default)]
struct Graph {
    nodes: Vec<Node>,
    edges: Vec<Edge>,
}

/// Abertura, fechamento e forma de cada nó (`A[x]`, `A(x)`, `A{x}`...); as
/// de dois caracteres vêm antes das de um.
const SHAPES: [(&str, &str, Shape); 11] = [
    ("([", "])", Shape::Round),
    ("((", "))", Shape::Round),
    ("[(", ")]", Shape::Round),
    ("[[", "]]", Shape::Rect),
    ("{{", "}}", Shape::Decision),
    ("[/", "]", Shape::Rect),
    ("[\\", "]", Shape::Rect),
    ("[", "]", Shape::Rect),
    ("(", ")", Shape::Round),
    ("{", "}", Shape::Decision),
    (">", "]", Shape::Rect),
];

/// As linhas do diagrama em até `width` colunas; `None` se não for um
/// fluxograma ou se não couber (aí o bloco fica como código).
pub(super) fn draw(lines: &[&str], width: usize) -> Option<Vec<Vec<Glyph>>> {
    let graph = parse(lines)?;
    let plan = Plan::new(&graph);
    (3..=24)
        .rev()
        .find_map(|cap| render(&graph, &plan, cap, width))
}

fn parse(lines: &[&str]) -> Option<Graph> {
    let mut statements = lines
        .iter()
        .filter(|l| !l.trim_start().starts_with("%%"))
        .flat_map(|l| l.split(';'))
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let kind = statements.next()?.split_whitespace().next()?;
    if kind != "graph" && kind != "flowchart" {
        return None;
    }
    let mut graph = Graph::default();
    for s in statements {
        let first = s.split_whitespace().next().unwrap_or("");
        let skip = [
            "subgraph",
            "end",
            "classDef",
            "class",
            "style",
            "linkStyle",
            "click",
            "direction",
        ];
        if !skip.contains(&first) {
            graph.statement(s);
        }
    }
    (!graph.nodes.is_empty()).then_some(graph)
}

impl Graph {
    /// `A --> B & C -->|sim| D`: grupos de nós separados por ligações.
    fn statement(&mut self, mut rest: &str) {
        let mut previous: Vec<usize> = Vec::new();
        let mut pending: Option<(Stroke, bool, String)> = None;
        loop {
            let mut group = Vec::new();
            loop {
                let Some((node, after)) = self.node(rest.trim_start()) else {
                    return;
                };
                group.push(node);
                rest = after.trim_start();
                match rest.strip_prefix('&') {
                    Some(after) => rest = after,
                    None => break,
                }
            }
            if let Some((stroke, arrow, label)) = pending.take() {
                for &from in &previous {
                    for &to in &group {
                        self.edges.push(Edge {
                            from,
                            to,
                            label: label.clone(),
                            stroke,
                            arrow,
                        });
                    }
                }
            }
            previous = group;
            let Some((found, after)) = link(rest) else {
                return;
            };
            pending = Some(found);
            rest = after;
        }
    }

    /// Um nó (`id`, `id[texto]`, `id{texto}`...) e o que vem depois dele.
    fn node<'a>(&mut self, s: &'a str) -> Option<(usize, &'a str)> {
        let end = s
            .find(|c: char| !(c.is_alphanumeric() || c == '_'))
            .unwrap_or(s.len());
        if end == 0 {
            return None;
        }
        let id = &s[..end];
        let mut rest = &s[end..];
        let mut shaped = None;
        if let Some((open, close, shape)) = SHAPES.iter().find(|(o, ..)| rest.starts_with(o)) {
            let body = &rest[open.len()..];
            // Texto entre aspas pode ter `]` e `)`.
            let from = match body.strip_prefix('"') {
                Some(quoted) => quoted.find('"').map_or(0, |k| k + 2),
                None => 0,
            };
            if let Some(k) = body[from..].find(close) {
                let text = body[..from + k].trim().trim_matches(['"', '/', '\\']);
                shaped = Some((text.to_string(), *shape));
                rest = &body[from + k + close.len()..];
            }
        }
        if let Some(after) = rest.strip_prefix(":::") {
            rest = &after[after.find(char::is_whitespace).unwrap_or(after.len())..];
        }
        let index = match self.nodes.iter().position(|n| n.id == id) {
            Some(i) => i,
            None => {
                self.nodes.push(Node {
                    id: id.to_string(),
                    label: id.to_string(),
                    shape: Shape::Rect,
                });
                self.nodes.len() - 1
            }
        };
        if let Some((text, shape)) = shaped {
            let text = text
                .replace("<br/>", "\n")
                .replace("<br />", "\n")
                .replace("<br>", "\n");
            self.nodes[index].label = text;
            self.nodes[index].shape = shape;
        }
        Some((index, rest))
    }
}

/// Uma ligação no começo de `s` (`-->`, `---`, `-.->`, `==>`, `--o`,
/// `-- texto -->`, `-->|texto|`) e o que vem depois dela.
fn link(s: &str) -> Option<((Stroke, bool, String), &str)> {
    let s = s.trim_start();
    let s = s.strip_prefix('<').unwrap_or(s);
    let run = s.find(|c| !matches!(c, '-' | '.' | '=')).unwrap_or(s.len());
    if run < 2 {
        return None;
    }
    let body = &s[..run];
    let mut rest = &s[run..];
    let head = rest.starts_with('>')
        || (rest.starts_with(['o', 'x']) && rest[1..].starts_with(|c: char| c.is_whitespace()));
    if head {
        rest = &rest[1..];
    }
    let stroke = if body.contains('=') {
        Stroke::Thick
    } else if body.contains('.') {
        Stroke::Dotted
    } else {
        Stroke::Solid
    };
    // `-- texto -->`: o texto vai até a próxima ligação.
    if !head && run == 2 {
        let ends = ["-->", "==>", ".->", "---", "===", "-.-"];
        let (at, _) = ends
            .iter()
            .filter_map(|e| rest.find(e).map(|k| (k, e)))
            .min_by_key(|(k, _)| *k)?;
        let label = rest[..at].trim().to_string();
        let ((stroke, arrow, _), after) = link(&rest[at..])?;
        return Some(((stroke, arrow, label), after));
    }
    let mut label = String::new();
    if let Some(piped) = rest.trim_start().strip_prefix('|')
        && let Some(k) = piped.find('|')
    {
        label = piped[..k].trim().to_string();
        rest = &piped[k + 1..];
    }
    Some(((stroke, head, label), rest))
}

/// Um lugar numa camada: um nó ou o pedaço de uma ligação que pula camadas.
#[derive(Debug, Clone, Copy)]
enum Slot {
    Node(usize),
    Pass,
}

/// As camadas do desenho, que não dependem da largura.
struct Plan {
    slots: Vec<Slot>,
    layer_of: Vec<usize>,
    layers: Vec<Vec<usize>>,
    /// (lugar de cima, lugar de baixo, ligação, primeiro pedaço dela).
    segments: Vec<(usize, usize, usize, bool)>,
    back: Vec<usize>,
}

impl Plan {
    fn new(graph: &Graph) -> Self {
        let n = graph.nodes.len();
        // Ligações que fecham um ciclo (as de volta) saem do desenho.
        let mut state = vec![0u8; n];
        let mut back = vec![false; graph.edges.len()];
        fn visit(v: usize, graph: &Graph, state: &mut [u8], back: &mut [bool]) {
            state[v] = 1;
            for (k, e) in graph.edges.iter().enumerate().filter(|(_, e)| e.from == v) {
                match state[e.to] {
                    0 => visit(e.to, graph, state, back),
                    1 => back[k] = true,
                    _ => {}
                }
            }
            state[v] = 2;
        }
        for v in 0..n {
            if state[v] == 0 {
                visit(v, graph, &mut state, &mut back);
            }
        }
        let forward: Vec<usize> = (0..graph.edges.len()).filter(|&k| !back[k]).collect();
        // Camada = o caminho mais longo até o nó.
        let mut rank = vec![0usize; n];
        for _ in 0..n {
            for &k in &forward {
                let e = &graph.edges[k];
                rank[e.to] = rank[e.to].max(rank[e.from] + 1);
            }
        }

        let depth = rank.iter().max().map_or(1, |r| r + 1);
        let mut plan = Plan {
            slots: (0..n).map(Slot::Node).collect(),
            layer_of: rank.clone(),
            layers: vec![Vec::new(); depth],
            segments: Vec::new(),
            back: (0..graph.edges.len()).filter(|&k| back[k]).collect(),
        };
        for v in 0..n {
            plan.layers[rank[v]].push(v);
        }
        for &k in &forward {
            let e = &graph.edges[k];
            let mut from = e.from;
            for r in rank[e.from] + 1..rank[e.to] {
                plan.slots.push(Slot::Pass);
                plan.layer_of.push(r);
                let pass = plan.slots.len() - 1;
                plan.layers[r].push(pass);
                plan.segments.push((from, pass, k, from == e.from));
                from = pass;
            }
            plan.segments.push((from, e.to, k, from == e.from));
        }
        // Cada camada na ordem média dos de cima, para cruzar menos.
        for r in 1..depth {
            let above = &plan.layers[r - 1];
            let key = |slot: usize, at: usize| {
                let parents: Vec<usize> = plan
                    .segments
                    .iter()
                    .filter(|s| s.1 == slot)
                    .filter_map(|s| above.iter().position(|&a| a == s.0))
                    .collect();
                if parents.is_empty() {
                    at as f32
                } else {
                    parents.iter().sum::<usize>() as f32 / parents.len() as f32
                }
            };
            let mut keyed: Vec<(f32, usize)> = plan.layers[r]
                .iter()
                .enumerate()
                .map(|(at, &slot)| (key(slot, at), slot))
                .collect();
            keyed.sort_by(|a, b| a.0.total_cmp(&b.0));
            plan.layers[r] = keyed.into_iter().map(|(_, s)| s).collect();
        }
        plan
    }
}

// Ligações de cada célula, para escolher o caractere do cruzamento.
const UP: u8 = 1;
const DOWN: u8 = 2;
const LEFT: u8 = 4;
const RIGHT: u8 = 8;
const JUNCTION: [char; 16] = [
    ' ', '│', '│', '│', '─', '╯', '╮', '┤', '─', '╰', '╭', '├', '─', '┴', '┬', '┼',
];
const GAP: usize = 2;

/// O texto de um nó quebrado por palavra em `cap` colunas.
fn wrap_words(text: &str, cap: usize) -> Vec<String> {
    let mut out = Vec::new();
    for line in text.split('\n') {
        let mut current = String::new();
        for word in line.split_whitespace() {
            if !current.is_empty() && current.width() + 1 + word.width() > cap {
                out.push(std::mem::take(&mut current));
            }
            if !current.is_empty() {
                current.push(' ');
            }
            for ch in word.chars() {
                if !current.is_empty() && current.width() + ch.width().unwrap_or(0) > cap {
                    out.push(std::mem::take(&mut current));
                }
                current.push(ch);
            }
        }
        out.push(current);
    }
    out
}

fn render(graph: &Graph, plan: &Plan, cap: usize, width: usize) -> Option<Vec<Vec<Glyph>>> {
    let texts: Vec<Vec<String>> = plan
        .slots
        .iter()
        .map(|slot| match slot {
            Slot::Node(v) => wrap_words(&graph.nodes[*v].label, cap),
            Slot::Pass => Vec::new(),
        })
        .collect();
    let size = |s: usize| match plan.slots[s] {
        Slot::Node(_) => (
            // Largura ímpar: o centro cai numa coluna e as setas ficam retas.
            (texts[s].iter().map(|l| l.width()).max().unwrap_or(0).max(1) + 4) | 1,
            texts[s].len() + 2,
        ),
        Slot::Pass => (1, 0),
    };
    let row_width = |layer: &[usize]| {
        layer.iter().map(|&s| size(s).0).sum::<usize>() + GAP * layer.len().saturating_sub(1)
    };
    let total = plan.layers.iter().map(|l| row_width(l)).max().unwrap_or(0);
    if total > width {
        return None;
    }
    let heights: Vec<usize> = plan
        .layers
        .iter()
        .map(|l| l.iter().map(|&s| size(s).1).max().unwrap_or(0).max(1))
        .collect();
    let mut top = Vec::new();
    let mut y = 0;
    for h in &heights {
        top.push(y);
        y += h + 3;
    }
    let height = y - 3;
    let mut left = vec![0usize; plan.slots.len()];
    for layer in &plan.layers {
        let mut x = (total - row_width(layer)) / 2;
        for &s in layer {
            left[s] = x;
            x += size(s).0 + GAP;
        }
    }
    let center = |s: usize| left[s] + size(s).0 / 2;

    let blank = (' ', Style::new());
    let mut cells = vec![vec![blank; width]; height];
    let mut masks = vec![vec![0u8; width]; height];
    for &(from, to, ..) in &plan.segments {
        let r = plan.layer_of[from];
        let below = top[r] + heights[r];
        let (xs, xt) = (center(from), center(to));
        for row in &mut masks[top[r] + size(from).1..=below] {
            row[xs] |= UP | DOWN;
        }
        if xs == xt {
            masks[below + 1][xs] |= UP | DOWN;
        } else {
            let (toward, back) = if xt > xs {
                (RIGHT, LEFT)
            } else {
                (LEFT, RIGHT)
            };
            masks[below + 1][xs] |= UP | toward;
            for x in xs.min(xt) + 1..xs.max(xt) {
                masks[below + 1][x] |= LEFT | RIGHT;
            }
            masks[below + 1][xt] |= DOWN | back;
        }
        masks[below + 2][xt] |= UP | DOWN;
    }
    let line = theme::muted();
    for (row, mask_row) in cells.iter_mut().zip(&masks) {
        for (cell, &mask) in row.iter_mut().zip(mask_row) {
            if mask != 0 {
                *cell = (JUNCTION[mask as usize], line);
            }
        }
    }

    let text = theme::text().add_modifier(Modifier::BOLD);
    for (s, slot) in plan.slots.iter().enumerate() {
        let Slot::Node(v) = *slot else { continue };
        let (w, h) = size(s);
        let (x, y) = (left[s], top[plan.layer_of[s]]);
        let (corners, style) = match graph.nodes[v].shape {
            Shape::Rect => (['┌', '┐', '└', '┘'], theme::variant(Variant::Accent)),
            Shape::Round => (['╭', '╮', '╰', '╯'], theme::variant(Variant::Success)),
            Shape::Decision => (['╱', '╲', '╲', '╱'], theme::variant(Variant::Warning)),
        };
        let edge = "─".repeat(w - 2);
        put(
            &mut cells[y],
            x,
            &format!("{}{edge}{}", corners[0], corners[1]),
            style,
        );
        put(
            &mut cells[y + h - 1],
            x,
            &format!("{}{edge}{}", corners[2], corners[3]),
            style,
        );
        for (i, label) in texts[s].iter().enumerate() {
            put(&mut cells[y + 1 + i], x, "│", style);
            put(&mut cells[y + 1 + i], x + w - 1, "│", style);
            put(
                &mut cells[y + 1 + i],
                x + (w - label.width()) / 2,
                label,
                text,
            );
        }
    }

    let arrow = theme::variant(Variant::Accent);
    let note = theme::muted().add_modifier(Modifier::ITALIC);
    for &(from, to, k, first) in &plan.segments {
        let e = &graph.edges[k];
        let r = plan.layer_of[from];
        let below = top[r] + heights[r];
        let (xs, xt) = (center(from), center(to));
        if let Slot::Node(_) = plan.slots[from] {
            cells[top[r] + size(from).1 - 1][xs].0 = '┬';
        }
        let stroke = match e.stroke {
            Stroke::Solid => '│',
            Stroke::Dotted => '┆',
            Stroke::Thick => '┃',
        };
        if masks[below][xs] == UP | DOWN {
            cells[below][xs].0 = stroke;
        }
        if masks[below + 2][xt] == UP | DOWN {
            cells[below + 2][xt].0 = stroke;
        }
        if matches!(plan.slots[to], Slot::Node(_)) && e.arrow {
            cells[below + 2][xt] = ('▼', arrow);
        }
        if first && !e.label.is_empty() {
            // O texto vai ao lado da seta, até esbarrar em outra linha.
            let row = &mut cells[below + 2];
            let room = row[xt + 1..]
                .iter()
                .position(|c| c.0 != ' ')
                .unwrap_or(width - xt - 1);
            let label: String = format!(" {}", e.label)
                .chars()
                .scan(0, |used, ch| {
                    *used += ch.width().unwrap_or(0);
                    (*used + 1 <= room).then_some(ch)
                })
                .collect();
            put(row, xt + 1, &label, note);
        }
    }

    let mut out: Vec<Vec<Glyph>> = cells
        .into_iter()
        .map(|row| {
            let mut gs: Vec<Glyph> = row
                .into_iter()
                .filter(|c| c.0 != '\0')
                .map(|(ch, style)| Glyph {
                    ch,
                    style,
                    text: true,
                })
                .collect();
            while gs.last().is_some_and(|g| g.ch == ' ') {
                gs.pop();
            }
            gs
        })
        .collect();
    for &k in &plan.back {
        let e = &graph.edges[k];
        let name = |v: usize| graph.nodes[v].label.replace('\n', " ");
        let mut text = format!("↺ {} → {}", name(e.from), name(e.to));
        if !e.label.is_empty() {
            text.push_str(&format!(" ({})", e.label));
        }
        out.push(
            text.chars()
                .map(|ch| Glyph {
                    ch,
                    style: note,
                    text: true,
                })
                .collect(),
        );
    }
    Some(out)
}

/// Escreve `text` na linha a partir de `x`; o caractere largo ocupa duas
/// células e a segunda fica `\0` (some na saída).
fn put(row: &mut [(char, Style)], mut x: usize, text: &str, style: Style) {
    for ch in text.chars() {
        let w = ch.width().unwrap_or(0);
        if w == 0 || x + w > row.len() {
            continue;
        }
        row[x] = (ch, style);
        if w == 2 {
            row[x + 1] = ('\0', style);
        }
        x += w;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plain(lines: &str, width: usize) -> Vec<String> {
        let lines: Vec<&str> = lines.lines().collect();
        draw(&lines, width)
            .unwrap()
            .iter()
            .map(|r| r.iter().map(|g| g.ch).collect())
            .collect()
    }

    #[test]
    fn flowchart_becomes_boxes_and_arrows() {
        let rows = plain(
            "flowchart TD\n  A[Início] --> B{ok?}\n  B -->|sim| C(Fim)\n  B -- não --> A",
            30,
        );
        assert_eq!(
            rows,
            [
                "┌─────────┐",
                "│ Início  │",
                "└────┬────┘",
                "     │",
                "     │",
                "     ▼",
                "  ╱─────╲",
                "  │ ok? │",
                "  ╲──┬──╱",
                "     │",
                "     │",
                "     ▼ sim",
                "  ╭─────╮",
                "  │ Fim │",
                "  ╰─────╯",
                "↺ ok? → Início (não)",
            ]
        );
    }

    #[test]
    fn other_diagrams_stay_as_code() {
        assert!(draw(&["sequenceDiagram", "A->>B: oi"], 40).is_none());
    }
}
