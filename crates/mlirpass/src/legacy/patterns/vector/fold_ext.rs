//! `populateFoldArithExtensionPatterns` (VectorTransforms.cpp): `FoldArithExtIntoContractionOp`
//! for `arith.extf` and `arith.extsi`, the contraction reading the inputs of the extensions of
//! both its operands

use mlirformat::{arith, vector, Attribute};

use crate::{Rewriter, ValueId};

pub struct FoldArithExtension;

/// A contraction of `lhs` and `rhs` in place of `c`, its kind `add`
fn refold<'a>(rw: &mut Rewriter<'_, 'a>, op: crate::OpId, c: &vector::ContractionOp<'a>, lhs: ValueId, rhs: ValueId) -> bool {
    let (lhs_ty, rhs_ty) = (rw.body[lhs].ty.clone(), rw.body[rhs].ty.clone());
    let new = vector::ContractionOp {
        lhs,
        rhs,
        acc: c.acc,
        indexing_maps: c.indexing_maps.clone(),
        iterator_types: c.iterator_types.clone(),
        kind: Some(Attribute::dialect("vector.kind", "<add>")),
        lhs_ty,
        rhs_ty,
        acc_ty: c.acc_ty.clone(),
        result: c.result.clone(),
        ..Default::default()
    };
    rw.set_before(op);
    rw.replace_by(op, new);
    true
}

#[crate::patterns]
impl FoldArithExtension {
    /// `FoldArithExtIntoContractionOp<arith::ExtFOp>`
    #[rewrite(vector::ContractionOp)]
    fn fold_arith_ext_f_into_contraction_op<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, c: vector::ContractionOp<'a>) -> bool {
        let input = |rw: &Rewriter<'_, 'a>, v| rw.body.def_op(v).and_then(|o| rw.body[o].typed::<arith::ExtF>()).map(|e| e.input);
        let (Some(l), Some(r)) = (input(rw, c.lhs), input(rw, c.rhs)) else { return false };
        refold(rw, op, &c, l, r)
    }

    /// `FoldArithExtIntoContractionOp<arith::ExtSIOp>`
    #[rewrite(vector::ContractionOp)]
    fn fold_arith_ext_s_i_into_contraction_op<'a>(rw: &mut crate::Rewriter<'_, 'a>, op: crate::OpId, c: vector::ContractionOp<'a>) -> bool {
        let input = |rw: &Rewriter<'_, 'a>, v| rw.body.def_op(v).and_then(|o| rw.body[o].typed::<arith::ExtSI>()).map(|e| e.input);
        let (Some(l), Some(r)) = (input(rw, c.lhs), input(rw, c.rhs)) else { return false };
        refold(rw, op, &c, l, r)
    }
}
