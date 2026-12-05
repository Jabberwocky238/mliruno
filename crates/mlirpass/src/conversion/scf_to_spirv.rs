//! `convert-scf-to-spirv` (upstream `SCFToSPIRV.cpp`): `scf.for` / `scf.while` as
//! `spirv.mlir.loop`, `scf.if` / `scf.index_switch` as `spirv.mlir.selection` (their control from a
//! `spirv.loop_control` / `spirv.selection_control` attribute, else `None`), their results through
//! `Function` variables stored by the `scf.yield`s; with arith's, index's, func's and memref's
//! patterns, as upstream's pass runs them

use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use mlircontext::{Attribute, BlockId, Contains, Error, OpId, RegionId, Type, ValueId, SSA};
use mlirformat::spirv::SpirvType;
use mlirformat::{builtin, scf, spirv};
use moremath::Executor;

use super::arith_to_spirv::ArithSpirvRegistry;
use super::func_to_spirv::FuncSpirvRegistry;
use super::memref_to_spirv::MemrefSpirvRegistry;
use super::index_to_spirv::IndexSpirvRegistry;
use crate::dialects::{SpirvConfig, SpirvDefaults, SpirvTypes};
use crate::pass::{Options, Pass};
use crate::rewrite::{apply_type_conversion, BothPatterns, Pattern, Rewriter, Selection};

/// The ops the patterns look at or make
pub(crate) trait ScfSpirvRegistry<'a>:
    mlirformat::Registry<'a> + Contains<builtin::UnrealizedConversionCast<'a>> + Contains<scf::For<'a>> + Contains<scf::If<'a>> + Contains<scf::While<'a>> + Contains<scf::IndexSwitch<'a>> + Contains<scf::YieldOp<'a>> + Contains<scf::ConditionOp<'a>> + Contains<spirv::LoopOp<'a>> + Contains<spirv::SelectionOp<'a>> + Contains<spirv::MergeOp<'a>> + Contains<spirv::BranchOp<'a>> + Contains<spirv::BranchConditionalOp<'a>> + Contains<spirv::SwitchOp<'a>> + Contains<spirv::VariableOp<'a>> + Contains<spirv::LoadOp<'a>> + Contains<spirv::StoreOp<'a>> + Contains<spirv::SLessThanOp<'a>> + Contains<spirv::ULessThanOp<'a>> + Contains<spirv::IAddOp<'a>>
{
}

impl<'a, O> ScfSpirvRegistry<'a> for O where
    O: mlirformat::Registry<'a> + Contains<builtin::UnrealizedConversionCast<'a>> + Contains<scf::For<'a>> + Contains<scf::If<'a>> + Contains<scf::While<'a>> + Contains<scf::IndexSwitch<'a>> + Contains<scf::YieldOp<'a>> + Contains<scf::ConditionOp<'a>> + Contains<spirv::LoopOp<'a>> + Contains<spirv::SelectionOp<'a>> + Contains<spirv::MergeOp<'a>> + Contains<spirv::BranchOp<'a>> + Contains<spirv::BranchConditionalOp<'a>> + Contains<spirv::SwitchOp<'a>> + Contains<spirv::VariableOp<'a>> + Contains<spirv::LoadOp<'a>> + Contains<spirv::StoreOp<'a>> + Contains<spirv::SLessThanOp<'a>> + Contains<spirv::ULessThanOp<'a>> + Contains<spirv::IAddOp<'a>>
{
}

fn types<'a, O: ScfSpirvRegistry<'a>>(rw: &Rewriter<'_, 'a, O>, vs: &[ValueId]) -> Vec<Type<'a>> {
    vs.iter().map(|v| rw.ssa().value_type(*v).clone()).collect()
}

/// Each of `vs` as the type `tc` makes of it
fn converted<'a, O: ScfSpirvRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, tc: &SpirvTypes, vs: &[ValueId]) -> Option<Vec<ValueId>> {
    vs.iter()
        .map(|v| {
            let to = tc.convert(rw.ssa().value_type(*v))?;
            Some(rw.materialize(*v, to))
        })
        .collect()
}

