//! mlirpass's side of MLIR 23.1.5's `func` dialect: which of its ops fold, the canonicalization
//! patterns of its ops, how it makes constants (`func.constant` of a symbol).

use mlircontext::{Attribute, BlockId, Contains, OpId, RegionId, Registry, Type, ValueId, SSA};
use mlirformat::cf;
use mlirformat::func::{Call, CallIndirect, Constant, ConstantParts, Return};

use crate::rewrite::{Canonicalize, DialectRewrites, Materialize, Rewriter};

mod call_indirect;

impl<'a, O: Registry + Contains<CallIndirect<'a>> + Contains<Constant<'a>> + Contains<Call<'a>> + Contains<Return<'a>> + Contains<cf::Br<'a>>> DialectRewrites<'a, O> for mlirformat::func::FuncDialect<'a> {
    type Folds = ();
    type Canonicalizations = <CallIndirect<'a> as Canonicalize<'a, O>>::Patterns;
    type Constants = FuncConstants;

    // upstream `FuncInlinerInterface`: everything of func may be inlined; a `func.return`
    // inlined branches to the block after the call, or gives the call's results

    fn is_legal_to_inline_call(_: &SSA<'a, O>, _: OpId, _: OpId, _: bool) -> bool {
        true
    }

    fn is_legal_to_inline_region(_: &SSA<'a, O>, _: RegionId, _: RegionId, _: bool) -> bool {
        true
    }

    fn is_legal_to_inline_op(_: &SSA<'a, O>, _: OpId, _: RegionId, _: bool) -> bool {
        true
    }

    fn handle_terminator_block(rw: &mut Rewriter<'_, 'a, O>, op: OpId, new_dest: BlockId) {
        if !rw.ssa().is::<Return<'a>>(op) {
            return;
        }
        let vals = rw.ssa().operands(op).to_vec();
        let types = vals.iter().map(|v| rw.ssa().value_type(*v).clone()).collect();
        let loc = rw.ssa().loc(op).cloned();
        let parts = cf::BrParts { dest: new_dest, dest_operands: vals, dest_types: types };
        rw.replace_with(op, cf::Br::default(), cf::Br::state(parts, alloc::vec::Vec::new(), loc));
    }

    fn handle_terminator_values(rw: &mut Rewriter<'_, 'a, O>, op: OpId, values: &[ValueId]) {
        if !rw.ssa().is::<Return<'a>>(op) {
            return;
        }
        let returned = rw.ssa().operands(op).to_vec();
        for (v, r) in values.iter().zip(returned) {
            rw.replace_all_uses(*v, r);
        }
    }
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
