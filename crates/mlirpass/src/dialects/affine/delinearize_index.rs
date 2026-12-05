//! `affine.delinearize_index`: its fold and its canonicalization patterns (upstream `AffineOps.cpp`)

use alloc::vec;
use alloc::vec::Vec;
use mlircontext::{Contains, OpId, ValueId, SSA};
use mlirformat::affine;

use super::_canonicalize::*;
use crate::rewrite::{Canonicalize, Fold, FoldResult, Operands, Pattern, Rewriter};

impl<'a, O: AffineRegistry<'a>> Fold<'a, O> for affine::AffineDelinearizeIndexOp<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, _: Operands<'_, 'a>) -> FoldResult<'a> {
        fold_delinearize(ssa, op)
    }
}

impl<'a, O: AffineRegistry<'a>> Canonicalize<'a, O> for affine::AffineDelinearizeIndexOp<'a> {
    type Patterns = (CancelDelinearizeOfLinearizeDisjointExactTail, (DropUnitExtentBasis, (SplitDelinearizeSpanningLastLinearizeArg, ())));
}

// ---- canonicalization patterns ----

/// `CancelDelinearizeOfLinearizeDisjointExactTail` (upstream's canonicalization pattern of the name)
pub struct CancelDelinearizeOfLinearizeDisjointExactTail;

impl<'a, O: AffineRegistry<'a>> Pattern<'a, O> for CancelDelinearizeOfLinearizeDisjointExactTail {
    const NAME: &'static str = "CancelDelinearizeOfLinearizeDisjointExactTail";

    fn matches(op: &O) -> bool {
        Contains::<affine::AffineDelinearizeIndexOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let Some(lin) = b.def_of::<affine::AffineLinearizeIndexOp<'a>>(b.operand(op, 0)) else { return false };
        if !b.disjoint(lin) {
            return false;
        }
        let ins = b.multi_index(lin);
        let (lb, db) = (b.mixed_basis(lin), b.mixed_basis(op));
        let matches = lb.iter().rev().zip(db.iter().rev()).take_while(|(a, c)| a == c).count();
        if matches == 0 {
            return false;
        }
        if matches == lb.len() && matches == db.len() && ins.len() == b.results(op).len() {
            rw.replace_op(op, &ins);
            return true;
        }
        let outer = b.has_outer_bound(op);
        rw.set_before(op);
        let nl = linearize(rw, &ins[..ins.len() - matches], &lb[..lb.len() - matches], true);
        let mut results = delinearize(rw, nl, &db[..db.len() - matches], outer);
        results.extend(&ins[ins.len() - matches..]);
        rw.replace_op(op, &results);
        true
    }
}

/// `DropUnitExtentBasis` (upstream's canonicalization pattern of the name)
pub struct DropUnitExtentBasis;

impl<'a, O: AffineRegistry<'a>> Pattern<'a, O> for DropUnitExtentBasis {
    const NAME: &'static str = "DropUnitExtentBasis";

    fn matches(op: &O) -> bool {
        Contains::<affine::AffineDelinearizeIndexOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let padded = b.padded_basis(op);
        let n = b.results(op).len();
        let index = b.operand(op, 0);
        let unit: Vec<bool> = padded.iter().map(|o| *o != Ofr::None && b.ofr_const(*o) == Some(1)).collect();
        let new_basis: Vec<Ofr> = padded.iter().zip(&unit).filter(|(_, u)| !**u).map(|(o, _)| *o).collect();
        if new_basis.len() == n {
            return false;
        }
        rw.set_before(op);
        let mut zero = None;
        let mut repl = vec![None; n];
        for (i, u) in unit.iter().enumerate() {
            if *u {
                let ty = rw.ssa().value_type(index).clone();
                let z = *zero.get_or_insert_with(|| zero_of(rw, &ty));
                repl[i] = Some(z);
            }
        }
        if !new_basis.is_empty() {
            let mut fresh = delinearize(rw, index, &new_basis, true).into_iter();
            for r in &mut repl {
                if r.is_none() {
                    *r = fresh.next();
                }
            }
        }
        let repl: Vec<ValueId> = repl.into_iter().map(|r| r.expect("replaced")).collect();
        rw.replace_op(op, &repl);
        true
    }
}

/// `SplitDelinearizeSpanningLastLinearizeArg` (upstream's canonicalization pattern of the name)
pub struct SplitDelinearizeSpanningLastLinearizeArg;

impl<'a, O: AffineRegistry<'a>> Pattern<'a, O> for SplitDelinearizeSpanningLastLinearizeArg {
    const NAME: &'static str = "SplitDelinearizeSpanningLastLinearizeArg";

    fn matches(op: &O) -> bool {
        Contains::<affine::AffineDelinearizeIndexOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let Some(lin) = b.def_of::<affine::AffineLinearizeIndexOp<'a>>(b.operand(op, 0)) else { return false };
        if !b.disjoint(lin) {
            return false;
        }
        let lsb = b.dense_i64(lin, "static_basis");
        let Some(&target) = lsb.last() else { return false };
        if target == i64::MIN {
            return false;
        }
        let basis = b.dense_i64(op, "static_basis");
        let (mut size, mut elems) = (1i64, 0usize);
        for e in basis.iter().rev() {
            if *e == i64::MIN {
                return false;
            }
            size *= e;
            elems += 1;
            if size > target {
                return false;
            }
            if size == target {
                break;
            }
        }
        if size < target || elems < 2 {
            return false;
        }
        let ins = b.multi_index(lin);
        let lin_dyn = b.dynamic_basis(lin);
        let lin_basis: Vec<Ofr> = { let mut d = lin_dyn.iter(); lsb[..lsb.len() - 1].iter().map(|x| if *x == i64::MIN { Ofr::V(*d.next().expect("dyn")) } else { Ofr::C(*x) }).collect() };
        let del_dyn = b.dynamic_basis(op);
        let del_basis: Vec<Ofr> = { let mut d = del_dyn.iter(); basis[..basis.len() - elems].iter().map(|x| if *x == i64::MIN { Ofr::V(*d.next().expect("dyn")) } else { Ofr::C(*x) }).collect() };
        let outer = b.has_outer_bound(op);
        let back: Vec<Ofr> = basis[basis.len() - elems..].iter().map(|x| Ofr::C(*x)).collect();
        let last = *ins.last().expect("an index");
        rw.set_before(op);
        let without = linearize(rw, &ins[..ins.len() - 1], &lin_basis, true);
        let mut results = delinearize(rw, without, &del_basis, outer);
        results.extend(delinearize(rw, last, &back, true));
        rw.replace_op(op, &results);
        true
    }
}