/// `spirv.Branch` to `target` at the insertion point
fn br<'a, O: ScfSpirvRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, target: BlockId, target_operands: Vec<ValueId>) -> OpId {
    let target_operands_ty = types(rw, &target_operands);
    rw.create(spirv::BranchOp::default(), spirv::BranchOp::state(spirv::BranchOpParts { target_operands, target, target_operands_ty }, Vec::new(), None))
}

/// `spirv.BranchConditional` of no operands at the insertion point
fn cond_br<'a, O: ScfSpirvRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, condition: ValueId, true_target: BlockId, true_target_operands: Vec<ValueId>, false_target: BlockId) {
    let parts = spirv::BranchConditionalOpParts {
        condition,
        condition_ty: rw.ssa().value_type(condition).clone(),
        true_target_operands_ty: types(rw, &true_target_operands),
        true_target_operands,
        false_target_operands: Vec::new(),
        false_target_operands_ty: Vec::new(),
        true_target,
        false_target,
    };
    rw.create(spirv::BranchConditionalOp::default(), spirv::BranchConditionalOp::state(parts, Vec::new(), None));
}

/// The control attribute `name` (`loop_control` / `selection_control`) `op` carries as
/// `spirv.<name>`, else `None`
fn control<'a, O: ScfSpirvRegistry<'a>>(rw: &Rewriter<'_, 'a, O>, op: OpId, name: &str) -> Attribute<'a> {
    let key = format!("spirv.{name}");
    let given = rw.ssa().attrs(op).iter().find(|a| *a.name == *key).and_then(|a| a.value.clone());
    given.filter(|a| matches!(a, Attribute::Extended { ext, .. } if *ext.name == *key)).unwrap_or_else(|| Attribute::dialect(&key, "<None>"))
}

/// A `spirv.mlir.loop` (`looped`) or `spirv.mlir.selection` before `op`, and its region
fn construct<'a, O: ScfSpirvRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId, looped: bool) -> (OpId, RegionId) {
    rw.set_before(op);
    let body = rw.modify(op, |s| s.create_region());
    let new = if looped {
        let loop_control = control(rw, op, "loop_control");
        rw.create(spirv::LoopOp { loop_control }, spirv::LoopOp::state(spirv::LoopOpParts { body, results: Vec::new() }, Vec::new(), None))
    } else {
        let selection_control = control(rw, op, "selection_control");
        rw.create(spirv::SelectionOp { selection_control }, spirv::SelectionOp::state(spirv::SelectionOpParts { body, results: Vec::new() }, Vec::new(), None))
    };
    (new, body)
}

/// A block of `tys` inserted at `index` of `region`
fn block_at<'a, O: ScfSpirvRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, anchor: OpId, region: RegionId, index: usize, tys: &[Type<'a>]) -> BlockId {
    rw.modify(anchor, |s| {
        let b = s.insert_block(region, index);
        for t in tys {
            s.add_arg(b, t.clone(), None);
        }
        b
    })
}

/// The merge block at the end of `region`, `spirv.mlir.merge` in it
fn merge_block<'a, O: ScfSpirvRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, anchor: OpId, region: RegionId) -> BlockId {
    let n = rw.ssa().blocks(region).len();
    let merge = block_at(rw, anchor, region, n, &[]);
    rw.set_end(merge);
    rw.create(spirv::MergeOp::default(), spirv::MergeOp::state(spirv::MergeOpParts { operands: Vec::new(), operands_ty: Vec::new() }, Vec::new(), None));
    merge
}

/// `region`'s blocks moved before `before`, its last one branching there
fn inline_before_merge<'a, O: ScfSpirvRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, from: RegionId, into: RegionId, merge: BlockId) -> Option<BlockId> {
    let first = *rw.ssa().blocks(from).first()?;
    let last = *rw.ssa().blocks(from).last()?;
    rw.set_end(last);
    br(rw, merge, Vec::new());
    let at = rw.ssa().blocks(into).iter().position(|b| *b == merge)?;
    rw.inline_region(from, into, at);
    Some(first)
}

