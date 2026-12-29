//! scf 方言自己的结构约束（`SCF.cpp` 的手写校验、`LoopLikeOpInterface` 与 `RegionBranchOpInterface` 的校验），
//! 写在各 op 的 `traits(..)` 里，如 `ForLoop(lower_bound, init_args, region, results)`（SPEC 6.4）。报错同上游。

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use mlircontext::{Attr, AttrData, Context, Interners, OpId, RegionId, StaticSingleAssignment, Ty, TypeData, ValueId};

use super::{ConditionOp, ForallOp, InParallelOp, ParallelOp, ReduceOp, ReduceReturnOp, YieldOp};
use crate::dialects::{arith, tensor};
use crate::{Body, Const, ContextConstraint, Printer};

/// region 的入口块里的 op 全体的最后一个（终结符）；没有块或块为空时为 `None`
fn terminator(ssa: &StaticSingleAssignment<'_>, r: RegionId) -> Option<OpId> {
    ssa.block(*ssa.region(r).blocks().first()?).last_op()
}

/// region 入口块的参数（没有块时为空）
fn args<'s>(ssa: &'s StaticSingleAssignment<'_>, r: RegionId) -> &'s [ValueId] {
    ssa.region(r).blocks().first().map_or(&[], |b| ssa.block(*b).args())
}

fn types(ssa: &StaticSingleAssignment<'_>, vals: &[ValueId]) -> Vec<Ty> {
    vals.iter().map(|v| ssa.value(*v).ty()).collect()
}

/// 上游 `verifyAndGetTerminator`：region 以 `want` 名字的 op 结尾，否则报 `message`
fn ends_with(ssa: &StaticSingleAssignment<'_>, r: RegionId, want: &str, message: &str) -> Result<OpId, String> {
    terminator(ssa, r).filter(|t| ssa.op(*t).name() == want).ok_or_else(|| String::from(message))
}

/// 上游 `verifyRegionBranchOpInterface` 的一条边：`from` 处传出的值的类型 `operands` 与 `to` 处接收的 `inputs`
fn edge(itn: &Interners, from: &str, to: &str, operands: &[Ty], inputs: &[Ty]) -> Result<(), String> {
    let head = || format!("along control flow edge from {from} to {to}");
    if operands.len() != inputs.len() {
        return Err(format!("{}: region branch point has {} operands, but region successor needs {} inputs", head(), operands.len(), inputs.len()));
    }
    for (i, (a, b)) in operands.iter().zip(inputs).enumerate() {
        if a != b {
            return Err(format!("{}: successor operand type #{i} '{a}' should match successor input type #{i} '{b}'", head(), a = Printer::type_text(itn, *a), b = Printer::type_text(itn, *b)));
        }
    }
    Ok(())
}

/// 值由整数 `arith.constant` 定义时的值
fn constant(ssa: &StaticSingleAssignment<'_>, v: ValueId) -> Option<i64> {
    ssa.value(v).defining::<arith::Constant>()?.as_i64(ssa.cfg().interners())
}

fn terminator_operands<'s>(ssa: &'s StaticSingleAssignment<'_>, t: OpId) -> &'s [ValueId] {
    ssa.op(t).operands()
}

/// `scf.for`：`ForOp::verify`、`LoopLikeOpInterface`、`RegionBranchOpInterface`、`ForOp::verifyRegions`，依次
pub struct ForLoop;

impl ContextConstraint<(&ValueId, &Vec<ValueId>, &RegionId, &Vec<Ty>)> for ForLoop {
    fn check(_: &Context, ssa: &StaticSingleAssignment<'_>, _: OpId, (lb, inits, region, results): (&ValueId, &Vec<ValueId>, &RegionId, &Vec<Ty>)) -> Result<(), String> {
        let itn = ssa.cfg().interners();
        let body = args(ssa, *region);
        if body.is_empty() {
            return Err(String::from("expected body to have at least 1 argument(s) for the induction variable, but got 0"));
        }
        if inits.len() != results.len() {
            return Err(String::from("mismatch in number of loop-carried values and defined values"));
        }
        let iters = &body[1..];
        if inits.len() != iters.len() {
            return Err(format!("different number of inits and region iter_args: {} != {}", inits.len(), iters.len()));
        }
        let yielded = terminator(ssa, *region).filter(|t| ssa.op(*t).is::<YieldOp>()).map_or(&[][..], |t| terminator_operands(ssa, t));
        if !yielded.is_empty() && yielded.len() != iters.len() {
            return Err(format!("different number of region iter_args and yielded values: {} != {}", iters.len(), yielded.len()));
        }
        let iv = ssa.value(body[0]).ty();
        if !matches!(itn.ty_data(iv), TypeData::Index | TypeData::Integer { signedness: mlircontext::Signedness::Signless, .. }) {
            return Err(format!("0-th induction variable has invalid type: '{iv}'", iv = Printer::type_text(itn, iv)));
        }
        let (init_tys, iter_tys, res_tys) = (types(ssa, inits), types(ssa, iters), results);
        edge(ssa.cfg().interners(), "parent", "Region #0", &init_tys, &iter_tys)?;
        edge(ssa.cfg().interners(), "parent", "Operation scf.for", &init_tys, res_tys)?;
        if let Some(t) = terminator(ssa, *region).filter(|t| ssa.op(*t).is::<YieldOp>()) {
            let ys = types(ssa, terminator_operands(ssa, t));
            edge(ssa.cfg().interners(), "Operation scf.yield", "Region #0", &ys, &iter_tys)?;
            edge(ssa.cfg().interners(), "Operation scf.yield", "Operation scf.for", &ys, res_tys)?;
        }
        if iv != ssa.value(*lb).ty() {
            return Err(String::from("expected induction variable to be same type as bounds and step"));
        }
        Ok(())
    }
}

