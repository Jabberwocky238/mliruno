//! `memref.alloca_scope`: its canonicalization patterns (upstream `MemRefOps.cpp`)

use alloc::vec::Vec;
use mlircontext::{Contains, OpId, ValueId};
use mlirformat::memref;

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Pattern, Rewriter};

impl<'a, O: MemrefRegistry<'a>> Canonicalize<'a, O> for memref::AllocaScopeOp<'a> {
    type Patterns = (AllocaScopeInliner, (AllocaScopeHoister, ()));
}

/// `AllocaScopeInliner` (upstream's canonicalization pattern of the name)
pub struct AllocaScopeInliner;

impl<'a, O: MemrefRegistry<'a>> Pattern<'a, O> for AllocaScopeInliner {
    const NAME: &'static str = "AllocaScopeInliner";

    fn matches(op: &O) -> bool {
        Contains::<memref::AllocaScopeOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        use mlircontext::{At, Effects};
        let b = rw.ssa();
        let mut work: Vec<OpId> = b.preorder(op).skip(1).filter(|o| b.parent_op(*o) == Some(op)).collect();
        let mut potential = false;
        while let Some(o) = work.pop() {
            let t = &b.spec(o).traits;
            let itself = !t.set.has_recursive_memory_effects && (matches!(t.effects, Effects::Unknown) || b.is::<memref::AllocaOp<'a>>(o));
            if itself {
                potential = true;
                break;
            }
            if !t.set.automatic_allocation_scope {
                work.extend(b.preorder(o).skip(1).filter(|c| b.parent_op(*c) == Some(o)));
            }
        }
        if potential {
            let Some(parent) = b.parent_op(op) else { return false };
            let Some(block) = b.parent_block(op) else { return false };
            let last = b.next_op(op).is_some_and(|n| b.last_op(block) == Some(n));
            if !b.spec(parent).traits.set.automatic_allocation_scope || !last {
                return false;
            }
        }
        let block = b.blocks(b.region(op, 0))[0];
        let Some(term) = b.last_op(block) else { return false };
        let results = b.operands(term).to_vec();
        rw.inline_block(block, At::Before(op), &[]);
        rw.replace_op(op, &results);
        rw.erase_op(term);
        true
    }
}

/// `AllocaScopeHoister` (upstream's canonicalization pattern of the name)
/// The allocas made of values from outside move before the outermost op not an allocation scope
pub struct AllocaScopeHoister;

impl<'a, O: MemrefRegistry<'a>> Pattern<'a, O> for AllocaScopeHoister {
    const NAME: &'static str = "AllocaScopeHoister";

    fn matches(op: &O) -> bool {
        Contains::<memref::AllocaScopeOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        use mlircontext::At;
        let b = rw.ssa();
        let auto = |o: OpId| b.spec(o).traits.set.automatic_allocation_scope;
        // the op second to last in a single-block region, before a terminator
        let last = |o: OpId| {
            let Some(block) = b.parent_block(o) else { return false };
            let one = b.block_parent(block).is_some_and(|r| b.blocks(r).len() == 1);
            let term = b.next_op(o).filter(|t| b.last_op(block) == Some(*t));
            one && term.is_some_and(|t| b.spec(t).traits.set.is_terminator)
        };
        let mut up = op;
        let has_scope = loop {
            match b.parent_op(up) {
                Some(p) if auto(p) => break true,
                Some(p) => up = p,
                None => break false,
            }
        };
        let Some(mut outer) = b.parent_op(op) else { return false };
        if !has_scope || auto(outer) || !last(op) || !last(outer) {
            return false;
        }
        loop {
            let Some(p) = b.parent_op(outer) else { return false };
            if auto(p) {
                break;
            }
            outer = p;
            if !last(outer) {
                return false;
            }
        }
        // whether `v` is defined inside `outer`
        let inside = |v: ValueId| {
            let mut at = match b.def(v) {
                mlircontext::Def::Result(d, _) => b.parent_op(d),
                mlircontext::Def::Arg(blk, _) => b.block_parent_op(blk),
                mlircontext::Def::Forward => None,
            };
            while let Some(o) = at {
                if o == outer {
                    return true;
                }
                at = b.parent_op(o);
            }
            false
        };
        let hoist: Vec<OpId> = b.preorder(op).skip(1).filter(|a| b.is::<memref::AllocaOp<'a>>(*a) && !b.operands(*a).iter().any(|v| inside(*v))).collect();
        if hoist.is_empty() {
            return false;
        }
        for a in hoist {
            rw.move_op(a, At::Before(outer));
        }
        true
    }
}
