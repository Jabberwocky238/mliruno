//! `func.call_indirect`: its canonicalization pattern (upstream `CallIndirectOp`'s
//! `SimplifyIndirectCallWithKnownCallee`): an indirect call of a `func.constant` becomes a direct
//! `func.call` of the symbol

use alloc::vec::Vec;
use mlircontext::{Attribute, Contains, OpId, Registry, Type};
use mlirformat::func::{Call, CallIndirect, CallParts, Constant};

use crate::rewrite::{Canonicalize, Pattern, Rewriter};

/// `call_indirect (func.constant @f)(args)` to `call @f(args)`
pub struct CallIndirectOfConstant;

impl<'a, O: Registry + Contains<CallIndirect<'a>> + Contains<Constant<'a>> + Contains<Call<'a>>> Pattern<'a, O> for CallIndirectOfConstant {
    const NAME: &'static str = "CallIndirectOfConstant";

    fn matches(op: &O) -> bool {
        Contains::<CallIndirect<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let b = rw.ssa();
        let callee = b.operand(op, 0);
        let Some(callee @ Attribute::SymbolRef(_)) = b.defining_op(callee).and_then(|d| b.get::<Constant<'a>>(d)).map(|c| c.value.clone()) else { return false };
        let args: Vec<_> = b.operands(op)[1..].to_vec();
        let arg_types: Vec<Type<'a>> = args.iter().map(|v| b.value_type(*v).clone()).collect();
        let results: Vec<Type<'a>> = b.results(op).iter().map(|v| b.value_type(*v).clone()).collect();
        let state = Call::state(CallParts { operands: args, arg_types, results }, Vec::new(), None);
        rw.replace_with(op, Call { callee, ..Default::default() }, state);
        true
    }
}

impl<'a, O: Registry + Contains<CallIndirect<'a>> + Contains<Constant<'a>> + Contains<Call<'a>>> Canonicalize<'a, O> for CallIndirect<'a> {
    type Patterns = (CallIndirectOfConstant, ());
}
