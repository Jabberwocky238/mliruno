//! mlirpass's side of MLIR 23.1.5's `func` dialect: which of its ops fold, the canonicalization
//! patterns of its ops, how it makes constants (`func.constant` of a symbol).

use mlircontext::{Attribute, Contains, Registry, Type, ValueId};
use mlirformat::func::{Call, CallIndirect, Constant, ConstantParts};

use crate::rewrite::{Canonicalize, DialectRewrites, Materialize, Rewriter};

mod call_indirect;

impl<'a, O: Registry + Contains<CallIndirect<'a>> + Contains<Constant<'a>> + Contains<Call<'a>>> DialectRewrites<'a, O> for mlirformat::func::FuncDialect<'a> {
    type Folds = ();
    type Canonicalizations = <CallIndirect<'a> as Canonicalize<'a, O>>::Patterns;
    type Constants = FuncConstants;
}

/// func's constants (upstream `FuncDialect::materializeConstant`): a `func.constant` of a symbol
/// reference
pub struct FuncConstants;

impl<'a, O: Registry + Contains<Constant<'a>>> Materialize<'a, O> for FuncConstants {
    fn materialize(r: &mut Rewriter<'_, 'a, O>, value: &Attribute<'a>, ty: &Type<'a>) -> Option<ValueId> {
        if !matches!(value, Attribute::SymbolRef(path) if path.len() == 1) {
            return None;
        }
        let state = Constant::state(ConstantParts { result: ty.clone() }, alloc::vec::Vec::new(), None);
        Some(r.put(Constant { value: value.clone() }, state))
    }
}

// The dialect's ops of mlirpass's interfaces (none listed yet)
mlirpass::interfaces!(mlirformat::func::FuncDialect {});
