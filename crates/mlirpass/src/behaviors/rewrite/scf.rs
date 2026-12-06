//! scf 方言的规范化规则（MLIR `SCF.cpp`），各 op 的规则按 MLIR 中的先后登记：先是 op 自己的规则，再是
//! region 分支的三条通用规则（MakeDead、RemoveDuplicate、RemoveDead），最后是内联。
//!
//! `IfOp::fold`（条件是 `xori %c, true` 时换成 `%c` 并交换两个分支）是原地折叠，要搬动块，折叠表的形状装不下，
//! 这里做成最高优先级的规则：MLIR 先折叠再套规则，效果相同。

use alloc::vec::Vec;

use mlircontext::{ApInt, BlockId, Const, IntoStatic, OpId, RegionId, Traits, Type, ValueId};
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
        if rw.ssa().blocks(r.else_region).is_empty() {
            return false;
        }
        let Some(x) = rw.def::<arith::XOrI>(r.condition) else { return false };
        if !is_one(rw, x.rhs) {
            return false;
        }
        rw.set_operand(op, 0, x.lhs);
        rw.swap_regions(r.then_region, r.else_region);
        true
    }
}

/// `v` 是整数常量 1（MLIR 的 `m_One`）
fn is_one(rw: &Rewriter<'_, '_>, v: ValueId) -> bool {
    rw.constant(v)
        .and_then(|a| Const::try_from(&a).ok())
        .and_then(|k| k.values.first().and_then(|s| s.int()))
        .is_some_and(|v| v.unsigned() == 1)
}

/// `v` 是 `i1` 常量时它的值（MLIR 的 `m_Constant(&BoolAttr)`）
fn bool_constant(rw: &Rewriter<'_, '_>, v: ValueId) -> Option<bool> {
    let k = Const::try_from(&rw.constant(v)?).ok()?;
    if k.ty != Type::I1 || k.elements {
        return None;
    }
    Some(k.values.first()?.int()?.unsigned() != 0)
}

/// region `r` 的唯一块（没有块时为 `None`）
fn block(ssa: &SsaCfg<'_>, r: RegionId) -> Option<BlockId> {
    ssa.blocks(r).last().copied()
}

/// region `r` 的块末尾的 `scf.yield`
fn yield_of(ssa: &SsaCfg<'_>, r: RegionId) -> Option<OpId> {
    let y = ssa.last_op(block(ssa, r)?)?;
    ssa.is::<scf::YieldOp>(y).then_some(y)
}

/// 值所在的 region（块参数所在块的、结果所在 op 的）
fn value_region(ssa: &SsaCfg<'_>, v: ValueId) -> Option<RegionId> {
    let b = match ssa.def(v) {
        mlirformat::Def::Arg(b, _) => b,
        mlirformat::Def::Result(o, _) => ssa.parent_block(o)?,
        _ => return None,
    };
    ssa.block_parent(b)
}

/// op 所在的 region
fn op_region(ssa: &SsaCfg<'_>, op: OpId) -> Option<RegionId> {
    ssa.block_parent(ssa.parent_block(op)?)
}

/// region `outer` 是 `r` 自己或它的祖先
fn region_contains(ssa: &SsaCfg<'_>, outer: RegionId, mut r: RegionId) -> bool {
    loop {
        if r == outer {
            return true;
        }
        let Some(p) = ssa.region_parent(r).and_then(|o| op_region(ssa, o)) else { return false };
        r = p;
    }
}

/// 新建 `scf.yield values`
fn create_yield(rw: &mut Rewriter<'_, '_>, values: Vec<ValueId>, at: At) -> OpId {
    let results_ty = values.iter().map(|&v| rw.ssa().value_type(v).clone().into_static()).collect();
    rw.create_at(
        &scf::YieldOp {
            results: values,
            results_ty,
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
            condition_ty: Type::I1,
            results,
            ..Default::default()
        },
        before,
    )
}

/// 新建 `arith.select`
fn create_select(rw: &mut Rewriter<'_, '_>, condition: ValueId, true_value: ValueId, false_value: ValueId, before: OpId) -> ValueId {
    let result = rw.ssa().value_type(true_value).clone().into_static();
    let s = rw.create(
        &arith::Select {
            condition,
            true_value,
            false_value,
            result,
            ..Default::default()
        },
        before,
    );
    rw.ssa().result(s, 0)
}

