//! `populateConvertShapeConstraintsConversionPatterns` (ConvertShapeConstraints.cpp,
//! ShapeToStandard.td): shape constraints eager checks, their witnesses satisfied

use alloc::string::String;

use mlirformat::{cf, shape, Attribute, Str, Type};

use crate::{OpId, PatternSet, Rewriter};

pub struct ShapeConstraints;

impl ShapeConstraints {
    pub fn patterns() -> PatternSet {
        let mut set = PatternSet::default();
        set.add(CstrBroadcastableToRequire);
        set.add(CstrEqToRequire);
        set.add(ConvertCstrRequireOp);
        set
    }
}

pub struct Rules;

#[crate::patterns]
impl Rules {
    /// `CstrBroadcastableToRequire`: `shape.cstr_require` of `shape.is_broadcastable`
    #[rewrite(shape::CstrBroadcastableOp)]
    fn cstr_broadcastable_to_require<'a>(rw: &mut Rewriter<'_, 'a>, op: OpId, c: shape::CstrBroadcastableOp<'a>) -> bool {
        rw.set_before(op);
        let pred = rw.put(shape::IsBroadcastableOp { shapes: c.shapes, shapes_ty: c.shapes_ty, result: Type::I1, ..Default::default() });
        rw.replace_by(op, shape::CstrRequireOp { pred, msg: Attribute::Str { lit: Str::Borrowed("required broadcastable shapes"), ty: None }, pred_ty: Type::I1, result: c.result, ..Default::default() });
        true
    }

    /// `CstrEqToRequire`: `shape.cstr_require` of `shape.shape_eq`
    #[rewrite(shape::CstrEqOp)]
    fn cstr_eq_to_require<'a>(rw: &mut Rewriter<'_, 'a>, op: OpId, c: shape::CstrEqOp<'a>) -> bool {
        rw.set_before(op);
        let pred = rw.put(shape::ShapeEqOp { shapes: c.shapes, shapes_ty: c.shapes_ty, result: Type::I1, ..Default::default() });
        rw.replace_by(op, shape::CstrRequireOp { pred, msg: Attribute::Str { lit: Str::Borrowed("required equal shapes"), ty: None }, pred_ty: Type::I1, result: c.result, ..Default::default() });
        true
    }

    /// `ConvertCstrRequireOp`: `cf.assert` of its predicate, its witness `shape.const_witness true`
    #[rewrite(shape::CstrRequireOp)]
    fn convert_cstr_require_op<'a>(rw: &mut Rewriter<'_, 'a>, op: OpId, c: shape::CstrRequireOp<'a>) -> bool {
        let msg = match &c.msg {
            Attribute::Str { lit, .. } => String::from(&**lit),
            _ => return false,
        };
        rw.set_before(op);
        rw.emit(cf::Assert { arg: c.pred, msg, arg_ty: Type::I1, ..Default::default() });
        rw.replace_by(op, shape::ConstWitnessOp { passing: Attribute::Bool(true), result: c.result, ..Default::default() });
        true
    }
}

// ---- moved here as it was from crates/mlirpass/src/legacy/passes/shape/convert_shape_constraints.rs, to port onto SSA<O> ----

use mlirformat::Error;

use crate::{Body, GreedyConfig, OpId, Run, ShapeConstraints};

/// ConvertShapeConstraints (ConvertShapeConstraints.cpp): shape constraints eager error
/// handling, applied greedily
#[crate::pass("convert-shape-constraints")]
pub struct ConvertShapeConstraints;

impl Run for ConvertShapeConstraints {
    fn run<'a>(&self, body: &mut Body<'a>, op: OpId, _: &crate::Exec<'_>) -> Result<(), Error> {
        let patterns = ShapeConstraints::patterns();
        for r in body[op].regions() {
            body.apply_greedily(r, &patterns, &GreedyConfig::default());
        }
        Ok(())
    }
}
