//! scf 方言的规范化规则（MLIR `SCF.cpp`），各 op 的规则按 MLIR 中的先后登记：先是 op 自己的规则，再是
//! region 分支的三条通用规则（MakeDead、RemoveDuplicate、RemoveDead），最后是内联。
//!
//! `IfOp::fold`（条件是 `xori %c, true` 时换成 `%c` 并交换两个分支）是原地折叠，要搬动块，折叠表的形状装不下，
//! 这里做成最高优先级的规则：MLIR 先折叠再套规则，效果相同。

use alloc::vec::Vec;

use mlircontext::{ApInt, BlockId, Const, IntoStatic, OpId, RegionId, Traits, Ty, Type, ValueId};
use mlirformat::dialects::{arith, cf, scf, tensor};
use mlirformat::{At, SsaCfg};

use super::region_branch::{InlineRegionBranch, MakeSuccessorInputsDead, RemoveDeadSuccessorInputs, RemoveDuplicateSuccessorInputUses};
use super::{Rewriter, Rule, RuleTable};

pub(super) fn register(t: &mut RuleTable) {
    t.add(MultiBlockExecuteInliner);
    t.add(MakeSuccessorInputsDead::<scf::ExecuteRegion>::new());
    t.add(RemoveDuplicateSuccessorInputUses::<scf::ExecuteRegion>::new());
    t.add(RemoveDeadSuccessorInputs::<scf::ExecuteRegion>::new());
    t.add(InlineRegionBranch::<scf::ExecuteRegion>::new());

    t.add(ForOpTensorCastFolder);
    t.add(MakeSuccessorInputsDead::<scf::For>::new());
    t.add(RemoveDuplicateSuccessorInputUses::<scf::For>::new());
    t.add(RemoveDeadSuccessorInputs::<scf::For>::new());
    t.add(InlineRegionBranch::<scf::For>::new());

    t.add(IfNotCondition);
    t.add(CombineIfs);
    t.add(CombineNestedIfs);
    t.add(ConditionPropagation);
    t.add(ConvertTrivialIfToSelect);
    t.add(RemoveEmptyElseBranch);
    t.add(ReplaceIfYieldWithConditionOrValue);
    t.add(MakeSuccessorInputsDead::<scf::If>::new());
    t.add(RemoveDuplicateSuccessorInputUses::<scf::If>::new());
    t.add(RemoveDeadSuccessorInputs::<scf::If>::new());
    t.add(InlineRegionBranch::<scf::If>::new());

    t.add(WhileConditionTruth);
    t.add(WhileCmpCond);
    t.add(WhileOpAlignBeforeArgs);
    t.add(WhileMoveIfDown);
    t.add(MakeSuccessorInputsDead::<scf::While>::new());
    t.add(RemoveDuplicateSuccessorInputUses::<scf::While>::new());
    t.add(RemoveDeadSuccessorInputs::<scf::While>::new());
    t.add(InlineRegionBranch::<scf::While>::new());

    t.add(MakeSuccessorInputsDead::<scf::IndexSwitch>::new());
    t.add(RemoveDuplicateSuccessorInputUses::<scf::IndexSwitch>::new());
    t.add(RemoveDeadSuccessorInputs::<scf::IndexSwitch>::new());
    t.add(InlineRegionBranch::<scf::IndexSwitch>::new());
}

/// `scf.if (xori %c, 1)` → `scf.if %c`，两个分支对调（MLIR 的 `IfOp::fold`）
struct IfNotCondition;

impl<'a> Rule<'a> for IfNotCondition {
    type Root = scf::If;
    const BENEFIT: u16 = u16::MAX;

    fn rewrite(&self, r: &scf::If, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if rw.ssa().region(r.else_region).blocks().is_empty() {
            return false;
        }
        let Some(x) = rw.ssa().value(r.condition).defining::<arith::XOrI>() else { return false };
        if !rw.behaviors().fold().constant_of(rw.ctx(), rw.ssa(), x.rhs).is_some_and(|k| k.is_one()) {
            return false;
        }
        rw.set_operand(op, 0, x.lhs);
        rw.swap_regions(r.then_region, r.else_region);
        true
    }
}



/// region `r` 的唯一块（没有块时为 `None`）
fn block(ssa: &SsaCfg<'_>, r: RegionId) -> Option<BlockId> {
    ssa.region(r).blocks().last().copied()
}

/// region `r` 的块末尾的 `scf.yield`
fn yield_of(ssa: &SsaCfg<'_>, r: RegionId) -> Option<OpId> {
    let y = ssa.block(block(ssa, r)?).last_op()?;
    ssa.op(y).is::<scf::YieldOp>().then_some(y)
}

