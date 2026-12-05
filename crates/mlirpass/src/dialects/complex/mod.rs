//! mlirpass's side of MLIR 23.1.5's `complex` dialect: the folds of its ops and its canonicalization
//! patterns (one file per op, sharing `_fold.rs`), its constants (`complex.constant` of a pair of
//! parts, otherwise arith's)

use alloc::vec::Vec;
use mlircontext::{Attribute, Contains, Type, ValueId};
use mlirformat::complex::{ConstantOp, BitcastOp, CreateOp, ReOp, ImOp, AddOp, SubOp, NegOp, LogOp, ExpOp, ConjOp, MulOp, DivOp, ConstantOpParts};
use mlirformat::arith;

use crate::dialects::arith::ArithConstants;
use crate::rewrite::{BothPatterns, Canonicalize, DialectRewrites, Materialize, Rewriter};

mod _fold;
mod add;
mod bitcast;
mod conj;
mod constant;
mod create;
mod div;
mod exp;
mod im;
mod log;
mod mul;
mod neg;
mod re;
mod sub;

use _fold::ComplexRegistry;

impl<'a, O: ComplexRegistry<'a> + Contains<ConstantOp<'a>> + Contains<BitcastOp<'a>> + Contains<CreateOp<'a>> + Contains<ReOp<'a>> + Contains<ImOp<'a>> + Contains<AddOp<'a>> + Contains<SubOp<'a>> + Contains<NegOp<'a>> + Contains<LogOp<'a>> + Contains<ExpOp<'a>> + Contains<ConjOp<'a>> + Contains<MulOp<'a>> + Contains<DivOp<'a>> + Contains<arith::Bitcast<'a>> + Contains<arith::NegF<'a>> + Contains<arith::Constant<'a>>> DialectRewrites<'a, O> for mlirformat::complex::ComplexDialect<'a> {
    type Folds = (ConstantOp<'a>, (BitcastOp<'a>, (CreateOp<'a>, (ReOp<'a>, (ImOp<'a>, (AddOp<'a>, (SubOp<'a>, (NegOp<'a>, (LogOp<'a>, (ExpOp<'a>, (ConjOp<'a>, (MulOp<'a>, (DivOp<'a>, ())))))))))))));
    type Canonicalizations = BothPatterns<<BitcastOp<'a> as Canonicalize<'a, O>>::Patterns, BothPatterns<<ImOp<'a> as Canonicalize<'a, O>>::Patterns, <ReOp<'a> as Canonicalize<'a, O>>::Patterns>>;
    type Constants = ComplexConstants;

    // upstream's inliner interface of the dialect: its ops may be inlined anywhere

    fn is_legal_to_inline_op(_: &mlircontext::SSA<'a, O>, _: mlircontext::OpId, _: mlircontext::RegionId, _: bool) -> bool {
        true
    }

    fn is_legal_to_inline_region(_: &mlircontext::SSA<'a, O>, _: mlircontext::RegionId, _: mlircontext::RegionId, _: bool) -> bool {
        true
    }
}

/// complex's constants (upstream `ComplexDialect::materializeConstant`): a `complex.constant` of a
/// pair of parts of the complex's element type, arith's otherwise
pub struct ComplexConstants;

impl<'a, O: mlircontext::Registry + Contains<ConstantOp<'a>> + Contains<arith::Constant<'a>>> Materialize<'a, O> for ComplexConstants {
    fn materialize(r: &mut Rewriter<'_, 'a, O>, value: &Attribute<'a>, ty: &Type<'a>) -> Option<ValueId> {
        if let (Attribute::Array(parts), Type::Complex(part)) = (value, ty) {
            let typed = |a: &Attribute<'a>| matches!(a, Attribute::Int { ty: Some(t), .. } | Attribute::Float { ty: Some(t), .. } if t == &**part);
            if parts.len() == 2 && parts.iter().all(typed) {
                let state = ConstantOp::state(ConstantOpParts { complex: ty.clone() }, Vec::new(), None);
                return Some(r.put(ConstantOp { value: value.clone() }, state));
            }
        }
        <ArithConstants as Materialize<'a, O>>::materialize(r, value, ty)
    }
}

// The dialect's ops of mlirpass's interfaces (none listed yet)
mlirpass::interfaces!(mlirformat::complex::ComplexDialect {});
