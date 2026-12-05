//! mlirpass's side of MLIR 23.1.5's `emitc` dialect: `emitc.constant` folds to its value, and the
//! dialect makes its constants as `emitc.constant` (upstream `EmitCDialect::materializeConstant`);
//! no canonicalization pattern

use alloc::vec::Vec;
use mlircontext::{Attribute, Contains, OpId, Type, ValueId, SSA};
use mlirformat::emitc::{ConstantOp, ConstantOpParts};

use crate::rewrite::{DialectRewrites, Fold, FoldResult, Folded, Materialize, Operands, Rewriter};

impl<'a, O: mlirformat::Registry<'a> + Contains<ConstantOp<'a>>> DialectRewrites<'a, O> for mlirformat::emitc::EmitcDialect<'a> {
    type Folds = (ConstantOp<'a>, ());
    type Canonicalizations = ();
    type Constants = EmitcConstants;
}

/// A constant's value
impl<'a, O: mlirformat::Registry<'a> + Contains<ConstantOp<'a>>> Fold<'a, O> for ConstantOp<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, _: Operands<'_, 'a>) -> FoldResult<'a> {
        ssa.get::<ConstantOp<'a>>(op).map_or(FoldResult::Failed, |c| Folded::Attr(c.value.clone()).into())
    }
}

/// emitc's constants: an `emitc.constant` of any value
pub struct EmitcConstants;

impl<'a, O: mlircontext::Registry + Contains<ConstantOp<'a>>> Materialize<'a, O> for EmitcConstants {
    fn materialize(r: &mut Rewriter<'_, 'a, O>, value: &Attribute<'a>, ty: &Type<'a>) -> Option<ValueId> {
        let state = ConstantOp::state(ConstantOpParts { result: ty.clone() }, Vec::new(), None);
        Some(r.put(ConstantOp { value: value.clone() }, state))
    }
}

// The dialect's ops of mlirpass's interfaces (none listed yet)
mlirpass::interfaces!(mlirformat::emitc::EmitcDialect {});