/// 新建 `i1` 常量
fn create_bool(rw: &mut Rewriter<'_, '_>, b: bool, before: OpId) -> ValueId {
    let c = rw.create(
        &arith::Constant {
            value: Const::int(ApInt::new(1, i128::from(b)), Type::I1).into(),
            result: Type::I1,
            ..Default::default()
        },
        before,
    );
    rw.ssa().result(c, 0)
}

/// 结果类型
fn result_types(ssa: &SsaCfg<'_>, op: OpId) -> Vec<Type<'static>> {
    ssa.results(op).iter().map(|&v| ssa.value_type(v).clone().into_static()).collect()
}

/// 相邻两个条件相同（或相反）的 `scf.if` 合成一个（MLIR 的 `CombineIfs`）
struct CombineIfs;

impl<'a> Rule<'a> for CombineIfs {
    type Root = scf::If;

    fn rewrite(&self, next: &scf::If, next_op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(prev_op) = rw.ssa().prev_op(next_op) else { return false };
        let Some(prev) = rw.ssa().get::<scf::If>(prev_op) else { return false };
        let ssa = rw.ssa();
        let next_else_block = block(ssa, next.else_region);
        let (mut next_then, mut next_else) = (None, None);
        if next.condition == prev.condition {
            next_then = block(ssa, next.then_region);
            next_else = next_else_block;
        }
        if let Some(x) = rw.def::<arith::XOrI>(next.condition)
            && x.lhs == prev.condition
            && is_one(rw, x.rhs)
        {
            next_else = block(ssa, next.then_region);
            next_then = next_else_block;
        }
        if let Some(x) = rw.def::<arith::XOrI>(prev.condition)
            && x.lhs == next.condition
            && is_one(rw, x.rhs)
        {
            next_else = block(ssa, next.then_region);
            next_then = next_else_block;
        }
        if next_then.is_none() && next_else.is_none() {
            return false;
        }

        // prev 的结果在 next 的分支里改用 prev 对应分支 yield 的值
        let prev_then_yielded = yield_of(ssa, prev.then_region).map(|y| ssa.operands(y).to_vec()).unwrap_or_default();
        let prev_else_yielded = yield_of(ssa, prev.else_region).map(|y| ssa.operands(y).to_vec()).unwrap_or_default();
        let then_region = next_then.and_then(|b| ssa.block_parent(b));
        let else_region = next_else.and_then(|b| ssa.block_parent(b));
        let results = ssa.results(prev_op).to_vec();
        for ((r, t), e) in results.into_iter().zip(prev_then_yielded).zip(prev_else_yielded) {
            for u in rw.ssa().uses(r).to_vec() {
                let Some(ur) = op_region(rw.ssa(), u.op) else { continue };
                if then_region.is_some_and(|tr| region_contains(rw.ssa(), tr, ur)) {
                    rw.set_operand(u.op, u.index as usize, t);
                } else if else_region.is_some_and(|er| region_contains(rw.ssa(), er, ur)) {
                    rw.set_operand(u.op, u.index as usize, e);
                }
            }
        }

        let n_prev = rw.ssa().results(prev_op).len();
        let mut types = result_types(rw.ssa(), prev_op);
        types.extend(result_types(rw.ssa(), next_op));
        let combined = create_if(rw, prev.condition, types, next_op);
        let (c_then, c_else) = (rw.ssa().region(combined, 0), rw.ssa().region(combined, 1));

        rw.inline_region(prev.then_region, c_then);
        if let Some(nt) = next_then {
            merge_yielding(rw, nt, c_then);
        }
        rw.inline_region(prev.else_region, c_else);
        if let Some(ne) = next_else {
            if rw.ssa().blocks(c_else).is_empty() {
                let r = rw.ssa().block_parent(ne).expect("块在 region 里");
                rw.inline_region(r, c_else);
            } else {
                merge_yielding(rw, ne, c_else);
            }
        }

        let all = rw.ssa().results(combined).to_vec();
        rw.replace(prev_op, &all[..n_prev]);
        rw.replace(next_op, &all[n_prev..]);
        true
    }
}

/// 把块 `src` 并到 region `dst` 的块末尾，两个 `scf.yield` 合成一个（先 `dst` 的值，后 `src` 的）
fn merge_yielding(rw: &mut Rewriter<'_, '_>, src: BlockId, dst: RegionId) {
    let first = yield_of(rw.ssa(), dst).expect("scf.if 分支以 scf.yield 结尾");
    let second = rw.ssa().last_op(src).expect("scf.if 分支以 scf.yield 结尾");
    let dst_block = block(rw.ssa(), dst).expect("region 有块");
    rw.merge_blocks(src, dst_block, &[]);
    let mut values = rw.ssa().operands(first).to_vec();
    values.extend_from_slice(rw.ssa().operands(second));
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
        if ssa.block_len(then_block) != 2 {
            return false;
        }
        let else_block = block(ssa, r.else_region);
        if else_block.is_some_and(|b| ssa.block_len(b) != 1) {
            return false;
        }
        let Some(nested_op) = ssa.first_op(then_block) else { return false };
        let Some(nested) = ssa.get::<scf::If>(nested_op) else { return false };
        if block(ssa, nested.else_region).is_some_and(|b| ssa.block_len(b) != 1) {
            return false;
        }
        let Some(then_y) = yield_of(ssa, r.then_region) else { return false };
        let mut then_yield = ssa.operands(then_y).to_vec();
        let else_yield = yield_of(ssa, r.else_region).map(|y| ssa.operands(y).to_vec()).unwrap_or_default();
        let mut to_select = Vec::new();
        for (i, v) in then_yield.clone().into_iter().enumerate() {
            if ssa.defining_op(v) == Some(nested_op) {
                let mlirformat::Def::Result(_, idx) = ssa.def(v) else { return false };
                let (Some(ny), Some(ey)) = (yield_of(ssa, nested.else_region), yield_of(ssa, nested.then_region)) else {
                    return false;
                };
                if ssa.operand(ny, idx as usize) != else_yield[i] {
                    return false;
                }
                then_yield[i] = ssa.operand(ey, idx as usize);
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
                result: Type::I1,
                ..Default::default()
            },
            op,
        );
        let cond = rw.ssa().result(and, 0);
        let types = result_types(rw.ssa(), op);
        let new_if = create_if(rw, cond, types, op);
        let new_then = rw.ssa().region(new_if, 0);
        let new_block = rw.add_block(new_then);
        let mut results = rw.ssa().results(new_if).to_vec();
        for i in to_select {
            results[i] = create_select(rw, r.condition, then_yield[i], else_yield[i], new_if);
        }
        let nested_then = block(rw.ssa(), nested.then_region).expect("scf.if 有 then 块");
        rw.merge_blocks(nested_then, new_block, &[]);
        let old_y = rw.ssa().last_op(new_block).expect("then 块以 scf.yield 结尾");
        create_yield(rw, then_yield, At::Before(old_y));
        rw.erase(old_y);
        if !else_yield.is_empty() {
            let new_else = rw.ssa().region(new_if, 1);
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
        if rw.constant(r.condition).is_some() {
            return false;
        }
        let end = value_region(rw.ssa(), r.condition);
        let (mut t, mut f) = (None, None);
        let mut changed = false;
        for u in rw.ssa().uses(r.condition).to_vec() {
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
                region = rw.ssa().region_parent(reg).and_then(|o| op_region(rw.ssa(), o));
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
        let n = ssa.results(op).len();
        if n == 0 {
            return false;
        }
        let (Some(ty), Some(ey)) = (yield_of(ssa, r.then_region), yield_of(ssa, r.else_region)) else {
            return false;
        };
        let (tv, fv) = (ssa.operands(ty).to_vec(), ssa.operands(ey).to_vec());
        let stays = |t: ValueId, f: ValueId| value_region(ssa, t) == Some(r.then_region) || value_region(ssa, f) == Some(r.else_region);
        let kept: Vec<Type<'static>> = tv.iter().zip(&fv).filter(|&(&t, &f)| stays(t, f)).map(|(&t, _)| ssa.value_type(t).clone().into_static()).collect();
        if kept.len() == n {
            return false;
        }
        let keep: Vec<bool> = tv.iter().zip(&fv).map(|(&t, &f)| stays(t, f)).collect();

        let new_if = create_if(rw, r.condition, kept, op);
        let (nt, ne) = (rw.ssa().region(new_if, 0), rw.ssa().region(new_if, 1));
        rw.inline_region(r.then_region, nt);
        rw.inline_region(r.else_region, ne);
        let mut results = Vec::with_capacity(n);
        let (mut true_yields, mut false_yields) = (Vec::new(), Vec::new());
        for (i, (&t, &f)) in tv.iter().zip(&fv).enumerate() {
            if keep[i] {
                results.push(rw.ssa().result(new_if, true_yields.len()));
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
        if !ssa.results(op).is_empty() {
            return false;
        }
        if !block(ssa, r.else_region).is_some_and(|b| ssa.block_len(b) == 1) {
            return false;
        }
        let new_if = rw.create(r, op);
        let nt = rw.ssa().region(new_if, 0);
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
        if ssa.results(op).is_empty() {
            return false;
        }
        let (Some(ty), Some(ey)) = (yield_of(ssa, r.then_region), yield_of(ssa, r.else_region)) else {
            return false;
        };
        let triples: Vec<(ValueId, ValueId, ValueId)> = ssa.operands(ty).iter().zip(ssa.operands(ey)).zip(ssa.results(op)).map(|((&t, &f), &res)| (t, f, res)).collect();
        let mut changed = false;
        for (t, f, res) in triples {
            if t == f {
                if rw.ssa().has_uses(res) {
                    rw.replace_all_uses(res, t);
                    changed = true;
                }
                continue;
            }
            let (Some(tb), Some(fb)) = (bool_constant(rw, t), bool_constant(rw, f)) else { continue };
            if !tb && fb && rw.ssa().has_uses(res) {
                let one = create_bool(rw, true, op);
                let x = rw.create(
                    &arith::XOrI {
                        lhs: r.condition,
                        rhs: one,
                        result: Type::I1,
                        ..Default::default()
                    },
                    op,
                );
                let not = rw.ssa().result(x, 0);
                rw.replace_all_uses(res, not);
                changed = true;
            }
            if tb && !fb && rw.ssa().has_uses(res) {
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
    if ssa.is::<scf::ExecuteRegion>(parent) {
        return true;
    }
    let o = ssa.op(parent);
    !ssa.regions(parent).is_empty() && rw.ctx().has_trait(o, Traits::IS_ISOLATED_FROM_ABOVE) && !rw.ctx().has_trait(o, Traits::SINGLE_BLOCK)
}

/// 函数（或 execute_region）里的 `scf.execute_region` 展开成 `cf` 分支（MLIR 的 `MultiBlockExecuteInliner`）
struct MultiBlockExecuteInliner;

impl<'a> Rule<'a> for MultiBlockExecuteInliner {
    type Root = scf::ExecuteRegion;

    fn rewrite(&self, r: &scf::ExecuteRegion, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if r.no_inline {
            return false;
        }
        let Some(parent) = rw.ssa().parent_op(op) else { return false };
        if !allows_cfg(rw, parent) {
            return false;
        }
        let Some(&entry) = rw.ssa().blocks(r.region).first() else { return false };
        let prev = rw.ssa().parent_block(op).expect("op 在块里");
        let post = rw.split_block(op);
        rw.create_at(&cf::Br { dest: entry, ..Default::default() }, At::End(prev));
        for b in rw.ssa().blocks(r.region).to_vec() {
            let Some(y) = rw.ssa().last_op(b) else { continue };
            if !rw.ssa().is::<scf::YieldOp>(y) {
                continue;
            }
            let dest_operands = rw.ssa().operands(y).to_vec();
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
        let args: Vec<ValueId> = result_types(rw.ssa(), op).into_iter().map(|ty| rw.add_arg(post, ty)).collect();
        rw.replace(op, &args);
        true
    }
}

/// `scf.while` 的 before 块与 `scf.condition`
fn while_parts(ssa: &SsaCfg<'_>, r: &scf::While) -> Option<(BlockId, OpId, scf::ConditionOp)> {
    let before = block(ssa, r.before)?;
    let c = ssa.last_op(before)?;
    Some((before, c, ssa.get::<scf::ConditionOp>(c)?))
}

/// after 块的参数
fn after_args(ssa: &SsaCfg<'_>, r: &scf::While) -> Vec<ValueId> {
    block(ssa, r.after).map(|b| ssa.args(b).to_vec()).unwrap_or_default()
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
            if *a != cond.condition || !rw.ssa().has_uses(arg) {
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
        let Some(cmp) = rw.def::<arith::CmpI>(cond.condition) else { return false };
        let sides = [cmp.lhs, cmp.rhs];
        let mut changed = false;
        for (a, arg) in cond.args.iter().zip(after_args(rw.ssa(), r)) {
            for i in 0..2 {
                if *a != sides[i] {
                    continue;
                }
                for u in rw.ssa().uses(arg).to_vec() {
                    if !rw.ssa().contains(u.op) {
                        continue;
                    }
                    let Some(cmp2) = rw.ssa().get::<arith::CmpI>(u.op) else { continue };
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
        let before_args = ssa.args(old_before).to_vec();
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
                condition_ty: Type::I1,
                args: before_args.clone(),
                args_ty: before_args.iter().map(|&v| rw.ssa().value_type(v).clone().into_static()).collect(),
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
                inits_ty: r.inits_ty.clone(),
                results: types.clone(),
                ..Default::default()
            },
            op,
        );
        let (nb, na) = (rw.ssa().region(new_loop, 0), rw.ssa().region(new_loop, 1));
        let new_before = rw.add_block(nb);
        let before_new_args: Vec<ValueId> = r
            .inits
            .iter()
            .map(|&v| rw.ssa().value_type(v).clone())
            .collect::<Vec<_>>()
            .into_iter()
            .map(|ty| rw.add_arg(new_before, ty))
            .collect();
        let new_after = rw.add_block(na);
        let after_new_args: Vec<ValueId> = types.into_iter().map(|ty| rw.add_arg(new_after, ty)).collect();
        let mut new_results = alloc::vec![ValueId::default(); mapping.len()];
        let mut new_after_args = alloc::vec![ValueId::default(); mapping.len()];
        for (i, &j) in mapping.iter().enumerate() {
            new_results[i] = rw.ssa().result(new_loop, j);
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
        let Some(if_op) = ssa.prev_op(term) else { return false };
        let Some(i) = ssa.get::<scf::If>(if_op) else { return false };
        if i.condition != cond.condition || block(ssa, i.else_region).is_some_and(|b| ssa.block_len(b) != 1) {
            return false;
        }
        let Some(then_block) = block(ssa, i.then_region) else { return false };

        // condition 里 if 的结果：外面（before 继续/退出）用 else 的值，after 里用 then 的值
        let after = after_args(ssa, r);
        for (idx, &a) in cond.args.iter().enumerate() {
            let mlirformat::Def::Result(o, k) = rw.ssa().def(a) else { continue };
            if o != if_op {
                continue;
            }
            let k = k as usize;
            let then_v = rw.ssa().operand(yield_of(rw.ssa(), i.then_region).expect("then yield"), k);
            let else_v = rw.ssa().operand(yield_of(rw.ssa(), i.else_region).expect("else yield"), k);
            rw.replace_all_uses(rw.ssa().result(if_op, k), else_v);
            rw.replace_all_uses(after[idx], then_v);
        }

        // then 分支里用到的、定义在 before 里的值：经 condition 多传一份进 after
        let mut extra: Vec<ValueId> = Vec::new();
        for o in rw.ssa().preorder(if_op).skip(1) {
            for &v in rw.ssa().operands(o) {
                if value_region(rw.ssa(), v) == Some(r.before) && !extra.contains(&v) {
                    extra.push(v);
                }
            }
        }
        let extra_types: Vec<Type<'static>> = extra.iter().map(|&v| rw.ssa().value_type(v).clone().into_static()).collect();
        let n_old = rw.ssa().results(op).len();
        let mut types = result_types(rw.ssa(), op);
        types.extend(extra_types.iter().cloned());
        let new_loop = rw.create(
            &scf::While {
                inits: r.inits.clone(),
                inits_ty: r.inits_ty.clone(),
                results: types,
                ..Default::default()
            },
            op,
        );
        let (nb, na) = (rw.ssa().region(new_loop, 0), rw.ssa().region(new_loop, 1));
        rw.inline_region(r.before, nb);
        rw.inline_region(r.after, na);
        let after_block = block(rw.ssa(), na).expect("after 块");
        let new_args: Vec<ValueId> = extra_types.into_iter().map(|ty| rw.add_arg(after_block, ty)).collect();
        let mut args = rw.ssa().operand_group(term, 1).to_vec();
        args.extend_from_slice(&extra);
        rw.set_operand_group(term, 1, &args);

        for (&v, &na) in extra.iter().zip(&new_args) {
            for u in rw.ssa().uses(v).to_vec() {
                if op_region(rw.ssa(), u.op).is_some_and(|ur| region_contains(rw.ssa(), i.then_region, ur)) {
                    rw.set_operand(u.op, u.index as usize, na);
                }
            }
        }

        let then_y = rw.ssa().last_op(then_block).expect("then yield");
        rw.erase(then_y);
        let first = rw.ssa().first_op(after_block).expect("after 块以 scf.yield 结尾");
        rw.inline_block_before(then_block, first, &[]);
        rw.erase(if_op);
        let results = rw.ssa().results(new_loop).to_vec();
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
        let results = rw.ssa().results(op).to_vec();
        for (k, (&init, &res)) in r.init_args.iter().zip(&results).enumerate() {
            let Some(c) = rw.def::<tensor::CastOp>(init) else { continue };
            let src_ty = rw.ssa().value_type(c.source).clone().into_static();
            if src_ty == c.dest || !super::bounds::preserves_static_information(&c.dest, &src_ty) {
                continue;
            }
            if rw.ssa().uses(res).len() != 1 {
                continue;
            }
            let Some(old_block) = block(rw.ssa(), r.region) else { return false };
            let old_ty = c.dest.clone();

            // 新循环：第 k 个初值换成 cast 的源，属性照抄
            let mut n = r.clone();
            n.init_args[k] = c.source;
            n.results[k] = src_ty.clone();
            let new_op = rw.create(&n, op);
            let nr = rw.ssa().region(new_op, 0);
            let nb = rw.add_block(nr);
            let iv_ty = rw.ssa().value_type(r.lower_bound).clone();
            let mut args = alloc::vec![rw.add_arg(nb, iv_ty)];
            for &v in &n.init_args {
                let ty = rw.ssa().value_type(v).clone();
                args.push(rw.add_arg(nb, ty));
            }
            // 块开头把新迭代参数 cast 回旧类型，旧循环体并进来
            let iter_arg = args[1 + k];
            let cin = rw.create_at(
                &tensor::CastOp {
                    source: iter_arg,
                    source_ty: src_ty.clone(),
                    dest: old_ty.clone(),
                    ..Default::default()
                },
                At::End(nb),
            );
            args[1 + k] = rw.ssa().result(cin, 0);
            rw.merge_blocks(old_block, nb, &args);
            // yield 前把第 k 个值 cast 成新类型
            let y = rw.ssa().last_op(nb).expect("循环体以 scf.yield 结尾");
            let yv = rw.ssa().operand(y, k);
            let cout = rw.create(
                &tensor::CastOp {
                    source: yv,
                    source_ty: old_ty.clone(),
                    dest: src_ty.clone(),
                    ..Default::default()
                },
                y,
            );
            let mut vals = rw.ssa().operands(y).to_vec();
            vals[k] = rw.ssa().result(cout, 0);
            create_yield(rw, vals, At::Before(y));
            rw.erase(y);
            // 循环后把第 k 个结果 cast 回旧类型
            let mut new_results = rw.ssa().results(new_op).to_vec();
            let back = rw.create_at(
                &tensor::CastOp {
                    source: new_results[k],
                    source_ty: src_ty,
                    dest: old_ty,
                    ..Default::default()
                },
                At::After(new_op),
            );
            new_results[k] = rw.ssa().result(back, 0);
            rw.replace(op, &new_results);
            return true;
        }
        false
    }
}