fn function_ptr<'a>(t: Type<'a>) -> Type<'a> {
    SpirvType::ptr(t, "Function")
}

/// The variables of `op`'s results before `new`, their loads after it (each right after it, as
/// upstream's `replaceSCFOutputValue`), `op` replaced by the loads
fn output_values<'a, O: ScfSpirvRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, op: OpId, new: OpId, tys: &[Type<'a>]) -> Vec<ValueId> {
    let mut vars = Vec::new();
    let mut loads = Vec::new();
    for t in tys {
        rw.set_before(new);
        let pointer = function_ptr(t.clone());
        let var = rw.put(spirv::VariableOp { storage_class: Attribute::dialect("spirv.storage_class", "<Function>") }, spirv::VariableOp::state(spirv::VariableOpParts { initializer: Vec::new(), initializer_ty: Vec::new(), pointer: pointer.clone() }, Vec::new(), None));
        rw.set_after(new);
        loads.push(rw.put(spirv::LoadOp::default(), spirv::LoadOp::state(spirv::LoadOpParts { ptr: var, ptr_ty: pointer, value: t.clone() }, Vec::new(), None)));
        vars.push(var);
    }
    rw.replace_converted(op, &loads);
    vars
}

/// The `n` variables right before `construct` (as [`output_values`] made them)
fn output_vars<'a, O: ScfSpirvRegistry<'a>>(ssa: &SSA<'a, O>, construct: OpId, n: usize) -> Option<Vec<ValueId>> {
    let block = ssa.parent_block(construct)?;
    let ops: Vec<OpId> = ssa.block_ops(block).collect();
    let at = ops.iter().position(|o| *o == construct)?;
    let vars: Vec<OpId> = ops[..at].iter().rev().take(n).rev().copied().collect();
    (vars.len() == n && vars.iter().all(|v| ssa.is::<spirv::VariableOp<'a>>(*v))).then(|| vars.iter().map(|v| ssa.result(*v, 0)).collect())
}

/// `block`'s arguments replaced by `with` (cast back to their types where those differ), then
/// dropped (upstream's signature conversion remapping each input)
fn remap_args<'a, O: ScfSpirvRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, block: BlockId, with: &[ValueId]) {
    let args: Vec<ValueId> = rw.ssa().args(block).to_vec();
    for (a, w) in args.iter().zip(with) {
        let old = rw.ssa().value_type(*a).clone();
        rw.set_start(block);
        let v = rw.materialize(*w, old);
        rw.replace_all_uses(*a, v);
    }
    for i in (0..args.len()).rev() {
        rw.erase_arg(block, i);
    }
}

fn for_op<'a, O: ScfSpirvRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, tc: &SpirvTypes, op: OpId) -> bool {
    let unsigned = rw.ssa().get::<scf::For<'a>>(op).is_some_and(|f| f.unsigned_cmp);
    let operands: Vec<ValueId> = rw.ssa().operands(op).to_vec();
    rw.set_before(op);
    let Some(ops) = converted(rw, tc, &operands) else { return false };
    let (lb, ub, step, inits) = (ops[0], ops[1], ops[2], ops[3..].to_vec());
    let (new, region) = construct(rw, op, true);
    let entry = block_at(rw, op, region, 0, &[]);
    let merge = merge_block(rw, op, region);
    let mut tys = vec![rw.ssa().value_type(lb).clone()];
    tys.extend(types(rw, &inits));
    let header = block_at(rw, op, region, 1, &tys);
    let header_args: Vec<ValueId> = rw.ssa().args(header).to_vec();
    let iv = header_args[0];
    let for_region = rw.ssa().regions(op)[0];
    let body = rw.ssa().blocks(for_region)[0];
    remap_args(rw, body, &header_args);
    rw.inline_region(for_region, region, 2);
    let mut args = vec![lb];
    args.extend(inits.iter().copied());
    rw.set_end(entry);
    br(rw, header, args);
    rw.set_end(header);
    let (operand1, operand2, operand1_ty, result) = (iv, ub, rw.ssa().value_type(iv).clone(), Type::I1);
    let cmp = if unsigned {
        rw.put(spirv::ULessThanOp::default(), spirv::ULessThanOp::state(spirv::ULessThanOpParts { operand1, operand2, operand1_ty, result }, Vec::new(), None))
    } else {
        rw.put(spirv::SLessThanOp::default(), spirv::SLessThanOp::state(spirv::SLessThanOpParts { operand1, operand2, operand1_ty, result }, Vec::new(), None))
    };
    cond_br(rw, cmp, body, Vec::new(), merge);
    let blocks = rw.ssa().blocks(region).to_vec();
    let cont = blocks[blocks.len() - 2];
    rw.set_end(cont);
    let ivt = rw.ssa().value_type(iv).clone();
    let next = rw.put(spirv::IAddOp::default(), spirv::IAddOp::state(spirv::IAddOpParts { operand1: iv, operand2: step, result: ivt }, Vec::new(), None));
    br(rw, header, vec![next]);
    let init_tys = types(rw, &inits);
    output_values(rw, op, new, &init_tys);
    true
}

