//! `convert-scf-to-emitc` (upstream `SCFToEmitC.cpp`): `scf.for` / `scf.if` / `scf.index_switch`
//! / `scf.while` as emitc's for, if, switch and do; results and loop-carried values through
//! `emitc.variable`s assigned by the yields and loaded after

use alloc::vec;
use alloc::vec::Vec;
use mlircontext::{Attribute, BlockId, Contains, Error, OpId, RegionId, Type, ValueId, SSA};
use mlirformat::emitc::EmitcType;
use mlirformat::{builtin, emitc, scf};
use moremath::Executor;

use super::_emitc::EmitcTypes;
use crate::pass::{Options, Pass};
use crate::rewrite::{apply_type_conversion, IsOp, Pattern, Rewriter, Selection, TypeConversion};

/// The ops the patterns look at or make
pub(crate) trait ScfEmitcRegistry<'a>:
    mlirformat::Registry<'a> + Contains<builtin::UnrealizedConversionCast<'a>> + Contains<scf::For<'a>> + Contains<scf::If<'a>> + Contains<scf::IndexSwitch<'a>> + Contains<scf::While<'a>> + Contains<emitc::VariableOp<'a>> + Contains<emitc::AssignOp<'a>> + Contains<emitc::LoadOp<'a>> + Contains<emitc::YieldOp<'a>> + Contains<emitc::ForOp<'a>> + Contains<emitc::IfOp<'a>> + Contains<emitc::SwitchOp<'a>> + Contains<emitc::DoOp<'a>> + Contains<emitc::ExpressionOp<'a>>
{
}

impl<'a, O> ScfEmitcRegistry<'a> for O where
    O: mlirformat::Registry<'a> + Contains<builtin::UnrealizedConversionCast<'a>> + Contains<scf::For<'a>> + Contains<scf::If<'a>> + Contains<scf::IndexSwitch<'a>> + Contains<scf::While<'a>> + Contains<emitc::VariableOp<'a>> + Contains<emitc::AssignOp<'a>> + Contains<emitc::LoadOp<'a>> + Contains<emitc::YieldOp<'a>> + Contains<emitc::ForOp<'a>> + Contains<emitc::IfOp<'a>> + Contains<emitc::SwitchOp<'a>> + Contains<emitc::DoOp<'a>> + Contains<emitc::ExpressionOp<'a>>
{
}


/// The variables holding values, and the types they hold
type Vars<'a> = Vec<(ValueId, Type<'a>)>;

fn variable<'a, O: ScfEmitcRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, ty: &Type<'a>) -> ValueId {
    let v = emitc::VariableOp { value: Attribute::dialect("emitc.opaque", "<\"\">") };
    rw.put(v, emitc::VariableOp::state(emitc::VariableOpParts { result: EmitcType::lvalue(ty) }, Vec::new(), None))
}

/// A variable for each result of `op`, made before it
fn result_vars<'a, O: ScfEmitcRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId, types: &[Type<'a>]) -> Vars<'a> {
    let saved = rw.insertion();
    rw.set_before(op);
    let vars = types.iter().map(|t| (variable(rw, t), t.clone())).collect();
    if let Some(at) = saved {
        rw.set_insertion(at);
    }
    vars
}

fn assign<'a, O: ScfEmitcRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, values: &[ValueId], vars: &Vars<'a>) {
    for (v, (var, _)) in values.iter().zip(vars) {
        let (var_ty, value_ty) = (rw.ssa().value_type(*var).clone(), rw.ssa().value_type(*v).clone());
        rw.create(emitc::AssignOp::default(), emitc::AssignOp::state(emitc::AssignOpParts { var: *var, value: *v, var_ty, value_ty }, Vec::new(), None));
    }
}

fn load_one<'a, O: ScfEmitcRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, var: ValueId, ty: Type<'a>) -> ValueId {
    let operand_ty = rw.ssa().value_type(var).clone();
    rw.put(emitc::LoadOp::default(), emitc::LoadOp::state(emitc::LoadOpParts { operand: var, operand_ty, result: ty }, Vec::new(), None))
}

