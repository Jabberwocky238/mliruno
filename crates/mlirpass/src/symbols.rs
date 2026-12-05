//! Symbols and symbol tables (upstream `SymbolTable.cpp`): names, visibility, lookup and uses,
//! read off the ops' `sym_name` / `sym_visibility` properties and the symbol references among
//! their attributes.
//!
//! A symbol is an op with a `sym_name` (upstream: an op of SymbolOpInterface; mlirformat does not
//! dispatch that interface yet). Renaming symbols and changing their visibility wait on a way to
//! set a property of any op of the set (mlircontext has none yet).

use alloc::string::String;
use alloc::vec::Vec;
use mlircontext::{Attribute, OpId, Registry, Str, SSA};
use mlirformat::{SymbolUse, Visibility};

/// Whether `op` is a symbol table (`SymbolTable` trait)
pub(crate) fn is_symbol_table<O: Registry>(ssa: &SSA<'_, O>, op: OpId) -> bool {
    ssa.spec(op).traits.set.symbol_table
}

fn prop<'a, O: mlirformat::Registry<'a>>(ssa: &SSA<'a, O>, op: OpId, name: &str) -> Option<Attribute<'a>> {
    mlirformat::Registry::prop(ssa.op(op), name)
}

/// The name of symbol `op`, `None` for an op that is not a symbol: its `sym_name` property, or
/// the discardable attribute where mlirformat keeps it so (`gpu.func`'s)
pub(crate) fn sym_name<'a, O: mlirformat::Registry<'a>>(ssa: &SSA<'a, O>, op: OpId) -> Option<String> {
    let attr = || ssa.attrs(op).iter().find(|a| &*a.name == "sym_name").and_then(|a| a.value.clone());
    prop(ssa, op, "sym_name").or_else(attr).as_ref().and_then(mlirformat::str_of).map(String::from)
}

/// Whether `op` is a symbol
pub(crate) fn is_symbol<'a, O: mlirformat::Registry<'a>>(ssa: &SSA<'a, O>, op: OpId) -> bool {
    sym_name(ssa, op).is_some()
}

/// The visibility of symbol `op` (public when it says none)
pub(crate) fn visibility<'a, O: mlirformat::Registry<'a>>(ssa: &SSA<'a, O>, op: OpId) -> Visibility {
    match prop(ssa, op, "sym_visibility").as_ref().and_then(mlirformat::str_of) {
        Some("private") => Visibility::Private,
        Some("nested") => Visibility::Nested,
        _ => Visibility::Public,
    }
}

fn unquote(s: &str) -> &str {
    s.strip_prefix('"').and_then(|s| s.strip_suffix('"')).unwrap_or(s)
}

/// The symbol `name` among the ops of symbol table `table`'s region
pub(crate) fn find_symbol<'a, O: mlirformat::Registry<'a>>(ssa: &SSA<'a, O>, table: OpId, name: &str) -> Option<OpId> {
    let region = *ssa.regions(table).first()?;
    ssa.blocks(region).iter().flat_map(|b| ssa.block_ops(*b)).find(|o| sym_name(ssa, *o).as_deref() == Some(name))
}

/// The symbols along `path` from symbol table `table`, each looked up in the one before
pub(crate) fn lookup_path<'a, O: mlirformat::Registry<'a>>(ssa: &SSA<'a, O>, table: OpId, path: &[Str<'_>]) -> Option<Vec<OpId>> {
    let mut out = Vec::new();
    let mut at = table;
    for seg in path {
        at = find_symbol(ssa, at, unquote(seg))?;
        out.push(at);
    }
    Some(out)
}

fn refs_in<'a>(a: &Attribute<'a>, user: OpId, out: &mut Vec<SymbolUse<'a>>) {
    match a {
        Attribute::SymbolRef(path) => out.push(SymbolUse { user, path: path.clone() }),
        Attribute::Array(xs) => xs.iter().for_each(|x| refs_in(x, user, out)),
        Attribute::Dict(d) => d.iter().filter_map(|n| n.value.as_ref()).for_each(|x| refs_in(x, user, out)),
        _ => {}
    }
}

/// The symbol references of `op`'s own attributes: its properties and discardable attributes
fn own_refs<'a, O: mlirformat::Registry<'a>>(ssa: &SSA<'a, O>, op: OpId, out: &mut Vec<SymbolUse<'a>>) {
    let names: Vec<&'static str> = mlirformat::Registry::props(ssa.op(op)).map(|ps| ps.into_iter().map(|(n, _)| n).collect()).unwrap_or_default();
    for n in names {
        if let Some(a) = prop(ssa, op, n) {
            refs_in(&a, op, out);
        }
    }
    ssa.attrs(op).iter().filter_map(|n| n.value.as_ref()).for_each(|x| refs_in(x, op, out));
}

/// The symbol references of the ops nested in `op`, not looking into nested symbol tables
fn region_refs<'a, O: mlirformat::Registry<'a>>(ssa: &SSA<'a, O>, op: OpId, out: &mut Vec<SymbolUse<'a>>) {
    let mut work: Vec<_> = ssa.regions(op).to_vec();
    while let Some(r) = work.pop() {
        for o in ssa.blocks(r).iter().flat_map(|b| ssa.block_ops(*b)) {
            own_refs(ssa, o, out);
            if !is_symbol_table(ssa, o) {
                work.extend(ssa.regions(o).iter().copied());
            }
        }
    }
}

/// The symbol uses of `op`: its own references, and those of the ops nested in it when it is
/// not a symbol table itself (upstream `SymbolTable::getSymbolUses`)
pub(crate) fn symbol_uses<'a, O: mlirformat::Registry<'a>>(ssa: &SSA<'a, O>, op: OpId) -> Vec<SymbolUse<'a>> {
    let mut out = Vec::new();
    own_refs(ssa, op, &mut out);
    if !is_symbol_table(ssa, op) {
        region_refs(ssa, op, &mut out);
    }
    out
}