/// The converted types of `op`'s results
fn result_types<'a, O: ScfSpirvRegistry<'a>>(rw: &Rewriter<'_, 'a, O>, tc: &SpirvTypes, op: OpId) -> Option<Vec<Type<'a>>> {
    rw.ssa().results(op).iter().map(|r| tc.convert(rw.ssa().value_type(*r))).collect()
}

fn if_op<'a, O: ScfSpirvRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, tc: &SpirvTypes, op: OpId) -> bool {
    let Some(tys) = result_types(rw, tc, op) else { return false };
    let cond = rw.ssa().operand(op, 0);
    rw.set_before(op);
    let Some(&[cond]) = converted(rw, tc, &[cond]).as_deref() else { return false };
    let (new, region) = construct(rw, op, false);
    let merge = merge_block(rw, op, region);
    let header = block_at(rw, op, region, 0, &[]);
    let [then_r, else_r] = [0, 1].map(|i| rw.ssa().regions(op)[i]);
    let Some(then_block) = inline_before_merge(rw, then_r, region, merge) else { return false };
    let else_block = if rw.ssa().blocks(else_r).is_empty() { merge } else { inline_before_merge(rw, else_r, region, merge).unwrap_or(merge) };
    rw.set_end(header);
    cond_br(rw, cond, then_block, Vec::new(), else_block);
    output_values(rw, op, new, &tys);
    true
}

fn index_switch<'a, O: ScfSpirvRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, tc: &SpirvTypes, op: OpId) -> bool {
    let Some(tys) = result_types(rw, tc, op) else { return false };
    let Some(cases) = rw.ssa().get::<scf::IndexSwitch<'a>>(op).and_then(|s| s.cases.dense_values()) else { return false };
    let arg = rw.ssa().operand(op, 0);
    rw.set_before(op);
    let Some(&[selector]) = converted(rw, tc, &[arg]).as_deref() else { return false };
    let selector_ty = rw.ssa().value_type(selector).clone();
    let Type::Integer { width, .. } = selector_ty else { return false };
    let (new, region) = construct(rw, op, false);
    let merge = merge_block(rw, op, region);
    let header = block_at(rw, op, region, 0, &[]);
    let regions = rw.ssa().regions(op).to_vec();
    let mut targets = Vec::new();
    for r in &regions[1..] {
        let Some(b) = inline_before_merge(rw, *r, region, merge) else { return false };
        targets.push(b);
    }
    let Some(default_target) = inline_before_merge(rw, regions[0], region, merge) else { return false };
    rw.set_end(header);
    let lit_ty = Type::vector(&[cases.len() as i64], &[false], Type::int(width));
    let shown: Vec<String> = cases.iter().map(|c| format!("{c}")).collect();
    let literals = Attribute::Builtin { name: "dense".into(), body: format!("<[{}]>", shown.join(", ")).into(), ty: Some(lit_ty) };
    let props = spirv::SwitchOp { literals: Some(literals), case_operand_segments: Attribute::dense_i32(&vec![0; cases.len()]) };
    let parts = spirv::SwitchOpParts { selector, default_operands: Vec::new(), target_operands: Vec::new(), default_target, targets, selector_ty, default_operands_ty: Vec::new(), target_operands_ty: Vec::new() };
    rw.create(props, spirv::SwitchOp::state(parts, Vec::new(), None));
    output_values(rw, op, new, &tys);
    true
}