/// `scf.if`：有结果时要有 else；各分支 `scf.yield` 的值与结果相符
pub struct IfBranches;

impl ContextConstraint<(&RegionId, &RegionId, &Vec<Ty>)> for IfBranches {
    fn check(_: &Context, ssa: &StaticSingleAssignment<'_>, _: OpId, (then, els, results): (&RegionId, &RegionId, &Vec<Ty>)) -> Result<(), String> {
        if !results.is_empty() && ssa.region(*els).blocks().is_empty() {
            return Err(String::from("must have an else block if defining values"));
        }
        for r in [*then, *els] {
            if let Some(t) = terminator(ssa, r).filter(|t| ssa.op(*t).is::<YieldOp>()) {
                edge(ssa.cfg().interners(), "Operation scf.yield", "Operation scf.if", &types(ssa, terminator_operands(ssa, t)), results)?;
            }
        }
        Ok(())
    }
}

/// `scf.while` 的两个 region 各一个块（ODS `SizedRegion<1>`），写在 `SingleBlock` 之前
pub struct WhileRegions;

impl ContextConstraint<(&RegionId, &RegionId)> for WhileRegions {
    fn check(_: &Context, ssa: &StaticSingleAssignment<'_>, _: OpId, (before, after): (&RegionId, &RegionId)) -> Result<(), String> {
        for (k, name, r) in [(0, "before", before), (1, "after", after)] {
            if ssa.region(*r).blocks().len() != 1 {
                return Err(format!("region #{k} ('{name}') failed to verify constraint: region with 1 blocks"));
            }
        }
        Ok(())
    }
}

/// `scf.while`：`WhileOp::verify` 的终结符，再是控制流各边
pub struct WhileLoop;

impl ContextConstraint<(&Vec<ValueId>, &RegionId, &RegionId, &Vec<Ty>)> for WhileLoop {
    fn check(_: &Context, ssa: &StaticSingleAssignment<'_>, _: OpId, (inits, before, after, results): (&Vec<ValueId>, &RegionId, &RegionId, &Vec<Ty>)) -> Result<(), String> {
        let cond = ends_with(ssa, *before, "scf.condition", "expects the 'before' region to terminate with 'scf.condition'")?;
        let yield_ = ends_with(ssa, *after, "scf.yield", "expects the 'after' region to terminate with 'scf.yield'")?;
        let before_args = types(ssa, args(ssa, *before));
        let after_args = types(ssa, args(ssa, *after));
        edge(ssa.cfg().interners(), "parent", "Region #0", &types(ssa, inits), &before_args)?;
        let passed = ssa.op(cond).get::<ConditionOp>().map(|c| types(ssa, &c.args)).unwrap_or_default();
        edge(ssa.cfg().interners(), "Operation scf.condition", "Region #1", &passed, &after_args)?;
        edge(ssa.cfg().interners(), "Operation scf.condition", "Operation scf.while", &passed, results)?;
        edge(ssa.cfg().interners(), "Operation scf.yield", "Region #0", &types(ssa, terminator_operands(ssa, yield_)), &before_args)?;
        Ok(())
    }
}

/// `scf.execute_region`：`ExecuteRegionOp::verify`
pub struct ExecuteRegionBody;

impl ContextConstraint<(&RegionId,)> for ExecuteRegionBody {
    fn check(_: &Context, ssa: &StaticSingleAssignment<'_>, _: OpId, (region,): (&RegionId,)) -> Result<(), String> {
        let Some(b) = ssa.region(*region).blocks().first() else {
            return Err(String::from("region needs to have at least one block"));
        };
        if !ssa.block(*b).args().is_empty() {
            return Err(String::from("region cannot have any arguments"));
        }
        Ok(())
    }
}

/// `scf.parallel`：`ParallelOp::verify`（归约值与结果类型的比较由 `scf.reduce` 自己报，位置同上游）
pub struct ParallelLoop;

