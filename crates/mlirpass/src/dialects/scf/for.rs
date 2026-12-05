//! `scf.for`: its canonicalization pattern (upstream `SCF.cpp`)

use alloc::vec::Vec;
use mlircontext::{Contains, OpId, Type, ValueId};
use mlirformat::{scf, tensor};

use super::_canonicalize::*;
use crate::region_branch::{InlineRegionBranchOp, MakeRegionBranchOpSuccessorInputsDead, RemoveDeadRegionBranchOpSuccessorInputs, RemoveDuplicateSuccessorInputUses};
use crate::rewrite::{Canonicalize, Pattern, Rewriter};

impl<'a, O: ScfRegistry<'a>> Canonicalize<'a, O> for scf::For<'a> {
    type Patterns = (ForOpTensorCastFolder, (MakeRegionBranchOpSuccessorInputsDead<scf::For<'a>>, (RemoveDuplicateSuccessorInputUses<scf::For<'a>>, (RemoveDeadRegionBranchOpSuccessorInputs<scf::For<'a>>, (InlineRegionBranchOp<scf::For<'a>>, ())))));
}

/// `ForOpTensorCastFolder` (upstream's canonicalization pattern of the name)
pub struct ForOpTensorCastFolder;

impl<'a, O: ScfRegistry<'a>> Pattern<'a, O> for ForOpTensorCastFolder {
    const NAME: &'static str = "ForOpTensorCastFolder";

    fn matches(op: &O) -> bool {
        Contains::<scf::For<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        const CONTROL: usize = 3;
        let b = rw.ssa();
        let inits = b.operands(op).get(CONTROL..).unwrap_or_default().to_vec();
        let found = b.results(op).iter().zip(&inits).enumerate().find_map(|(k, (r, init))| {
            let cast = def_of::<O, tensor::CastOp<'a>>(b, *init)?;
            let (src, dst) = (b.operand(cast, 0), b.result(cast, 0));
            (b.value_type(src) != b.value_type(dst) && preserves_static(b.value_type(dst), b.value_type(src)) && b.uses(*r).len() == 1).then_some((k, src))
        });
        let Some((k, src)) = found else { return false };
        let (old_ty, new_ty) = (b.value_type(b.operand(op, CONTROL + k)).clone(), b.value_type(src).clone());
        let loc = b.loc(op).cloned();
        let Some(block) = entry(b, op, 0) else { return false };
        let arg = b.args(block)[1 + k];
        let result = b.result(op, k);
        rw.modify(op, |s| {
            s.set_operand(op, CONTROL + k, src);
            s.set_value_type(arg, new_ty.clone());
            s.set_value_type(result, new_ty.clone());
        });
        let cast = |rw: &mut Rewriter<'_, 'a, O>, v: ValueId, ty: Type<'a>| {
            let parts = tensor::CastOpParts { source: v, source_ty: rw.ssa().value_type(v).clone(), dest: ty };
            let c = rw.create(tensor::CastOp::default(), tensor::CastOp::state(parts, Vec::new(), loc.clone()));
            (c, rw.ssa().result(c, 0))
        };
        rw.set_start(block);
        let (into_op, into) = cast(rw, arg, old_ty.clone());
        rw.replace_uses_if(arg, into, |u| u.op != into_op);
        let Some(y) = rw.ssa().last_op(block) else { return false };
        rw.set_before(y);
        let yielded = rw.ssa().operand(y, k);
        let (_, out) = cast(rw, yielded, new_ty);
        rw.set_operand(y, k, out);
        rw.set_after(op);
        let (after_op, after) = cast(rw, result, old_ty);
        rw.replace_uses_if(result, after, |u| u.op != after_op);
        true
    }
}