fn while_op<'a, O: ScfSpirvRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, tc: &SpirvTypes, op: OpId) -> bool {
    let operands: Vec<ValueId> = rw.ssa().operands(op).to_vec();
    rw.set_before(op);
    let Some(inits) = converted(rw, tc, &operands) else { return false };
    let [before_r, after_r] = [0, 1].map(|i| rw.ssa().regions(op)[i]);
    let (Some(&before), Some(&after)) = (rw.ssa().blocks(before_r).first(), rw.ssa().blocks(after_r).first()) else { return false };
    if rw.convert_block_args_by(before, |t| tc.convert(t)).is_none() || rw.convert_block_args_by(after, |t| tc.convert(t)).is_none() {
        return false;
    }
    let (Some(cond), Some(yield_)) = (rw.ssa().last_op(before), rw.ssa().last_op(after)) else { return false };
    let cond_operands: Vec<ValueId> = rw.ssa().operands(cond).to_vec();
    let yield_operands: Vec<ValueId> = rw.ssa().operands(yield_).to_vec();
    rw.set_before(cond);
    let Some(cond_ops) = converted(rw, tc, &cond_operands) else { return false };
    rw.set_before(yield_);
    let Some(yield_ops) = converted(rw, tc, &yield_operands) else { return false };
    let (new, region) = construct(rw, op, true);
    let entry = block_at(rw, op, region, 0, &[]);
    let merge = merge_block(rw, op, region);
    rw.inline_region(before_r, region, 1);
    rw.inline_region(after_r, region, 2);
    rw.set_end(entry);
    br(rw, before, inits);
    let (condition, cond_args) = (cond_ops[0], cond_ops[1..].to_vec());
    let mut results = Vec::new();
    for a in &cond_args {
        let t = rw.ssa().value_type(*a).clone();
        let pointer = function_ptr(t.clone());
        rw.set_before(new);
        let var = rw.put(spirv::VariableOp { storage_class: Attribute::dialect("spirv.storage_class", "<Function>") }, spirv::VariableOp::state(spirv::VariableOpParts { initializer: Vec::new(), initializer_ty: Vec::new(), pointer: pointer.clone() }, Vec::new(), None));
        rw.set_after(new);
        results.push(rw.put(spirv::LoadOp::default(), spirv::LoadOp::state(spirv::LoadOpParts { ptr: var, ptr_ty: pointer.clone(), value: t.clone() }, Vec::new(), None)));
        rw.set_before(cond);
        rw.create(spirv::StoreOp::default(), spirv::StoreOp::state(spirv::StoreOpParts { ptr: var, value: *a, ptr_ty: pointer, value_ty: t }, Vec::new(), None));
    }
    rw.set_before(cond);
    cond_br(rw, condition, after, cond_args, merge);
    rw.erase_op(cond);
    rw.set_before(yield_);
    br(rw, before, yield_ops);
    rw.erase_op(yield_);
    rw.replace_converted(op, &results);
    true
}