impl ContextConstraint<(&Vec<ValueId>, &Vec<ValueId>, &RegionId, &Vec<Ty>)> for ParallelLoop {
    fn check(_: &Context, ssa: &StaticSingleAssignment<'_>, _: OpId, (step, inits, region, results): (&Vec<ValueId>, &Vec<ValueId>, &RegionId, &Vec<Ty>)) -> Result<(), String> {
        if step.is_empty() {
            return Err(String::from("needs at least one tuple element for lowerBound, upperBound and step"));
        }
        if step.iter().any(|s| constant(ssa, *s).is_some_and(|c| c <= 0)) {
            return Err(String::from("constant step operand must be positive"));
        }
        let ivs = args(ssa, *region);
        if ivs.len() != step.len() {
            return Err(format!("expects the same number of induction variables: {} as bound and step values: {}", ivs.len(), step.len()));
        }
        if ivs.iter().any(|v| ssa.value(*v).ty() != mlircontext::Ty::INDEX) {
            return Err(String::from("expects arguments for the induction variable to be of index type"));
        }
        let reduce = ends_with(ssa, *region, "scf.reduce", "expects body to terminate with 'scf.reduce'")?;
        let reductions = ssa.op(reduce).get::<ReduceOp>().map_or(0, |r| r.reductions.len());
        if results.len() != reductions {
            return Err(format!("expects number of results: {} to be the same as number of reductions: {reductions}", results.len()));
        }
        if results.len() != inits.len() {
            return Err(format!("expects number of results: {} to be the same as number of initial values: {}", results.len(), inits.len()));
        }
        Ok(())
    }
}

/// `scf.reduce`：`ReduceOp::verifyRegions`，以及上游在 `ParallelOp::verify` 里对着 `scf.reduce` 报的类型比较
pub struct Reductions;

impl ContextConstraint<(&Vec<ValueId>, &Vec<RegionId>)> for Reductions {
    fn check(_: &Context, ssa: &StaticSingleAssignment<'_>, op: OpId, (operands, reductions): (&Vec<ValueId>, &Vec<RegionId>)) -> Result<(), String> {
        let itn = ssa.cfg().interners();
        if reductions.len() != operands.len() {
            return Err(format!("expects number of reduction regions: {} to be the same as number of reduction operands: {}", reductions.len(), operands.len()));
        }
        for (i, (v, r)) in operands.iter().zip(reductions).enumerate() {
            let ty = ssa.value(*v).ty();
            let Some(b) = ssa.region(*r).blocks().first() else { continue };
            if ssa.block(*b).last_op().is_none() {
                return Err(String::from("empty block: expect at least a terminator"));
            }
            let a = ssa.block(*b).args();
            if a.len() != 2 || a.iter().any(|x| ssa.value(*x).ty() != ty) {
                return Err(format!("expected two block arguments with type '{ty}' in the {i}-th reduction region", ty = Printer::type_text(itn, ty)));
            }
            if !terminator(ssa, *r).is_some_and(|t| ssa.op(t).is::<ReduceReturnOp>()) {
                return Err(String::from("reduction bodies must be terminated with an 'scf.reduce.return' op"));
            }
        }
        let Some(parallel) = ssa.op(op).parent_op().and_then(|p| ssa.op(p).get::<ParallelOp>()) else { return Ok(()) };
        if parallel.results.len() != reductions.len() || parallel.init_vals.len() != operands.len() {
            return Ok(());
        }
        for (i, (v, &res)) in operands.iter().zip(&parallel.results).enumerate() {
            let ty = ssa.value(*v).ty();
            if ty != res {
                return Err(format!("expects type of {i}-th reduction operand: '{ty}' to be the same as the {i}-th result type: '{res}'", ty = Printer::type_text(itn, ty), res = Printer::type_text(itn, res)));
            }
        }
        Ok(())
    }
}

/// `scf.reduce.return`：值的类型同所在归约块的参数
pub struct ReduceReturnType;

impl ContextConstraint<(&ValueId,)> for ReduceReturnType {
    fn check(_: &Context, ssa: &StaticSingleAssignment<'_>, op: OpId, (result,): (&ValueId,)) -> Result<(), String> {
        let itn = ssa.cfg().interners();
        let Some(b) = ssa.op(op).parent_block() else { return Ok(()) };
        let Some(first) = ssa.block(b).args().first() else { return Ok(()) };
        let want = ssa.value(*first).ty();
        if ssa.value(*result).ty() != want {
            return Err(format!("must have type '{want}' (the type of the reduction inputs)", want = Printer::type_text(itn, want)));
        }
        Ok(())
    }
}

/// `scf.index_switch`：`IndexSwitchOp::verify`
pub struct SwitchCases;

