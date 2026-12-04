//! The layout `#[op(..)]` and `#[dialect(..)]` take (user 2026-12-04): a line break after each
//! comma, the items of a list one under another, one level of indentation past the line its
//! bracket opens on, the bracket closing on a line of its own at that line's indentation. A list
//! without a comma stays on its line (`traits(Pure)`, `C::Unit`).
//!
//! Read off the spans' lines and columns, so it is the source as written that is checked.

use proc_macro::{Group, Span, TokenStream, TokenTree};
use std::collections::BTreeMap;

/// One level of indentation: a tab (a column) or four spaces
const LEVELS: [usize; 2] = [1, 4];

pub fn check(args: &TokenStream, what: &str) -> Result<(), syn::Error> {
    let mut first = BTreeMap::new();
    lines(args.clone(), &mut first);
    list(args.clone(), None, &first, what)
}

/// The least column of a token on each line (the line's indentation)
fn lines(ts: TokenStream, first: &mut BTreeMap<usize, usize>) {
    for t in ts {
        let mut note = |s: Span| {
            let at = first.entry(s.line()).or_insert(usize::MAX);
            *at = (*at).min(s.column());
        };
        match &t {
            TokenTree::Group(g) => {
                note(g.span_open());
                note(g.span_close());
                lines(g.stream(), first);
            }
            t => note(t.span()),
        }
    }
}

fn err(s: Span, what: &str, msg: &str) -> syn::Error {
    syn::Error::new(s.into(), format!("{what}: {msg}"))
}

fn start(t: &TokenTree) -> Span {
    match t {
        TokenTree::Group(g) => g.span_open(),
        t => t.span(),
    }
}

fn end_line(t: &TokenTree) -> usize {
    match t {
        TokenTree::Group(g) => g.span_close().line(),
        t => t.span().end().line(),
    }
}

fn is_comma(t: &TokenTree) -> bool {
    matches!(t, TokenTree::Punct(p) if p.as_char() == ',')
}

/// The tokens of a list, in `open` (none: the attribute's own arguments)
fn list(ts: TokenStream, open: Option<&Group>, first: &BTreeMap<usize, usize>, what: &str) -> Result<(), syn::Error> {
    let tokens: Vec<TokenTree> = ts.into_iter().collect();
    for t in &tokens {
        if let TokenTree::Group(g) = t {
            list(g.stream(), Some(g), first, what)?;
        }
    }
    if !tokens.iter().any(is_comma) {
        return Ok(());
    }
    let indent = open.map(|g| first[&g.span_open().line()]);
    let mut prev_end = open.map(|g| g.span_open().line());
    let mut column = None;
    for item in tokens.split(is_comma).filter(|i| !i.is_empty()) {
        let at = start(&item[0]);
        if prev_end.is_some_and(|l| at.line() <= l) {
            return Err(err(at, what, "a line break after each comma and after the opening bracket of a list with commas"));
        }
        match column {
            None => {
                if let Some(i) = indent
                    && !LEVELS.contains(&at.column().wrapping_sub(i))
                {
                    return Err(err(at, what, "the items of a list one level of indentation past the line its bracket opens on"));
                }
                column = Some(at.column());
            }
            Some(c) if c != at.column() => return Err(err(at, what, "the items of a list one under another")),
            Some(_) => {}
        }
        prev_end = item.last().map(end_line);
    }
    if let (Some(g), Some(i), Some(l)) = (open, indent, prev_end) {
        let close = g.span_close();
        if close.line() <= l || close.column() != i {
            return Err(err(close, what, "the closing bracket of a list with commas on a line of its own, at the indentation of the line it opens on"));
        }
    }
    Ok(())
}