/// 值所在的 region（块参数所在块的、结果所在 op 的）
fn value_region(ssa: &SsaCfg<'_>, v: ValueId) -> Option<RegionId> {
    let b = match ssa.value(v).def() {
        mlirformat::Def::Arg(b, _) => b,
        mlirformat::Def::Result(o, _) => ssa.op(o).parent_block()?,
        _ => return None,
    };
    ssa.block(b).parent()
}

/// op 所在的 region
fn op_region(ssa: &SsaCfg<'_>, op: OpId) -> Option<RegionId> {
    ssa.block(ssa.op(op).parent_block()?).parent()
}

/// region `outer` 是 `r` 自己或它的祖先
fn region_contains(ssa: &SsaCfg<'_>, outer: RegionId, mut r: RegionId) -> bool {
    loop {
        if r == outer {
            return true;
        }
        let Some(p) = ssa.region(r).parent().and_then(|o| op_region(ssa, o)) else { return false };
        r = p;
    }
}

/// 新建 `scf.yield values`
fn create_yield(rw: &mut Rewriter<'_, '_>, values: Vec<ValueId>, at: At) -> OpId {
    rw.create_at(
        &scf::YieldOp {
            results: values,
            ..Default::default()
        },
        at,
    )
}

/// 新建没有 region 内容的 `scf.if %cond -> results`
fn create_if(rw: &mut Rewriter<'_, '_>, condition: ValueId, results: Vec<Type<'static>>, before: OpId) -> OpId {
    rw.create(
        &scf::If {
            condition,
            results: results.iter().map(|t| rw.ssa().interners().legacy_ty(t)).collect(),
            ..Default::default()
        },
        before,
    )
}

/// 新建 `arith.select`
fn create_select(rw: &mut Rewriter<'_, '_>, condition: ValueId, true_value: ValueId, false_value: ValueId, before: OpId) -> ValueId {
    let result = rw.ssa().value(true_value).ty().clone().into_static();
    let s = rw.create(
        &arith::Select {
            condition,
            true_value,
            false_value,
            result: rw.ssa().interners().legacy_ty(&result),
            ..Default::default()
        },
        before,
    );
    rw.ssa().op(s).result(0)
}

/// 新建 `i1` 常量
fn create_bool(rw: &mut Rewriter<'_, '_>, b: bool, before: OpId) -> ValueId {
    let c = rw.create(
        &arith::Constant {
            value: Const::int(ApInt::new(1, i128::from(b)), Type::I1).into(),
            result: Ty::I1,
            ..Default::default()
        },
        before,
    );
    rw.ssa().op(c).result(0)
}