fn load<'a, O: ScfEmitcRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, vars: &Vars<'a>) -> Vec<ValueId> {
    vars.iter().map(|(var, ty)| load_one(rw, *var, ty.clone())).collect()
}

/// `values` as the conversion makes them, at the insertion point
fn remapped<'a, O: ScfEmitcRegistry<'a>, T: TypeConversion>(rw: &mut Rewriter<'_, 'a, O>, values: &[ValueId]) -> Option<Vec<ValueId>> {
    values
        .iter()
        .map(|v| {
            let t = T::convert_one(rw.ssa().value_type(*v))?;
            Some(rw.materialize(*v, t))
        })
        .collect()
}

fn emitc_yield<'a, O: ScfEmitcRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, result: Vec<ValueId>) {
    let result_ty = result.iter().map(|v| rw.ssa().value_type(*v).clone()).collect();
    rw.create(emitc::YieldOp::default(), emitc::YieldOp::state(emitc::YieldOpParts { result, result_ty }, Vec::new(), None));
}

/// The yield `yield_op` as the assignment of its values to `vars` and an empty `emitc.yield`
fn lower_yield<'a, O: ScfEmitcRegistry<'a>, T: TypeConversion>(rw: &mut Rewriter<'_, 'a, O>, vars: &Vars<'a>, yield_op: OpId) -> bool {
    let saved = rw.insertion();
    rw.set_before(yield_op);
    let operands: Vec<ValueId> = rw.ssa().operands(yield_op).to_vec();
    let Some(values) = remapped::<O, T>(rw, &operands) else { return false };
    assign(rw, &values, vars);
    emitc_yield(rw, Vec::new());
    rw.erase_op(yield_op);
    if let Some(at) = saved {
        rw.set_insertion(at);
    }
    true
}

fn terminator<'a, O: ScfEmitcRegistry<'a>>(ssa: &SSA<'a, O>, region: RegionId) -> Option<OpId> {
    ssa.blocks(region).last().and_then(|b| ssa.last_op(*b))
}

fn lower_region<'a, O: ScfEmitcRegistry<'a>, T: TypeConversion>(rw: &mut Rewriter<'_, 'a, O>, vars: &Vars<'a>, region: RegionId, into: RegionId) -> bool {
    rw.inline_region(region, into, 0);
    let Some(t) = terminator(rw.ssa(), into) else { return false };
    lower_yield::<O, T>(rw, vars, t)
}

/// Every block of `region` given the converted argument types
fn convert_region<'a, O: ScfEmitcRegistry<'a>, T: TypeConversion>(rw: &mut Rewriter<'_, 'a, O>, region: RegionId) -> bool {
    let blocks: Vec<BlockId> = rw.ssa().blocks(region).to_vec();
    blocks.into_iter().all(|b| rw.convert_block_args::<T>(b).is_some())
}

