//! `populateTosaToMLProgramConversionPatterns` (TosaToMLProgram.cpp): TOSA's variables
//! `ml_program` globals

use alloc::vec::Vec;

use mlirformat::{ml_program, tosa, Attribute, Const, Str, Type};

use crate::patterns;
use crate::{ConversionRewriter as Cr, OpId, ValueId};

pub struct TosaToMlProgram;

impl TosaToMlProgram {
    /// `@name` of the variable `name` names
    fn symbol<'a>(name: &Attribute<'a>) -> Attribute<'a> {
        match name {
            Attribute::Str { lit, .. } => Attribute::SymbolRef(alloc::vec![lit.clone()]),
            a => a.clone(),
        }
    }
}

#[patterns]
impl TosaToMlProgram {
    /// `VariableOpConverter`: a private mutable global of the variable's tensor type
    /// (`getVariableType`) and initial value
    #[convert(tosa::VariableOp)]
    fn variable<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], v: tosa::VariableOp<'a>) -> bool {
        let Some(shape) = Const::try_from(&v.var_shape).ok().and_then(|c| c.ints()) else { return false };
        let Attribute::Type(elem) = &v.type_ else { return false };
        let ty = Type::tensor(&shape, elem.clone());
        cr.replace_by(op, ml_program::GlobalOp { sym_name: v.sym_name, type_: Attribute::Type(ty), is_mutable: true, value: v.initial_value, sym_visibility: Some(Attribute::Str { lit: Str::Borrowed("private"), ty: None }), ..Default::default() });
        true
    }

    /// `VariableWriteOpConverter`
    #[convert(tosa::VariableWriteOp)]
    fn variable_write<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], w: tosa::VariableWriteOp<'a>) -> bool {
        cr.replace_by(op, ml_program::GlobalStoreOp { value: w.input1, global: Self::symbol(&w.name), value_ty: w.input1_ty, ..Default::default() });
        true
    }

    /// `VariableReadOpConverter`
    #[convert(tosa::VariableReadOp)]
    fn variable_read<'a>(cr: &mut Cr<'_, 'a, '_>, op: OpId, _: &[Vec<ValueId>], r: tosa::VariableReadOp<'a>) -> bool {
        cr.replace_by(op, ml_program::GlobalLoadOp { global: Self::symbol(&r.name), result: r.output1, ..Default::default() });
        true
    }
}

// ---- moved here as it was from crates/mlirpass/src/legacy/passes/tosa/tosa_to_ml_program.rs, to port onto SSA<O> ----

use mlirformat::Error;

use crate::pass;
use crate::{Body, ConversionConfig, ConversionPatterns, ConversionTarget, Converter, Mode, OpId, TosaToMlProgram};

/// TosaToMLProgram (TosaToMLProgramPass.cpp): TOSA's variables `ml_program` globals, a partial
/// conversion
#[pass("tosa-to-mlprogram", on = "builtin.module", ty = TosaToMlProgramPass)]
pub fn tosa_to_ml_program<'a>(body: &mut Body<'a>, op: OpId) -> Result<(), Error> {
    let mut patterns = ConversionPatterns::default();
    TosaToMlProgram::populate(&mut patterns);
    let mut target = ConversionTarget::default();
    target.illegal_op(crate::op_key!(mlirformat::tosa::VariableOp)).illegal_op(crate::op_key!(mlirformat::tosa::VariableReadOp)).illegal_op(crate::op_key!(mlirformat::tosa::VariableWriteOp)).legal_dialect("ml_program");
    Converter::new(&target, &patterns, ConversionConfig::default()).apply(body, &[op], Mode::Partial)
}