impl ContextConstraint<(&Attr, &RegionId, &Vec<RegionId>, &Vec<Ty>)> for SwitchCases {
    fn check(_: &Context, ssa: &StaticSingleAssignment<'_>, _: OpId, (cases, default, regions, results): (&Attr, &RegionId, &Vec<RegionId>, &Vec<Ty>)) -> Result<(), String> {
        let values = Const::ints_of(ssa.cfg().interners(), *cases).unwrap_or_default();
        if values.len() != regions.len() {
            return Err(format!("has {} case regions but {} case values", regions.len(), values.len()));
        }
        for (i, v) in values.iter().enumerate() {
            if values[..i].contains(v) {
                return Err(format!("has duplicate case value: {v}"));
            }
        }
        let named = core::iter::once((String::from("default region"), *default)).chain(regions.iter().enumerate().map(|(i, r)| (format!("case region #{i}"), *r)));
        for (name, r) in named {
            let Some(t) = terminator(ssa, r) else { continue };
            if !ssa.op(t).is::<YieldOp>() {
                return Err(format!("expected region to end with scf.yield, but got {}", ssa.op(t).name()));
            }
            let ys = terminator_operands(ssa, t);
            if ys.len() != results.len() {
                return Err(format!("expected each region to return {} values, but {name} returns {}", results.len(), ys.len()));
            }
            for (i, (y, &res)) in ys.iter().zip(results).enumerate() {
                if ssa.value(*y).ty() != res {
                    return Err(format!("expected result #{i} of each region to be '{res}'", res = Printer::type_text(ssa.cfg().interners(), res)));
                }
            }
        }
        Ok(())
    }
}

/// `scf.forall`：结束于 `scf.forall.in_parallel`（`SingleBlockImplicitTerminator`），再是 `ForallOp::verify`
pub struct ForallLoop;

impl ContextConstraint<(&Vec<ValueId>, &Attr, &Option<Attr>, &RegionId, &Vec<Ty>)> for ForallLoop {
    fn check(_: &Context, ssa: &StaticSingleAssignment<'_>, _: OpId, (outputs, static_step, mapping, region, results): (&Vec<ValueId>, &Attr, &Option<Attr>, &RegionId, &Vec<Ty>)) -> Result<(), String> {
        let itn = ssa.cfg().interners();
        if let Some(t) = terminator(ssa, *region).filter(|t| !ssa.op(*t).is::<InParallelOp>()) {
            return Err(format!("expects regions to end with 'scf.forall.in_parallel', found '{}'", ssa.op(t).name()));
        }
        let rank = Const::ints_of(itn, *static_step).map_or(0, |v| v.len());
        if results.len() != outputs.len() {
            return Err(format!("produces {} results, but has only {} outputs", results.len(), outputs.len()));
        }
        let body = args(ssa, *region);
        if body.len() != rank + outputs.len() {
            return Err(format!("region expects {rank} arguments"));
        }
        if let Some(i) = body[..rank].iter().position(|v| ssa.value(*v).ty() != mlircontext::Ty::INDEX) {
            return Err(format!("expects {i}-th block argument to be an index"));
        }
        if let Some(i) = outputs.iter().zip(&body[rank..]).position(|(o, a)| ssa.value(*o).ty() != ssa.value(*a).ty()) {
            return Err(format!("type mismatch between {i}-th output and corresponding block argument"));
        }
        if let Some(AttrData::Array(m)) = mapping.map(|m| itn.attr_data(m))
            && !m.is_empty()
        {
            let masks = m.iter().filter(|&&a| Body::name(itn, a).is_some_and(|n| n.starts_with("gpu.mask"))).count();
            if m.len() - masks != rank {
                return Err(String::from("mapping attribute size must match op rank"));
            }
            if masks > 1 {
                return Err(String::from("\"mapping\" supports at most one device masking attribute"));
            }
        }
        Ok(())
    }
}

/// `scf.forall.in_parallel`：`InParallelOp::verify`；区域里只能是 `ParallelCombiningOpInterface` 的 op
/// （mlirformat 里只有 `tensor.parallel_insert_slice`）
pub struct InParallelBody;

impl ContextConstraint<(&RegionId,)> for InParallelBody {
    fn check(_: &Context, ssa: &StaticSingleAssignment<'_>, op: OpId, (region,): (&RegionId,)) -> Result<(), String> {
        if !ssa.op(op).parent_op().is_some_and(|p| ssa.op(p).is::<ForallOp>()) {
            return Err(String::from("expected forall op parent"));
        }
        let Some(b) = ssa.region(*region).blocks().first() else { return Ok(()) };
        if ssa.block(*b).ops().any(|o| !ssa.op(o).is::<tensor::ParallelInsertSliceOp>()) {
            return Err(String::from("expected only ParallelCombiningOpInterface ops"));
        }
        Ok(())
    }
}