fn converted_results<'a, O: ScfEmitcRegistry<'a>, T: TypeConversion>(ssa: &SSA<'a, O>, op: OpId) -> Option<Vec<Type<'a>>> {
    ssa.results(op).iter().map(|r| T::convert_one(ssa.value_type(*r))).collect()
}

fn for_op<'a, O: ScfEmitcRegistry<'a>, T: TypeConversion>(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
    let ssa = rw.ssa();
    if ssa.get::<scf::For<'a>>(op).is_some_and(|f| f.unsigned_cmp) {
        return false;
    }
    let Some(types) = converted_results::<O, T>(ssa, op) else { return false };
    let region = ssa.regions(op)[0];
    if ssa.operands(op).iter().any(|v| T::convert_one(ssa.value_type(*v)).is_none()) || ssa.blocks(region).iter().any(|b| ssa.args(*b).iter().any(|a| T::convert_one(ssa.value_type(*a)).is_none())) {
        return false;
    }
    rw.set_before(op);
    let Some(ops) = rw.converted_operands::<T>(op) else { return false };
    let vars = result_vars(rw, op, &types);
    assign(rw, &ops[3..], &vars);
    let iv = rw.ssa().value_type(ops[0]).clone();
    let new_region = rw.modify(op, |s| s.create_region());
    let parts = emitc::ForOpParts { lower_bound: ops[0], upper_bound: ops[1], step: ops[2], region: new_region, lower_bound_ty: iv.clone() };
    let new = rw.create(emitc::ForOp::default(), emitc::ForOp::state(parts, Vec::new(), None));
    let r = rw.ssa().regions(new)[0];
    let body = rw.create_block(r, core::slice::from_ref(&iv));
    let saved = rw.insertion();
    rw.set_end(body);
    let mut replacing = vec![rw.ssa().args(body)[0]];
    replacing.extend(load(rw, &vars));
    if let Some(at) = saved {
        rw.set_insertion(at);
    }
    if !convert_region::<O, T>(rw, region) {
        return false;
    }
    let scf_body = rw.ssa().blocks(region)[0];
    rw.merge_blocks(scf_body, body, &replacing);
    let Some(t) = rw.ssa().last_op(body) else { return false };
    if !lower_yield::<O, T>(rw, &vars, t) {
        return false;
    }
    let results = load(rw, &vars);
    rw.replace_converted(op, &results);
    true
}

fn if_op<'a, O: ScfEmitcRegistry<'a>, T: TypeConversion>(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
    let Some(types) = converted_results::<O, T>(rw.ssa(), op) else { return false };
    rw.set_before(op);
    let Some(condition) = rw.converted_operand::<T>(op, 0) else { return false };
    let vars = result_vars(rw, op, &types);
    let (then_region, else_region) = (rw.modify(op, |s| s.create_region()), rw.modify(op, |s| s.create_region()));
    let condition_ty = rw.ssa().value_type(condition).clone();
    let new = rw.create(emitc::IfOp::default(), emitc::IfOp::state(emitc::IfOpParts { condition, then_region, else_region, condition_ty }, Vec::new(), None));
    let from: Vec<RegionId> = rw.ssa().regions(op).to_vec();
    let into: Vec<RegionId> = rw.ssa().regions(new).to_vec();
    if !lower_region::<O, T>(rw, &vars, from[0], into[0]) {
        return false;
    }
    if !rw.ssa().blocks(from[1]).is_empty() && !lower_region::<O, T>(rw, &vars, from[1], into[1]) {
        return false;
    }
    rw.set_after(op);
    let results = load(rw, &vars);
    rw.replace_converted(op, &results);
    true
}

fn switch_op<'a, O: ScfEmitcRegistry<'a>, T: TypeConversion>(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
    let Some(types) = converted_results::<O, T>(rw.ssa(), op) else { return false };
    let Some(cases) = rw.ssa().get::<scf::IndexSwitch<'a>>(op).map(|s| s.cases.clone()) else { return false };
    rw.set_before(op);
    let Some(arg) = rw.converted_operand::<T>(op, 0) else { return false };
    let vars = result_vars(rw, op, &types);
    let from: Vec<RegionId> = rw.ssa().regions(op).to_vec();
    let default_region = rw.modify(op, |s| s.create_region());
    let case_regions = (1..from.len()).map(|_| rw.modify(op, |s| s.create_region())).collect();
    let arg_ty = rw.ssa().value_type(arg).clone();
    let new = rw.create(emitc::SwitchOp { cases }, emitc::SwitchOp::state(emitc::SwitchOpParts { arg, default_region, case_regions, arg_ty }, Vec::new(), None));
    let into: Vec<RegionId> = rw.ssa().regions(new).to_vec();
    for i in (1..from.len()).chain([0]) {
        if !lower_region::<O, T>(rw, &vars, from[i], into[i]) {
            return false;
        }
    }
    rw.set_after(op);
    let results = load(rw, &vars);
    rw.replace_converted(op, &results);
    true
}

