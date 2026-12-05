//! `convert-shape-constraints` (upstream `ConvertShapeConstraints.cpp`, ShapeToStandard.td):
//! shape constraints checked eagerly by `cf.assert`, their witnesses satisfied

use alloc::string::String;
use alloc::vec::Vec;
use mlircontext::{Attribute, Contains, OpId, Str, Type, ValueId, SSA};
use mlirformat::{cf, shape};
use moremath::Executor;

use crate::pass::{Options, Pass};
use crate::rewrite::{apply_greedily, Folding, GreedyConfig, Pattern, Rewriter, Rewrites, Selection};

/// The ops the patterns look at or make
pub trait ShapeConstraintsRegistry<'a>: mlirformat::Registry<'a> + Contains<shape::CstrBroadcastableOp<'a>> + Contains<shape::CstrEqOp<'a>> + Contains<shape::CstrRequireOp<'a>> + Contains<shape::IsBroadcastableOp<'a>> + Contains<shape::ShapeEqOp<'a>> + Contains<shape::ConstWitnessOp<'a>> + Contains<cf::Assert<'a>> {}

impl<'a, O> ShapeConstraintsRegistry<'a> for O where O: mlirformat::Registry<'a> + Contains<shape::CstrBroadcastableOp<'a>> + Contains<shape::CstrEqOp<'a>> + Contains<shape::CstrRequireOp<'a>> + Contains<shape::IsBroadcastableOp<'a>> + Contains<shape::ShapeEqOp<'a>> + Contains<shape::ConstWitnessOp<'a>> + Contains<cf::Assert<'a>> {}

/// `op`'s shapes and their types, its result's type
fn shapes<'a, O: ShapeConstraintsRegistry<'a>>(rw: &Rewriter<'_, 'a, O>, op: OpId) -> (Vec<ValueId>, Vec<Type<'a>>, Type<'a>) {
    let ssa = rw.ssa();
    let vs: Vec<ValueId> = ssa.operands(op).to_vec();
    let ts = vs.iter().map(|v| ssa.value_type(*v).clone()).collect();
    (vs, ts, ssa.value_type(ssa.result(op, 0)).clone())
}

fn require<'a, O: ShapeConstraintsRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId, pred: ValueId, msg: &'static str, result: Type<'a>) {
    let parts = shape::CstrRequireOpParts { pred, pred_ty: Type::I1, result };
    rw.replace_with(op, shape::CstrRequireOp { msg: Attribute::Str { lit: Str::Borrowed(msg), ty: None } }, shape::CstrRequireOp::state(parts, Vec::new(), None));
}

/// `CstrBroadcastableToRequire`: `shape.cstr_require` of `shape.is_broadcastable`
pub struct CstrBroadcastableToRequire;

impl<'a, O: ShapeConstraintsRegistry<'a>> Pattern<'a, O> for CstrBroadcastableToRequire {
    const NAME: &'static str = "CstrBroadcastableToRequire";

    fn matches(op: &O) -> bool {
        Contains::<shape::CstrBroadcastableOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let (shapes, shapes_ty, result) = shapes(rw, op);
        rw.set_before(op);
        let pred = rw.put(shape::IsBroadcastableOp::default(), shape::IsBroadcastableOp::state(shape::IsBroadcastableOpParts { shapes, shapes_ty, result: Type::I1 }, Vec::new(), None));
        require(rw, op, pred, "required broadcastable shapes", result);
        true
    }
}

/// `CstrEqToRequire`: `shape.cstr_require` of `shape.shape_eq`
pub struct CstrEqToRequire;

impl<'a, O: ShapeConstraintsRegistry<'a>> Pattern<'a, O> for CstrEqToRequire {
    const NAME: &'static str = "CstrEqToRequire";

    fn matches(op: &O) -> bool {
        Contains::<shape::CstrEqOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let (shapes, shapes_ty, result) = shapes(rw, op);
        rw.set_before(op);
        let pred = rw.put(shape::ShapeEqOp::default(), shape::ShapeEqOp::state(shape::ShapeEqOpParts { shapes, shapes_ty, result: Type::I1 }, Vec::new(), None));
        require(rw, op, pred, "required equal shapes", result);
        true
    }
}

/// `ConvertCstrRequireOp`: `cf.assert` of its predicate, its witness `shape.const_witness true`
pub struct ConvertCstrRequireOp;

impl<'a, O: ShapeConstraintsRegistry<'a>> Pattern<'a, O> for ConvertCstrRequireOp {
    const NAME: &'static str = "ConvertCstrRequireOp";

    fn matches(op: &O) -> bool {
        Contains::<shape::CstrRequireOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let ssa = rw.ssa();
        let Some(c) = ssa.get::<shape::CstrRequireOp<'a>>(op) else { return false };
        let Attribute::Str { lit, .. } = &c.msg else { return false };
        let msg = String::from(&**lit);
        let (pred, result) = (ssa.operand(op, 0), ssa.value_type(ssa.result(op, 0)).clone());
        rw.set_before(op);
        rw.create(cf::Assert { msg, ..Default::default() }, cf::Assert::state(cf::AssertParts { arg: pred, arg_ty: Type::I1 }, Vec::new(), None));
        rw.replace_with(op, shape::ConstWitnessOp { passing: Attribute::Bool(true) }, shape::ConstWitnessOp::state(shape::ConstWitnessOpParts { result }, Vec::new(), None));
        true
    }
}

/// `convert-shape-constraints`: the patterns applied greedily in the op's regions
pub struct ConvertShapeConstraints;

impl<'a, O: Rewrites<'a> + ShapeConstraintsRegistry<'a>, X: Executor + Sync> Pass<'a, O, X> for ConvertShapeConstraints {
    const NAME: &'static str = "convert-shape-constraints";

    fn run(ssa: &mut SSA<'a, O>, op: OpId, _: &Options<'_>, _: &X) -> Result<(), mlircontext::Error> {
        let patterns: Selection<'a, O, (CstrBroadcastableToRequire, (CstrEqToRequire, (ConvertCstrRequireOp, ())))> = Selection::all();
        let _ = apply_greedily::<O, _, Folding>(ssa, op, &patterns, &GreedyConfig::default());
        Ok(())
    }
}
