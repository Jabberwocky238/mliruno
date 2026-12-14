//! `#[mlir::op(..)]` / `#[mlir::dialect(..)]` 参数的排版检查：不合规就报编译错误（用户 2026-12-06 定）。
//!
//! - 只有一个参数时可以整个写在一行：`#[mlir::dialect("arith")]`。
//! - 否则折行：每个参数单独一行，比 `#` 多缩进 4 格；`)]` 单独一行，与 `#` 对齐。
//! - 参数里嵌套的括号组（`traits(..)`、`aliases = [..]` 等）要么开闭在同一行，要么折开：每项单独一行、
//!   比开头那行多缩进 4 格，闭括号单独一行、与开头那行对齐。
//!
//! 位置取自 token 的行号、列号（`proc_macro::Span`）。

use proc_macro2::{Delimiter, Span, TokenStream, TokenTree};
use syn::Error;

/// 缩进一级的格数
const INDENT: usize = 4;

/// 一个位置：行号、列号
#[derive(Clone, Copy)]
struct Pos {
    line: usize,
    col: usize,
}

fn start(s: Span) -> Pos {
    let s = s.unwrap();
    Pos { line: s.line(), col: s.column() }
}

fn end(s: Span) -> Pos {
    let s = s.unwrap().end();
    Pos { line: s.line(), col: s.column() }
}

/// token 的起止位置（括号组取开括号到闭括号）
fn span_of(t: &TokenTree) -> (Pos, Pos) {
    match t {
        TokenTree::Group(g) => (start(g.span_open()), end(g.span_close())),
        t => (start(t.span()), end(t.span())),
    }
}

/// 按顶层逗号分项（末尾的逗号不算一项）
fn items(ts: TokenStream) -> Vec<Vec<TokenTree>> {
    let mut out = vec![Vec::new()];
    for t in ts {
        match &t {
            TokenTree::Punct(p) if p.as_char() == ',' => out.push(Vec::new()),
            _ => out.last_mut().expect("至少一项").push(t),
        }
    }
    if out.last().is_some_and(Vec::is_empty) {
        out.pop();
    }
    out
}

fn err(at: Span, what: &str) -> Error {
    Error::new(at, format!("宏参数排版：{what}（规则：两个以上参数时每个参数单独一行、比 `#` 多缩进 {INDENT} 格，`)]` 单独一行与 `#` 对齐；折开的括号组每项一行、多缩进一级、闭括号单独一行）"))
}

/// 检查整个属性的参数 `args`；`site` 是属性本身（`#[..]`）
pub(crate) fn check(args: &TokenStream) -> syn::Result<()> {
    let site = Span::call_site();
    let (open, close) = (start(site), end(site));
    // 别的宏生成的参数（`#[mlir::linalg_named]` 展开出的 `#[mlir::op(..)]`）：token 都在属性本身的位置上，不是手写排版，不查
    if args.clone().into_iter().all(|t| span_of(&t).0.line == open.line && span_of(&t).0.col == open.col) {
        return Ok(());
    }
    let list = items(args.clone());
    // 一个参数、整个写在一行
    if list.len() <= 1 && open.line == close.line {
        return list.iter().flatten().try_for_each(nested);
    }
    let mut last_line = open.line;
    for item in &list {
        let Some(first) = item.first() else { continue };
        let (p, _) = span_of(first);
        if p.line <= last_line {
            return Err(err(first.span(), "这个参数要另起一行"));
        }
        if p.col != open.col + INDENT {
            return Err(err(first.span(), &format!("这个参数要缩进到第 {} 列（现在在第 {} 列）", open.col + INDENT, p.col)));
        }
        for t in item {
            last_line = last_line.max(span_of(t).1.line);
            nested(t)?;
        }
    }
    // `)]` 单独一行、与 `#` 对齐：属性末尾在最后一个参数之后的行，`)` 在 `#` 的列
    if close.line <= last_line {
        return Err(err(site, "`)]` 要单独一行"));
    }
    if close.col != open.col + 2 {
        return Err(err(site, &format!("`)]` 要与 `#` 对齐在第 {} 列", open.col)));
    }
    Ok(())
}

/// 参数里嵌套的括号组：开闭同一行，或者每项单独一行、多缩进一级、闭括号单独一行与开头那行对齐
fn nested(t: &TokenTree) -> syn::Result<()> {
    let TokenTree::Group(g) = t else { return Ok(()) };
    if g.delimiter() == Delimiter::None {
        return g.stream().into_iter().try_for_each(|t| nested(&t));
    }
    let (open, close) = (start(g.span_open()), start(g.span_close()));
    if open.line == close.line {
        return g.stream().into_iter().try_for_each(|t| nested(&t));
    }
    // 各项与第一项同列；闭括号比各项少缩进一级（也就是与开括号所在那行的开头对齐）
    let list = items(g.stream());
    let mut last_line = open.line;
    let mut col = None;
    for item in &list {
        let Some(first) = item.first() else { continue };
        let (p, _) = span_of(first);
        if p.line <= last_line {
            return Err(err(first.span(), "折开的括号组里，每项要另起一行"));
        }
        match col {
            None => col = Some(p.col),
            Some(c) if c != p.col => return Err(err(first.span(), &format!("折开的括号组里，各项要对齐在第 {c} 列（现在在第 {} 列）", p.col))),
            Some(_) => {}
        }
        for t in item {
            last_line = last_line.max(span_of(t).1.line);
            nested(t)?;
        }
    }
    if close.line <= last_line {
        return Err(err(g.span_close(), "折开的括号组，闭括号要单独一行"));
    }
    if let Some(c) = col
        && close.col + INDENT != c
    {
        return Err(err(g.span_close(), &format!("折开的括号组，闭括号要比各项少缩进一级（在第 {} 列）", c.saturating_sub(INDENT))));
    }
    Ok(())
}