fn while_op<'a, O: ScfEmitcRegistry<'a>, T: TypeConversion>(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
    let ssa = rw.ssa();
    let Some(types) = converted_results::<O, T>(ssa, op) else { return false };
    let [before, after] = ssa.regions(op)[..] else { return false };
    let convertible = |r: RegionId| ssa.blocks(r).iter().all(|b| ssa.args(*b).iter().all(|a| T::convert_one(ssa.value_type(*a)).is_some()));
    if !convertible(before) || !convertible(after) || ssa.blocks(before).is_empty() || ssa.blocks(after).is_empty() {
        return false;
    }
    rw.set_before(op);
    let Some(inits) = rw.converted_operands::<T>(op) else { return false };
    let results = result_vars(rw, op, &types);
    let mut loop_vars = Vec::new();
    for init in inits {
        let ty = rw.ssa().value_type(init).clone();
        let var = variable(rw, &ty);
        assign(rw, &[init], &vec![(var, ty.clone())]);
        loop_vars.push((var, ty));
    }
    let i1 = Type::int(1);
    let cond_var = variable(rw, &i1);
    let (body_region, condition_region) = (rw.modify(op, |s| s.create_region()), rw.modify(op, |s| s.create_region()));
    let lowered = rw.create(emitc::DoOp::default(), emitc::DoOp::state(emitc::DoOpParts { body_region, condition_region, __lifetime: core::marker::PhantomData }, Vec::new(), None));
    if !convert_region::<O, T>(rw, before) || !convert_region::<O, T>(rw, after) {
        return false;
    }
    let [body_region, cond_region] = rw.ssa().regions(lowered)[..] else { return false };
    let before_block = rw.ssa().blocks(before)[0];
    let body_block = rw.create_block(body_region, &[]);
    rw.set_start(body_block);
    let replacing = load(rw, &loop_vars);
    rw.merge_blocks(before_block, body_block, &replacing);
    let Some(cond_op) = terminator(rw.ssa(), body_region) else { return false };
    rw.set_before(cond_op);
    let operands: Vec<ValueId> = rw.ssa().operands(cond_op).to_vec();
    let Some(args) = remapped::<O, T>(rw, &operands[1..]) else { return false };
    assign(rw, &args, &results);
    let Some(condition) = remapped::<O, T>(rw, &operands[..1]).and_then(|c| c.first().copied()) else { return false };
    assign(rw, &[condition], &vec![(cond_var, i1.clone())]);
    let after_block = rw.ssa().blocks(after)[0];
    if rw.ssa().block_len(after_block) > 1 {
        let (then_region, else_region) = (rw.modify(op, |s| s.create_region()), rw.modify(op, |s| s.create_region()));
        let if_op = rw.create(emitc::IfOp::default(), emitc::IfOp::state(emitc::IfOpParts { condition, then_region, else_region, condition_ty: i1.clone() }, Vec::new(), None));
        let then = rw.ssa().regions(if_op)[0];
        let if_body = rw.create_block(then, &[]);
        rw.set_end(if_body);
        rw.merge_blocks(after_block, if_body, &args);
        let Some(y) = rw.ssa().last_op(if_body) else { return false };
        if !lower_yield::<O, T>(rw, &loop_vars, y) {
            return false;
        }
    }
    rw.erase_op(cond_op);
    let cond_block = rw.create_block(cond_region, &[]);
    rw.set_start(cond_block);
    let lv = EmitcType::lvalue(&i1);
    let expr_region = rw.modify(op, |s| s.create_region());
    let parts = emitc::ExpressionOpParts { defs: vec![cond_var], region: expr_region, defs_ty: vec![lv.clone()], result: i1.clone() };
    let expr = rw.create(emitc::ExpressionOp::default(), emitc::ExpressionOp::state(parts, Vec::new(), None));
    let er = rw.ssa().regions(expr)[0];
    let expr_block = rw.create_block(er, core::slice::from_ref(&lv));
    rw.set_start(expr_block);
    let arg = rw.ssa().args(expr_block)[0];
    let v = load_one(rw, arg, i1);
    emitc_yield(rw, vec![v]);
    rw.set_end(cond_block);
    let e = rw.ssa().result(expr, 0);
    emitc_yield(rw, vec![e]);
    rw.set_after(op);
    let values = load(rw, &results);
    rw.replace_converted(op, &values);
    true
}