/// 结果类型
fn result_types(ssa: &SsaCfg<'_>, op: OpId) -> Vec<Type<'static>> {
    ssa.op(op).results().iter().map(|&v| ssa.value(v).ty().clone().into_static()).collect()
}

/// 相邻两个条件相同（或相反）的 `scf.if` 合成一个（MLIR 的 `CombineIfs`）
struct CombineIfs;

impl<'a> Rule<'a> for CombineIfs {
    type Root = scf::If;

    fn rewrite(&self, next: &scf::If, next_op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(prev_op) = rw.ssa().op(next_op).prev() else { return false };
        let Some(prev) = rw.ssa().op(prev_op).get::<scf::If>() else { return false };
        let ssa = rw.ssa();
        let next_else_block = block(ssa, next.else_region);
        let (mut next_then, mut next_else) = (None, None);
        if next.condition == prev.condition {
            next_then = block(ssa, next.then_region);
            next_else = next_else_block;
        }
        if let Some(x) = rw.ssa().value(next.condition).defining::<arith::XOrI>()
            && x.lhs == prev.condition
            && rw.behaviors().fold().constant_of(rw.ctx(), rw.ssa(), x.rhs).is_some_and(|k| k.is_one())
        {
            next_else = block(ssa, next.then_region);
            next_then = next_else_block;
        }
        if let Some(x) = rw.ssa().value(prev.condition).defining::<arith::XOrI>()
            && x.lhs == next.condition
            && rw.behaviors().fold().constant_of(rw.ctx(), rw.ssa(), x.rhs).is_some_and(|k| k.is_one())
        {
            next_else = block(ssa, next.then_region);
            next_then = next_else_block;
        }
        if next_then.is_none() && next_else.is_none() {
            return false;
        }

        // prev 的结果在 next 的分支里改用 prev 对应分支 yield 的值
        let prev_then_yielded = yield_of(ssa, prev.then_region).map(|y| ssa.op(y).operands().to_vec()).unwrap_or_default();
        let prev_else_yielded = yield_of(ssa, prev.else_region).map(|y| ssa.op(y).operands().to_vec()).unwrap_or_default();
        let then_region = next_then.and_then(|b| ssa.block(b).parent());
        let else_region = next_else.and_then(|b| ssa.block(b).parent());
        let results = ssa.op(prev_op).results().to_vec();
        for ((r, t), e) in results.into_iter().zip(prev_then_yielded).zip(prev_else_yielded) {
            for u in rw.ssa().value(r).uses().to_vec() {
                let Some(ur) = op_region(rw.ssa(), u.op) else { continue };
                if then_region.is_some_and(|tr| region_contains(rw.ssa(), tr, ur)) {
                    rw.set_operand(u.op, u.index as usize, t);
                } else if else_region.is_some_and(|er| region_contains(rw.ssa(), er, ur)) {
                    rw.set_operand(u.op, u.index as usize, e);
                }
            }
        }

        let n_prev = rw.ssa().op(prev_op).results().len();
        let mut types = result_types(rw.ssa(), prev_op);
        types.extend(result_types(rw.ssa(), next_op));
        let combined = create_if(rw, prev.condition, types, next_op);
        let (c_then, c_else) = (rw.ssa().op(combined).region(0), rw.ssa().op(combined).region(1));

        rw.inline_region(prev.then_region, c_then);
        if let Some(nt) = next_then {
            merge_yielding(rw, nt, c_then);
        }
        rw.inline_region(prev.else_region, c_else);
        if let Some(ne) = next_else {
            if rw.ssa().region(c_else).blocks().is_empty() {
                let r = rw.ssa().block(ne).parent().expect("块在 region 里");
                rw.inline_region(r, c_else);
            } else {
                merge_yielding(rw, ne, c_else);
            }
        }

        let all = rw.ssa().op(combined).results().to_vec();
        rw.replace(prev_op, &all[..n_prev]);
        rw.replace(next_op, &all[n_prev..]);
        true
    }
}

/// 把块 `src` 并到 region `dst` 的块末尾，两个 `scf.yield` 合成一个（先 `dst` 的值，后 `src` 的）
fn merge_yielding(rw: &mut Rewriter<'_, '_>, src: BlockId, dst: RegionId) {
    let first = yield_of(rw.ssa(), dst).expect("scf.if 分支以 scf.yield 结尾");
    let second = rw.ssa().block(src).last_op().expect("scf.if 分支以 scf.yield 结尾");
    let dst_block = block(rw.ssa(), dst).expect("region 有块");
    rw.merge_blocks(src, dst_block, &[]);
    let mut values = rw.ssa().op(first).operands().to_vec();
    values.extend_from_slice(rw.ssa().op(second).operands());
    create_yield(rw, values, At::End(dst_block));
    rw.erase(first);
    rw.erase(second);
}

/// 嵌套的 `scf.if`（外层 then 里只有内层 if）合成 `arith.andi` + 一个 if（MLIR 的 `CombineNestedIfs`）
struct CombineNestedIfs;

impl<'a> Rule<'a> for CombineNestedIfs {
    type Root = scf::If;

    fn rewrite(&self, r: &scf::If, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ssa = rw.ssa();
        let Some(then_block) = block(ssa, r.then_region) else { return false };
        if ssa.block(then_block).len() != 2 {
            return false;
        }
        let else_block = block(ssa, r.else_region);
        if else_block.is_some_and(|b| ssa.block(b).len() != 1) {
            return false;
        }
        let Some(nested_op) = ssa.block(then_block).first_op() else { return false };
        let Some(nested) = ssa.op(nested_op).get::<scf::If>() else { return false };
        if block(ssa, nested.else_region).is_some_and(|b| ssa.block(b).len() != 1) {
            return false;
        }
        let Some(then_y) = yield_of(ssa, r.then_region) else { return false };
        let mut then_yield = ssa.op(then_y).operands().to_vec();
        let else_yield = yield_of(ssa, r.else_region).map(|y| ssa.op(y).operands().to_vec()).unwrap_or_default();
        let mut to_select = Vec::new();
        for (i, v) in then_yield.clone().into_iter().enumerate() {
            if ssa.value(v).defining_op() == Some(nested_op) {
                let mlirformat::Def::Result(_, idx) = ssa.value(v).def() else { return false };
                let (Some(ny), Some(ey)) = (yield_of(ssa, nested.else_region), yield_of(ssa, nested.then_region)) else {
                    return false;
                };
                if ssa.op(ny).operand(idx as usize) != else_yield[i] {
                    return false;
                }
                then_yield[i] = ssa.op(ey).operand(idx as usize);
                continue;
            }
            if value_region(ssa, v) == Some(r.then_region) {
                return false;
            }
            to_select.push(i);
        }

        let and = rw.create(
            &arith::AndI {
                lhs: r.condition,
                rhs: nested.condition,
                result: mlircontext::Ty::I1,
                ..Default::default()
            },
            op,
        );
        let cond = rw.ssa().op(and).result(0);
        let types = result_types(rw.ssa(), op);
        let new_if = create_if(rw, cond, types, op);
        let new_then = rw.ssa().op(new_if).region(0);
        let new_block = rw.add_block(new_then);
        let mut results = rw.ssa().op(new_if).results().to_vec();
        for i in to_select {
            results[i] = create_select(rw, r.condition, then_yield[i], else_yield[i], new_if);
        }
        let nested_then = block(rw.ssa(), nested.then_region).expect("scf.if 有 then 块");
        rw.merge_blocks(nested_then, new_block, &[]);
        let old_y = rw.ssa().block(new_block).last_op().expect("then 块以 scf.yield 结尾");
        create_yield(rw, then_yield, At::Before(old_y));
        rw.erase(old_y);
        if !else_yield.is_empty() {
            let new_else = rw.ssa().op(new_if).region(1);
            let b = rw.add_block(new_else);
            create_yield(rw, else_yield, At::End(b));
        }
        rw.replace(op, &results);
        true
    }
}

/// then 分支里条件当作真、else 里当作假（MLIR 的 `ConditionPropagation`）
struct ConditionPropagation;

impl<'a> Rule<'a> for ConditionPropagation {
    type Root = scf::If;

    fn rewrite(&self, r: &scf::If, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if rw.behaviors().fold().constant_attr(rw.ctx(), rw.ssa(), r.condition).is_some() {
            return false;
        }
        let end = value_region(rw.ssa(), r.condition);
        let (mut t, mut f) = (None, None);
        let mut changed = false;
        for u in rw.ssa().value(r.condition).uses().to_vec() {
            let mut region = op_region(rw.ssa(), u.op);
            let mut side = None;
            while let Some(reg) = region
                && Some(reg) != end
            {
                if reg == r.then_region {
                    side = Some(true);
                    break;
                }
                if reg == r.else_region {
                    side = Some(false);
                    break;
                }
                region = rw.ssa().region(reg).parent().and_then(|o| op_region(rw.ssa(), o));
            }
            let Some(side) = side else { continue };
            changed = true;
            let slot = if side { &mut t } else { &mut f };
            let c = match *slot {
                Some(c) => c,
                None => {
                    let c = create_bool(rw, side, op);
                    *slot = Some(c);
                    c
                }
            };
            rw.set_operand(u.op, u.index as usize, c);
        }
        changed
    }
}

/// 两边 yield 的值都定义在 if 之外的结果提到 if 外面改用 `arith.select`（MLIR 的 `ConvertTrivialIfToSelect`）
struct ConvertTrivialIfToSelect;

impl<'a> Rule<'a> for ConvertTrivialIfToSelect {
    type Root = scf::If;

    fn rewrite(&self, r: &scf::If, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ssa = rw.ssa();
        let n = ssa.op(op).results().len();
        if n == 0 {
            return false;
        }
        let (Some(ty), Some(ey)) = (yield_of(ssa, r.then_region), yield_of(ssa, r.else_region)) else {
            return false;
        };
        let (tv, fv) = (ssa.op(ty).operands().to_vec(), ssa.op(ey).operands().to_vec());
        let stays = |t: ValueId, f: ValueId| value_region(ssa, t) == Some(r.then_region) || value_region(ssa, f) == Some(r.else_region);
        let kept: Vec<Type<'static>> = tv.iter().zip(&fv).filter(|&(&t, &f)| stays(t, f)).map(|(&t, _)| ssa.value(t).ty().clone().into_static()).collect();
        if kept.len() == n {
            return false;
        }
        let keep: Vec<bool> = tv.iter().zip(&fv).map(|(&t, &f)| stays(t, f)).collect();

        let new_if = create_if(rw, r.condition, kept, op);
        let (nt, ne) = (rw.ssa().op(new_if).region(0), rw.ssa().op(new_if).region(1));
        rw.inline_region(r.then_region, nt);
        rw.inline_region(r.else_region, ne);
        let mut results = Vec::with_capacity(n);
        let (mut true_yields, mut false_yields) = (Vec::new(), Vec::new());
        for (i, (&t, &f)) in tv.iter().zip(&fv).enumerate() {
            if keep[i] {
                results.push(rw.ssa().op(new_if).result(true_yields.len()));
                true_yields.push(t);
                false_yields.push(f);
            } else if t == f {
                results.push(t);
            } else {
                results.push(create_select(rw, r.condition, t, f, new_if));
            }
        }
        let tb = block(rw.ssa(), nt).expect("then 块");
        create_yield(rw, true_yields, At::End(tb));
        rw.replace(ty, &[]);
        let eb = block(rw.ssa(), ne).expect("else 块");
        create_yield(rw, false_yields, At::End(eb));
        rw.replace(ey, &[]);
        rw.replace(op, &results);
        true
    }
}

/// 没有结果的 `scf.if` 删掉只有 yield 的 else（MLIR 的 `RemoveEmptyElseBranch`）
struct RemoveEmptyElseBranch;

impl<'a> Rule<'a> for RemoveEmptyElseBranch {
    type Root = scf::If;

    fn rewrite(&self, r: &scf::If, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ssa = rw.ssa();
        if !ssa.op(op).results().is_empty() {
            return false;
        }
        if !block(ssa, r.else_region).is_some_and(|b| ssa.block(b).len() == 1) {
            return false;
        }
        let new_if = rw.create(r, op);
        let nt = rw.ssa().op(new_if).region(0);
        rw.inline_region(r.then_region, nt);
        rw.erase(op);
        true
    }
}

/// 结果等于条件（或它的反）、或两边 yield 同一个值时，结果改用它（MLIR 的 `ReplaceIfYieldWithConditionOrValue`）
struct ReplaceIfYieldWithConditionOrValue;

impl<'a> Rule<'a> for ReplaceIfYieldWithConditionOrValue {
    type Root = scf::If;

    fn rewrite(&self, r: &scf::If, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ssa = rw.ssa();
        if ssa.op(op).results().is_empty() {
            return false;
        }
        let (Some(ty), Some(ey)) = (yield_of(ssa, r.then_region), yield_of(ssa, r.else_region)) else {
            return false;
        };
        let triples: Vec<(ValueId, ValueId, ValueId)> = ssa.op(ty).operands().iter().zip(ssa.op(ey).operands()).zip(ssa.op(op).results()).map(|((&t, &f), &res)| (t, f, res)).collect();
        let mut changed = false;
        for (t, f, res) in triples {
            if t == f {
                if rw.ssa().value(res).has_uses() {
                    rw.replace_all_uses(res, t);
                    changed = true;
                }
                continue;
            }
            let (Some(tb), Some(fb)) = (rw.behaviors().fold().constant_of(rw.ctx(), rw.ssa(), t).and_then(|k| k.scalar_bool()), rw.behaviors().fold().constant_of(rw.ctx(), rw.ssa(), f).and_then(|k| k.scalar_bool())) else { continue };
            if !tb && fb && rw.ssa().value(res).has_uses() {
                let one = create_bool(rw, true, op);
                let x = rw.create(
                    &arith::XOrI {
                        lhs: r.condition,
                        rhs: one,
                        result: mlircontext::Ty::I1,
                        ..Default::default()
                    },
                    op,
                );
                let not = rw.ssa().op(x).result(0);
                rw.replace_all_uses(res, not);
                changed = true;
            }
            if tb && !fb && rw.ssa().value(res).has_uses() {
                rw.replace_all_uses(res, r.condition);
                changed = true;
            }
        }
        changed
    }
}

/// 父 op 能放多块 region、可以直接用 `cf` 分支：`scf.execute_region`，或隔离于外层且不限单块的 op。
/// MLIR 这里问的是 `FunctionOpInterface`；这里还没有"函数"这一行为，先用 trait 近似
fn allows_cfg(rw: &Rewriter<'_, '_>, parent: OpId) -> bool {
    let ssa = rw.ssa();
    if ssa.op(parent).is::<scf::ExecuteRegion>() {
        return true;
    }
    let o = ssa.op(parent).data();
    !ssa.op(parent).regions().is_empty() && rw.ctx().has_trait(o, Traits::IS_ISOLATED_FROM_ABOVE) && !rw.ctx().has_trait(o, Traits::SINGLE_BLOCK)
}

/// 函数（或 execute_region）里的 `scf.execute_region` 展开成 `cf` 分支（MLIR 的 `MultiBlockExecuteInliner`）
struct MultiBlockExecuteInliner;

impl<'a> Rule<'a> for MultiBlockExecuteInliner {
    type Root = scf::ExecuteRegion;

    fn rewrite(&self, r: &scf::ExecuteRegion, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if r.no_inline {
            return false;
        }
        let Some(parent) = rw.ssa().op(op).parent_op() else { return false };
        if !allows_cfg(rw, parent) {
            return false;
        }
        let Some(&entry) = rw.ssa().region(r.region).blocks().first() else { return false };
        let prev = rw.ssa().op(op).parent_block().expect("op 在块里");
        let post = rw.split_block(op);
        rw.create_at(&cf::Br { dest: entry, ..Default::default() }, At::End(prev));
        for b in rw.ssa().region(r.region).blocks().to_vec() {
            let Some(y) = rw.ssa().block(b).last_op() else { continue };
            if !rw.ssa().op(y).is::<scf::YieldOp>() {
                continue;
            }
            let dest_operands = rw.ssa().op(y).operands().to_vec();
            rw.create(
                &cf::Br {
                    dest: post,
                    dest_operands,
                    ..Default::default()
                },
                y,
            );
            rw.erase(y);
        }
        rw.inline_region_before(r.region, post);
        let args: Vec<ValueId> = result_types(rw.ssa(), op).into_iter().map(|ty| { let h_ty = rw.ssa().interners().legacy_ty(&ty); rw.add_arg(post, h_ty) }).collect();
        rw.replace(op, &args);
        true
    }
}

/// `scf.while` 的 before 块与 `scf.condition`
fn while_parts(ssa: &SsaCfg<'_>, r: &scf::While) -> Option<(BlockId, OpId, scf::ConditionOp)> {
    let before = block(ssa, r.before)?;
    let c = ssa.block(before).last_op()?;
    Some((before, c, ssa.op(c).get::<scf::ConditionOp>()?))
}

/// after 块的参数
fn after_args(ssa: &SsaCfg<'_>, r: &scf::While) -> Vec<ValueId> {
    block(ssa, r.after).map(|b| ssa.block(b).args().to_vec()).unwrap_or_default()
}

/// 条件本身传进 after 时，after 里它恒为真（MLIR 的 `WhileConditionTruth`）
struct WhileConditionTruth;

impl<'a> Rule<'a> for WhileConditionTruth {
    type Root = scf::While;

    fn rewrite(&self, r: &scf::While, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some((_, _, cond)) = while_parts(rw.ssa(), r) else { return false };
        let mut t = None;
        let mut replaced = false;
        for (a, arg) in cond.args.iter().zip(after_args(rw.ssa(), r)) {
            if *a != cond.condition || !rw.ssa().value(arg).has_uses() {
                continue;
            }
            let c = match t {
                Some(c) => c,
                None => *t.insert(create_bool(rw, true, op)),
            };
            rw.replace_all_uses(arg, c);
            replaced = true;
        }
        replaced
    }
}

/// 条件是 `cmpi` 时，after 里对同样操作数的同（反）谓词比较恒为真（假）（MLIR 的 `WhileCmpCond`）
struct WhileCmpCond;

impl<'a> Rule<'a> for WhileCmpCond {
    type Root = scf::While;

    fn rewrite(&self, r: &scf::While, _: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some((_, _, cond)) = while_parts(rw.ssa(), r) else { return false };
        let Some(cmp) = rw.ssa().value(cond.condition).defining::<arith::CmpI>() else { return false };
        let sides = [cmp.lhs, cmp.rhs];
        let mut changed = false;
        for (a, arg) in cond.args.iter().zip(after_args(rw.ssa(), r)) {
            for i in 0..2 {
                if *a != sides[i] {
                    continue;
                }
                for u in rw.ssa().value(arg).uses().to_vec() {
                    if !rw.ssa().op(u.op).exists() {
                        continue;
                    }
                    let Some(cmp2) = rw.ssa().op(u.op).get::<arith::CmpI>() else { continue };
                    if [cmp2.lhs, cmp2.rhs][1 - i] != sides[1 - i] {
                        continue;
                    }
                    let same = if cmp2.predicate == cmp.predicate {
                        true
                    } else if cmp2.predicate == super::arith::invert(cmp.predicate) {
                        false
                    } else {
                        continue;
                    };
                    let c = create_bool(rw, same, u.op);
                    rw.replace(u.op, &[c]);
                    changed = true;
                }
            }
        }
        changed
    }
}

/// before 块参数原样（换了次序）传给 `scf.condition` 时，把次序摆齐（MLIR 的 `WhileOpAlignBeforeArgs`）
struct WhileOpAlignBeforeArgs;

impl<'a> Rule<'a> for WhileOpAlignBeforeArgs {
    type Root = scf::While;

    fn rewrite(&self, r: &scf::While, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ssa = rw.ssa();
        let Some((old_before, term, cond)) = while_parts(ssa, r) else { return false };
        let before_args = ssa.block(old_before).args().to_vec();
        if before_args == cond.args {
            return false;
        }
        let mut seen = std::collections::HashSet::new();
        if !cond.args.iter().all(|v| seen.insert(*v)) || before_args.len() != cond.args.len() {
            return false;
        }
        // mapping[j] = i：condition 的第 j 个参数是 before 的第 i 个块参数
        let mut mapping = alloc::vec![0; before_args.len()];
        for (i, a) in before_args.iter().enumerate() {
            let Some(j) = cond.args.iter().position(|x| x == a) else { return false };
            mapping[j] = i;
        }
        let Some(old_after) = block(ssa, r.after) else { return false };

        rw.create(
            &scf::ConditionOp {
                condition: cond.condition,
                args: before_args.clone(),
                ..Default::default()
            },
            term,
        );
        rw.erase(term);

        let old_types = result_types(rw.ssa(), op);
        let mut types = alloc::vec![Type::I1; before_args.len()];
        for (i, &j) in mapping.iter().enumerate() {
            types[j] = old_types[i].clone();
        }
        let new_loop = rw.create(
            &scf::While {
                inits: r.inits.clone(),
                results: types.iter().map(|t| rw.ssa().interners().legacy_ty(t)).collect(),
                ..Default::default()
            },
            op,
        );
        let (nb, na) = (rw.ssa().op(new_loop).region(0), rw.ssa().op(new_loop).region(1));
        let new_before = rw.add_block(nb);
        let before_new_args: Vec<ValueId> = r
            .inits
            .iter()
            .map(|&v| rw.ssa().value(v).ty().clone())
            .collect::<Vec<_>>()
            .into_iter()
            .map(|ty| { let h_ty = rw.ssa().interners().legacy_ty(&ty); rw.add_arg(new_before, h_ty) })
            .collect();
        let new_after = rw.add_block(na);
        let after_new_args: Vec<ValueId> = types.into_iter().map(|ty| { let h_ty = rw.ssa().interners().legacy_ty(&ty); rw.add_arg(new_after, h_ty) }).collect();
        let mut new_results = alloc::vec![ValueId::default(); mapping.len()];
        let mut new_after_args = alloc::vec![ValueId::default(); mapping.len()];
        for (i, &j) in mapping.iter().enumerate() {
            new_results[i] = rw.ssa().op(new_loop).result(j);
            new_after_args[i] = after_new_args[j];
        }
        rw.merge_blocks(old_before, new_before, &before_new_args);
        rw.merge_blocks(old_after, new_after, &new_after_args);
        rw.replace(op, &new_results);
        true
    }
}

/// `scf.condition` 前紧挨着同条件的 `scf.if`（else 为空）时，把 then 分支挪进 after（MLIR 的 `WhileMoveIfDown`）
struct WhileMoveIfDown;

impl<'a> Rule<'a> for WhileMoveIfDown {
    type Root = scf::While;

    fn rewrite(&self, r: &scf::While, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ssa = rw.ssa();
        let Some((_, term, cond)) = while_parts(ssa, r) else { return false };
        let Some(if_op) = ssa.op(term).prev() else { return false };
        let Some(i) = ssa.op(if_op).get::<scf::If>() else { return false };
        if i.condition != cond.condition || block(ssa, i.else_region).is_some_and(|b| ssa.block(b).len() != 1) {
            return false;
        }
        let Some(then_block) = block(ssa, i.then_region) else { return false };

        // condition 里 if 的结果：外面（before 继续/退出）用 else 的值，after 里用 then 的值
        let after = after_args(ssa, r);
        for (idx, &a) in cond.args.iter().enumerate() {
            let mlirformat::Def::Result(o, k) = rw.ssa().value(a).def() else { continue };
            if o != if_op {
                continue;
            }
            let k = k as usize;
            let then_v = rw.ssa().op(yield_of(rw.ssa(), i.then_region).expect("then yield")).operand(k);
            let else_v = rw.ssa().op(yield_of(rw.ssa(), i.else_region).expect("else yield")).operand(k);
            rw.replace_all_uses(rw.ssa().op(if_op).result(k), else_v);
            rw.replace_all_uses(after[idx], then_v);
        }

        // then 分支里用到的、定义在 before 里的值：经 condition 多传一份进 after
        let mut extra: Vec<ValueId> = Vec::new();
        for o in rw.ssa().op(if_op).preorder().skip(1) {
            for &v in rw.ssa().op(o).operands() {
                if value_region(rw.ssa(), v) == Some(r.before) && !extra.contains(&v) {
                    extra.push(v);
                }
            }
        }
        let extra_types: Vec<Type<'static>> = extra.iter().map(|&v| rw.ssa().value(v).ty().clone().into_static()).collect();
        let n_old = rw.ssa().op(op).results().len();
        let mut types = result_types(rw.ssa(), op);
        types.extend(extra_types.iter().cloned());
        let new_loop = rw.create(
            &scf::While {
                inits: r.inits.clone(),
                results: types.iter().map(|t| rw.ssa().interners().legacy_ty(t)).collect(),
                ..Default::default()
            },
            op,
        );
        let (nb, na) = (rw.ssa().op(new_loop).region(0), rw.ssa().op(new_loop).region(1));
        rw.inline_region(r.before, nb);
        rw.inline_region(r.after, na);
        let after_block = block(rw.ssa(), na).expect("after 块");
        let new_args: Vec<ValueId> = extra_types.into_iter().map(|ty| { let h_ty = rw.ssa().interners().legacy_ty(&ty); rw.add_arg(after_block, h_ty) }).collect();
        let mut args = rw.ssa().op(term).operand_group(1).to_vec();
        args.extend_from_slice(&extra);
        rw.set_operand_group(term, 1, &args);

        for (&v, &na) in extra.iter().zip(&new_args) {
            for u in rw.ssa().value(v).uses().to_vec() {
                if op_region(rw.ssa(), u.op).is_some_and(|ur| region_contains(rw.ssa(), i.then_region, ur)) {
                    rw.set_operand(u.op, u.index as usize, na);
                }
            }
        }

        let then_y = rw.ssa().block(then_block).last_op().expect("then yield");
        rw.erase(then_y);
        let first = rw.ssa().block(after_block).first_op().expect("after 块以 scf.yield 结尾");
        rw.inline_block_before(then_block, first, &[]);
        rw.erase(if_op);
        let results = rw.ssa().op(new_loop).results().to_vec();
        rw.replace(op, &results[..n_old]);
        true
    }
}

/// 迭代参数初值是去掉静态信息的 `tensor.cast`、对应结果只有一个使用时，把 cast 挪进循环（MLIR 的
/// `ForOpTensorCastFolder` + `replaceAndCastForOpIterArg`）
struct ForOpTensorCastFolder;

impl<'a> Rule<'a> for ForOpTensorCastFolder {
    type Root = scf::For;

    fn rewrite(&self, r: &scf::For, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        // 按位置逐个取结果，不复制结果列表（多数循环匹配不上，不该分配）
        let nres = rw.ssa().op(op).results().len();
        for (k, &init) in r.init_args.iter().enumerate().take(nres) {
            let res = rw.ssa().op(op).results()[k];
            let Some(c) = rw.ssa().value(init).defining::<tensor::CastOp>() else { continue };
            let src_ty = rw.ssa().value(c.source).ty().clone().into_static();
            if src_ty == *rw.ssa().interners().legacy_type(c.dest) || !super::bounds::preserves_static_information(rw.ssa().interners().legacy_type(c.dest), &src_ty) {
                continue;
            }
            if rw.ssa().value(res).uses().len() != 1 {
                continue;
            }
            let Some(old_block) = block(rw.ssa(), r.region) else { return false };
            let old_ty = c.dest.clone();

            // 新循环：第 k 个初值换成 cast 的源，属性照抄
            let mut n = r.clone();
            n.init_args[k] = c.source;
            n.results[k] = rw.ssa().interners().legacy_ty(&src_ty);
            let new_op = rw.create(&n, op);
            let nr = rw.ssa().op(new_op).region(0);
            let nb = rw.add_block(nr);
            let iv_ty = rw.ssa().value(r.lower_bound).ty().clone();
            let mut args = alloc::vec![{ let h_ty = rw.ssa().interners().legacy_ty(&iv_ty); rw.add_arg(nb, h_ty) }];
            for &v in &n.init_args {
                let ty = rw.ssa().value(v).ty().clone();
                args.push({ let h_ty = rw.ssa().interners().legacy_ty(&ty); rw.add_arg(nb, h_ty) });
            }
            // 块开头把新迭代参数 cast 回旧类型，旧循环体并进来
            let iter_arg = args[1 + k];
            let cin = rw.create_at(
                &tensor::CastOp {
                    source: iter_arg,
                    dest: old_ty.clone(),
                    ..Default::default()
                },
                At::End(nb),
            );
            args[1 + k] = rw.ssa().op(cin).result(0);
            rw.merge_blocks(old_block, nb, &args);
            // yield 前把第 k 个值 cast 成新类型
            let y = rw.ssa().block(nb).last_op().expect("循环体以 scf.yield 结尾");
            let yv = rw.ssa().op(y).operand(k);
            let cout = rw.create(
                &tensor::CastOp {
                    source: yv,
                    dest: rw.ssa().interners().legacy_ty(&src_ty),
                    ..Default::default()
                },
                y,
            );
            let mut vals = rw.ssa().op(y).operands().to_vec();
            vals[k] = rw.ssa().op(cout).result(0);
            create_yield(rw, vals, At::Before(y));
            rw.erase(y);
            // 循环后把第 k 个结果 cast 回旧类型
            let mut new_results = rw.ssa().op(new_op).results().to_vec();
            let back = rw.create_at(
                &tensor::CastOp {
                    source: new_results[k],
                    dest: old_ty,
                    ..Default::default()
                },
                At::After(new_op),
            );
            new_results[k] = rw.ssa().op(back).result(0);
            rw.replace(op, &new_results);
            return true;
        }
        false
    }
}
