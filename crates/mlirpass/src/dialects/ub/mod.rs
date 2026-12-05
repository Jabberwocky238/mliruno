//! mlirpass's side of MLIR 23.1.5's `ub` dialect: `ub.poison` folds to its value, and the dialect
//! makes poison constants (upstream `UBDialect::materializeConstant`); no canonicalization
//! pattern

use alloc::string::String;
use alloc::vec::Vec;
use mlircontext::{Attribute, Contains, Extended, OpId, Type, ValueId, SSA};
use mlirformat::ub::{PoisonOp, PoisonOpParts};

use crate::rewrite::{DialectRewrites, Fold, FoldResult, Folded, Materialize, Operands, Rewriter};

impl<'a, O: mlirformat::Registry<'a> + Contains<PoisonOp<'a>>> DialectRewrites<'a, O> for mlirformat::ub::UbDialect<'a> {
    type Folds = (PoisonOp<'a>, ());
    type Canonicalizations = ();
    type Constants = UbConstants;

    // upstream's inliner interface of the dialect: its ops may be inlined anywhere

    fn is_legal_to_inline_op(_: &mlircontext::SSA<'a, O>, _: mlircontext::OpId, _: mlircontext::RegionId, _: bool) -> bool {
        true
    }

    fn is_legal_to_inline_region(_: &mlircontext::SSA<'a, O>, _: mlircontext::RegionId, _: mlircontext::RegionId, _: bool) -> bool {
        true
    }
}

/// A poison's value: its `value` property, `#ub.poison` where it has none
impl<'a, O: mlirformat::Registry<'a> + Contains<PoisonOp<'a>>> Fold<'a, O> for PoisonOp<'a> {
    fn fold(ssa: &mut SSA<'a, O>, op: OpId, _: Operands<'_, 'a>) -> FoldResult<'a> {
        let poison = || Attribute::Extended { ext: alloc::boxed::Box::new(Extended { name: String::from("ub.poison").into(), body: None, params: Vec::new() }), ty: None };
        let value = ssa.get::<PoisonOp<'a>>(op).and_then(|p| p.value.clone()).unwrap_or_else(poison);
        Folded::Attr(value).into()
    }
}

/// ub's constants: a `ub.poison` of a poison value
pub struct UbConstants;

impl<'a, O: mlircontext::Registry + Contains<PoisonOp<'a>>> Materialize<'a, O> for UbConstants {
    fn materialize(r: &mut Rewriter<'_, 'a, O>, value: &Attribute<'a>, ty: &Type<'a>) -> Option<ValueId> {
        if !value.is_poison() {
            return None;
        }
        let state = PoisonOp::state(PoisonOpParts { result: ty.clone() }, Vec::new(), None);
        Some(r.put(PoisonOp { value: Some(value.clone()) }, state))
    }
}

// The dialect's ops of mlirpass's interfaces (none listed yet)
mlirpass::interfaces!(mlirformat::ub::UbDialect {});