#[derive(Clone, Copy)]
enum Kind {
    For,
    If,
    IndexSwitch,
    While,
}

/// A lowering, as a type
trait Lowering {
    const KIND: Kind;
    const NAME: &'static str;
}

/// `ForLowering`
pub struct ForLowering;
/// `IfLowering`
pub struct IfLowering;
/// `IndexSwitchOpLowering`
pub struct IndexSwitchOpLowering;
/// `WhileLowering`
pub struct WhileLowering;

impl Lowering for ForLowering {
    const KIND: Kind = Kind::For;
    const NAME: &'static str = "ForLowering";
}

impl Lowering for IfLowering {
    const KIND: Kind = Kind::If;
    const NAME: &'static str = "IfLowering";
}

impl Lowering for IndexSwitchOpLowering {
    const KIND: Kind = Kind::IndexSwitch;
    const NAME: &'static str = "IndexSwitchOpLowering";
}

impl Lowering for WhileLowering {
    const KIND: Kind = Kind::While;
    const NAME: &'static str = "WhileLowering";
}

/// The pattern of lowering `L`
pub struct ToEmitc<L, T = EmitcTypes<true, false>>(core::marker::PhantomData<(L, T)>);

impl<'a, O: ScfEmitcRegistry<'a>, L: Lowering, T: TypeConversion> Pattern<'a, O> for ToEmitc<L, T> {
    const NAME: &'static str = L::NAME;

    fn matches(op: &O) -> bool {
        match L::KIND {
            Kind::For => Contains::<scf::For<'a>>::as_op(op).is_some(),
            Kind::If => Contains::<scf::If<'a>>::as_op(op).is_some(),
            Kind::IndexSwitch => Contains::<scf::IndexSwitch<'a>>::as_op(op).is_some(),
            Kind::While => Contains::<scf::While<'a>>::as_op(op).is_some(),
        }
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        match L::KIND {
            Kind::For => for_op::<O, T>(rw, op),
            Kind::If => if_op::<O, T>(rw, op),
            Kind::IndexSwitch => switch_op::<O, T>(rw, op),
            Kind::While => while_op::<O, T>(rw, op),
        }
    }
}

/// The patterns, on type conversion `T`
pub(super) type PatternsOf<T> = (ToEmitc<ForLowering, T>, (ToEmitc<IfLowering, T>, (ToEmitc<IndexSwitchOpLowering, T>, (ToEmitc<WhileLowering, T>, ()))));

type Illegal<'a> = (IsOp<scf::For<'a>>, (IsOp<scf::If<'a>>, (IsOp<scf::IndexSwitch<'a>>, (IsOp<scf::While<'a>>, ()))));

/// `convert-scf-to-emitc`, on any op: scf's for, if, index_switch and while illegal
pub struct ConvertScfToEmitc;

impl<'a, O: ScfEmitcRegistry<'a>, X: Executor + Sync> Pass<'a, O, X> for ConvertScfToEmitc {
    const NAME: &'static str = "convert-scf-to-emitc";

    fn run(ssa: &mut SSA<'a, O>, op: OpId, _: &Options<'_>, _: &X) -> Result<(), Error> {
        let patterns: Selection<'a, O, PatternsOf<EmitcTypes<true, false>>> = Selection::all();
        apply_type_conversion::<O, _, (), Illegal<'a>>(ssa, op, &patterns)
    }
}
