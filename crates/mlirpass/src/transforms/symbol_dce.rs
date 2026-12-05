//! `symbol-dce` (upstream `SymbolDCE.cpp`): the symbols of the op's symbol tables that nothing
//! live refers to go; a symbol is live when it is visible outside or a live op refers to it

use alloc::collections::BTreeSet;
use alloc::format;
use alloc::vec::Vec;
use mlircontext::{Error, OpId, SSA};
use mlirformat::Visibility;
use moremath::Executor;

use crate::pass::{Options, Pass};
use crate::symbols::{is_symbol, is_symbol_table, lookup_path, symbol_uses, visibility};

/// `symbol-dce`
pub struct SymbolDce;

impl<'a, O: mlirformat::Registry<'a>, X: Executor + Sync> Pass<'a, O, X> for SymbolDce {
    const NAME: &'static str = "symbol-dce";

    fn run(ssa: &mut SSA<'a, O>, op: OpId, _: &Options<'_>, _: &X) -> Result<(), Error> {
        if !is_symbol_table(ssa, op) {
            return Err(Error(format!("'{}' op  was scheduled to run under SymbolDCE, but does not define a symbol table", ssa.name(op))));
        }
        let hidden = ssa.parent_op(op).is_none() || !is_symbol(ssa, op) || visibility(ssa, op) == Visibility::Private;
        let mut live = BTreeSet::new();
        liveness(ssa, op, hidden, &mut live);
        let tables: Vec<OpId> = ssa.preorder(op).filter(|o| is_symbol_table(ssa, *o)).collect();
        for table in tables {
            if !ssa.contains(table) {
                continue;
            }
            let Some(&region) = ssa.regions(table).first() else { continue };
            let dead: Vec<OpId> = ssa.blocks(region).iter().flat_map(|b| ssa.block_ops(*b)).filter(|o| is_symbol(ssa, *o) && !live.contains(o)).collect();
            for o in dead {
                ssa.erase(o);
            }
        }
        Ok(())
    }
}

/// Marks live the symbols of symbol table `table` (its symbols hidden from outside when
/// `hidden`) and what they refer to, through nested symbol tables
fn liveness<'a, O: mlirformat::Registry<'a>>(ssa: &SSA<'a, O>, table: OpId, hidden: bool, live: &mut BTreeSet<OpId>) {
    let mut work = Vec::new();
    let region = ssa.region(table, 0);
    for op in ssa.blocks(region).iter().flat_map(|b| ssa.block_ops(*b)) {
        if !is_symbol(ssa, op) {
            work.push(op);
            continue;
        }
        let vis = visibility(ssa, op);
        let discardable = (hidden || vis == Visibility::Private) && vis != Visibility::Public;
        if !discardable && live.insert(op) {
            work.push(op);
        }
    }
    while let Some(op) = work.pop() {
        if is_symbol_table(ssa, op) {
            let inner = hidden || !is_symbol(ssa, op) || visibility(ssa, op) == Visibility::Private;
            liveness(ssa, op, inner, live);
        } else {
            work.extend(ssa.regions(op).iter().flat_map(|r| ssa.blocks(*r)).flat_map(|b| ssa.block_ops(*b)).filter(|o| !ssa.regions(*o).is_empty()));
        }
        let Some(parent) = ssa.parent_op(op).filter(|p| is_symbol_table(ssa, *p)) else { continue };
        for u in symbol_uses(ssa, op) {
            for sym in lookup_path(ssa, parent, &u.path).unwrap_or_default() {
                if live.insert(sym) {
                    work.push(sym);
                }
            }
        }
    }
}