/// `scf.yield` in a converted construct: its values stored to the construct's variables (in a
/// loop also carried by the branch back to the header)
fn yield_op<'a, O: ScfSpirvRegistry<'a>>(rw: &mut Rewriter<'_, 'a, O>, tc: &SpirvTypes, op: OpId) -> bool {
    let Some(parent) = rw.ssa().parent_op(op) else { return false };
    let looped = rw.ssa().is::<spirv::LoopOp<'a>>(parent);
    if !looped && !rw.ssa().is::<spirv::SelectionOp<'a>>(parent) {
        return false;
    }
    let operands: Vec<ValueId> = rw.ssa().operands(op).to_vec();
    rw.set_before(op);
    let Some(ops) = converted(rw, tc, &operands) else { return false };
    if !ops.is_empty() {
        let Some(vars) = output_vars(rw.ssa(), parent, ops.len()) else { return false };
        for (var, v) in vars.iter().zip(&ops) {
            let (ptr_ty, value_ty) = (rw.ssa().value_type(*var).clone(), rw.ssa().value_type(*v).clone());
            rw.create(spirv::StoreOp::default(), spirv::StoreOp::state(spirv::StoreOpParts { ptr: *var, value: *v, ptr_ty, value_ty }, Vec::new(), None));
        }
        if looped {
            let Some(block) = rw.ssa().parent_block(op) else { return false };
            let Some(term) = rw.ssa().last_op(block).filter(|t| rw.ssa().is::<spirv::BranchOp<'a>>(*t)) else { return false };
            let mut args: Vec<ValueId> = rw.ssa().operands(term).to_vec();
            args.extend(ops.iter().copied());
            let target = rw.ssa().successors(term)[0];
            rw.set_before(term);
            br(rw, target, args);
            rw.erase_op(term);
        }
    }
    rw.erase_op(op);
    true
}

/// The lowering of scf's control flow, on options `C`
pub struct ScfToSpirv<C>(core::marker::PhantomData<C>);

impl<'a, O: ScfSpirvRegistry<'a>, C: SpirvConfig> Pattern<'a, O> for ScfToSpirv<C> {
    const NAME: &'static str = "ScfToSpirv";

    fn matches(op: &O) -> bool {
        Contains::<scf::For<'a>>::as_op(op).is_some() || Contains::<scf::If<'a>>::as_op(op).is_some() || Contains::<scf::While<'a>>::as_op(op).is_some() || Contains::<scf::IndexSwitch<'a>>::as_op(op).is_some() || Contains::<scf::YieldOp<'a>>::as_op(op).is_some()
    }

    fn apply(rw: &mut Rewriter<'_, 'a, O>, op: OpId) -> bool {
        let tc = SpirvTypes::at::<O, C>(rw.ssa(), op);
        let ssa = rw.ssa();
        if ssa.is::<scf::For<'a>>(op) {
            for_op(rw, &tc, op)
        } else if ssa.is::<scf::If<'a>>(op) {
            if_op(rw, &tc, op)
        } else if ssa.is::<scf::While<'a>>(op) {
            while_op(rw, &tc, op)
        } else if ssa.is::<scf::IndexSwitch<'a>>(op) {
            index_switch(rw, &tc, op)
        } else {
            yield_op(rw, &tc, op)
        }
    }
}

/// The patterns, on options `C`
pub(crate) type PatternsOf<C> = (ScfToSpirv<C>, ());

/// The patterns upstream's pass runs
type PassPatterns<C> = BothPatterns<PatternsOf<C>, BothPatterns<super::arith_to_spirv::PatternsOf<C>, BothPatterns<super::index_to_spirv::PatternsOf<C>, BothPatterns<super::func_to_spirv::PatternsOf<C>, super::memref_to_spirv::PatternsOf<C>>>>>;

/// `convert-scf-to-spirv`, on any op (upstream marks no op illegal)
pub struct ConvertScfToSpirv;

impl<'a, O: ScfSpirvRegistry<'a> + ArithSpirvRegistry<'a> + IndexSpirvRegistry<'a> + FuncSpirvRegistry<'a> + MemrefSpirvRegistry<'a>, X: Executor + Sync> Pass<'a, O, X> for ConvertScfToSpirv {
    const NAME: &'static str = "convert-scf-to-spirv";

    fn run(ssa: &mut SSA<'a, O>, op: OpId, _: &Options<'_>, _: &X) -> Result<(), Error> {
        let patterns: Selection<'a, O, PassPatterns<SpirvDefaults<false>>> = Selection::all();
        apply_type_conversion::<O, _, (), ()>(ssa, op, &patterns)
    }
}
