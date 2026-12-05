//! `tosa-to-mlprogram` (upstream `TosaToMLProgram.cpp`): TOSA's variables as `ml_program`
//! globals, their reads and writes as global loads and stores

use alloc::vec::Vec;
use mlircontext::{Attribute, Const, Contains, OpId, Str, Type, SSA};
use mlirformat::{ml_program, tosa};
use moremath::Executor;

use crate::pass::{Options, Pass};
use crate::rewrite::{apply_partial_conversion, IsOp, Pattern, Rewriter, Selection};

/// The ops the patterns look at or make
pub(crate) trait TosaMlProgramRegistry<'a>: mlirformat::Registry<'a> + Contains<tosa::VariableOp<'a>> + Contains<tosa::VariableReadOp<'a>> + Contains<tosa::VariableWriteOp<'a>> + Contains<ml_program::GlobalOp<'a>> + Contains<ml_program::GlobalLoadOp<'a>> + Contains<ml_program::GlobalStoreOp<'a>> {}

impl<'a, O> TosaMlProgramRegistry<'a> for O where O: mlirformat::Registry<'a> + Contains<tosa::VariableOp<'a>> + Contains<tosa::VariableReadOp<'a>> + Contains<tosa::VariableWriteOp<'a>> + Contains<ml_program::GlobalOp<'a>> + Contains<ml_program::GlobalLoadOp<'a>> + Contains<ml_program::GlobalStoreOp<'a>> {}

/// `@name` of the variable `name` names
fn symbol<'a>(name: &Attribute<'a>) -> Attribute<'a> {
    match name {
        Attribute::Str { lit, .. } => Attribute::SymbolRef(alloc::vec![lit.clone()]),
        a => a.clone(),
    }
}

/// `VariableOpConverter`: a private mutable global of the variable's tensor type and initial value
pub struct VariableOpConverter;

impl<'a, O: TosaMlProgramRegistry<'a>> Pattern<'a, O> for VariableOpConverter {
    const NAME: &'static str = "VariableOpConverter";

    fn matches(op: &O) -> bool {
        Contains::<tosa::VariableOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let Some(v) = rw.ssa().get::<tosa::VariableOp<'a>>(op).cloned() else { return false };
        let Some(shape) = Const::try_from(&v.var_shape).ok().and_then(|c| c.ints()) else { return false };
        let Attribute::Type(elem) = &v.type_ else { return false };
        let ty = Type::tensor(&shape, elem.clone());
        let g = ml_program::GlobalOp { sym_name: v.sym_name, type_: Attribute::Type(ty), is_mutable: true, value: v.initial_value, sym_visibility: Some(Attribute::Str { lit: Str::Borrowed("private"), ty: None }) };
        rw.replace_with(op, g, ml_program::GlobalOp::state(ml_program::GlobalOpParts { __lifetime: core::marker::PhantomData }, Vec::new(), None));
        true
    }
}

/// `VariableWriteOpConverter`
pub struct VariableWriteOpConverter;

impl<'a, O: TosaMlProgramRegistry<'a>> Pattern<'a, O> for VariableWriteOpConverter {
    const NAME: &'static str = "VariableWriteOpConverter";

    fn matches(op: &O) -> bool {
        Contains::<tosa::VariableWriteOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let Some(name) = rw.ssa().get::<tosa::VariableWriteOp<'a>>(op).map(|w| symbol(&w.name)) else { return false };
        let p = tosa::VariableWriteOp::parts(rw.ssa(), op);
        let parts = ml_program::GlobalStoreOpParts { value: p.input1, value_ty: p.input1_ty };
        rw.replace_with(op, ml_program::GlobalStoreOp { global: name }, ml_program::GlobalStoreOp::state(parts, Vec::new(), None));
        true
    }
}

/// `VariableReadOpConverter`
pub struct VariableReadOpConverter;

impl<'a, O: TosaMlProgramRegistry<'a>> Pattern<'a, O> for VariableReadOpConverter {
    const NAME: &'static str = "VariableReadOpConverter";

    fn matches(op: &O) -> bool {
        Contains::<tosa::VariableReadOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let Some(name) = rw.ssa().get::<tosa::VariableReadOp<'a>>(op).map(|r| symbol(&r.name)) else { return false };
        let p = tosa::VariableReadOp::parts(rw.ssa(), op);
        let parts = ml_program::GlobalLoadOpParts { result: p.output1 };
        rw.replace_with(op, ml_program::GlobalLoadOp { global: name }, ml_program::GlobalLoadOp::state(parts, Vec::new(), None));
        true
    }
}

/// `tosa-to-mlprogram`, on a `builtin.module`: TOSA's variable ops illegal
pub struct TosaToMlProgram;

impl<'a, O: TosaMlProgramRegistry<'a>, X: Executor + Sync> Pass<'a, O, X> for TosaToMlProgram {
    const NAME: &'static str = "tosa-to-mlprogram";
    const ANCHOR: Option<&'static str> = Some("builtin.module");

    fn run(ssa: &mut SSA<'a, O>, op: OpId, _: &Options<'_>, _: &X) -> Result<(), mlircontext::Error> {
        let patterns: Selection<'a, O, (VariableOpConverter, (VariableWriteOpConverter, (VariableReadOpConverter, ())))> = Selection::all();
        apply_partial_conversion::<O, _, (), (IsOp<tosa::VariableOp<'a>>, (IsOp<tosa::VariableReadOp<'a>>, (IsOp<tosa::VariableWriteOp<'a>>, ())))>(ssa, op, &patterns)
    }
}
