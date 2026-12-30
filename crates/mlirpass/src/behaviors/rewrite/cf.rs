//! cf 方言的规范化规则（MLIR `ControlFlowOps.cpp`），各 op 的规则按 MLIR 中的先后登记。
//!
//! MLIR 的 `SimplifyUniformBlockArguments` 是挂在 `BranchOpInterface` 上的接口规则，由 `cf.cond_br` 与
//! `cf.switch` 各登记一次，展开到每个分支 op 上时排在登记位置：`cf.cond_br` 上在它自己的规则之后，`cf.switch`
//! 上在它自己的规则之前，`cf.br` 上在 `BranchOp::canonicalize` 之后（那里已经对唯一的后继做过同样的事，不再重复）。

use crate::consts::CtxBuild;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use std::collections::HashSet;

use mlircontext::{Attr, AttrData, BlockId, OpId, Signedness, Ty, ValueId, Context};
use mlirformat::{ApInt, Const, Shaped, Printer};
use mlircontext::StaticSingleAssignment;
use mlirformat::dialects::{arith, cf, ub};

use super::{Rewriter, Rule, RuleTable};

pub(super) fn register(t: &mut RuleTable) {
    t.add(AssertTrue);
    t.add(BrCanonicalize);
    t.add(ConstCondBranch)
        .add(PassThroughCondBranch)
        .add(CondBranchIdenticalSuccessors)
        .add(CondBranchFromCondBranchOnSameCondition);
    t.add(CondBranchTruthPropagation).add(DropUnreachableCondBranch).add(UniformBlockArgumentsCondBr);
    t.add(UniformBlockArgumentsSwitch).add(SwitchWithOnlyDefault).add(DropSwitchCasesThatMatchDefault).add(ConstSwitchValue);
    t.add(PassThroughSwitch).add(SwitchFromSwitchOnSameCondition).add(SwitchFromDefaultSwitchOnSameCondition);
}

// ---- 公共 ----


/// 块唯一的一条入边的来源块（MLIR 的 `getSinglePredecessor`：同一块来的两条边也不算）
fn single_pred(ssa: &StaticSingleAssignment<'_>, b: BlockId) -> Option<BlockId> {
    match ssa.block(b).preds() {
        [u] => ssa.op(u.op).parent_block(),
        _ => None,
    }
}

/// 所有入边都来自同一块时的那个块（MLIR 的 `getUniquePredecessor`）
fn unique_pred(ssa: &StaticSingleAssignment<'_>, b: BlockId) -> Option<BlockId> {
    let mut it = ssa.block(b).preds().iter().map(|u| ssa.op(u.op).parent_block());
    let first = it.next()??;
    it.all(|p| p == Some(first)).then_some(first)
}

/// 块 `b` 末尾的 `cf.br`
fn br_of(ssa: &StaticSingleAssignment<'_>, b: BlockId) -> Option<(OpId, cf::Br)> {
    let t = ssa.block(b).last_op()?;
    Some((t, ssa.op(t).get::<cf::Br>()?))
}

/// 后继 `succ` 只有一个无条件跳转时，越过它：得出新的后继与传给它的操作数（MLIR 的 `collapseBranch`）
fn collapse(ssa: &StaticSingleAssignment<'_>, succ: BlockId, operands: &[ValueId]) -> Option<(BlockId, Vec<ValueId>)> {
    if ssa.block(succ).len() != 1 {
        return None;
    }
    let (t, br) = br_of(ssa, succ)?;
    // 块参数只能被这个跳转用
    if ssa.block(succ).args().iter().any(|&a| ssa.value(a).uses().iter().any(|u| u.op != t)) {
        return None;
    }
    // 不越过死循环，也不越过参与环的跳转
    let dest = br.dest;
    if dest == succ {
        return None;
    }
    let mut visited = HashSet::from([succ, dest]);
    let mut next = br_of(ssa, dest);
    while let Some((_, n)) = next {
        if !visited.insert(n.dest) {
            return None;
        }
        next = br_of(ssa, n.dest);
    }
    let ops = br
        .dest_operands
        .iter()
        .map(|&v| match ssa.value(v).def() {
            mlircontext::Def::Arg(b, i) if b == succ => operands[i as usize],
            _ => v,
        })
        .collect();
    Some((dest, ops))
}

/// 在 `root` 之前新建 `cf.br`，再删掉 `root`
fn replace_with_br(rw: &mut Rewriter<'_, '_>, root: OpId, dest: BlockId, dest_operands: Vec<ValueId>) -> bool {
    rw.create(
        &cf::Br {
            dest,
            dest_operands,
            ..Default::default()
        },
        root,
    );
    rw.replace(root, &[]);
    true
}

/// 块 `dest` 的某个块参数，各前驱传来的都是同一个值时，改用这个值（MLIR 的 `simplifyUniformBlockArgs`）
/// `devirt`：只有一个前驱的块参数也换（MLIR 的 `cf` 规范化不做，llvm 方言的 simplify-cfg 做：调用目标、常量能透过去）
pub(crate) fn uniform_block_args(rw: &mut Rewriter<'_, '_>, dest: BlockId, devirt: bool) -> bool {
    let preds = rw.ssa().block(dest).preds().to_vec();
    // `devirt` 时入边上的值支配这个块；回边送回参数自己的不算——
    // xxh64 收尾循环的 `read = if aligned { get_aligned_chunk } else { get_unaligned_chunk }`：条件是常量 false，头参数
    // 只收 addressof @get_unaligned_chunk 与它自己，换掉后间接调用才能去虚化、内联
    let exp = devirt;
    if preds.is_empty() {
        return false;
    }
    // 只有一个前驱、开关关着时只换常量：json 跳空白的 switch 缺省边给块参数传常量 true，块里 `xor %arg, true` 再分支，
    // 选指令后成了 `mov x0, #1; eor x0, x0, x0; cbz x0`（每次跳完空白都判一次恒为假的条件）。switch 的后继不能并进前驱，
    // 块参数一直留着；换成常量后 xor 与分支折掉
    // （只在 llvm 方言的分支上：cf 方言照 MLIR 的 simplifyUniformBlockArgs，上游对拍）
    let single_const = preds.len() == 1 && !exp && {
        let t = rw.ssa().op(preds[0].op);
        t.is::<mlirformat::dialects::llvm::SwitchOp>() || t.is::<mlirformat::dialects::llvm::CondBrOp>()
    };
    if preds.len() == 1 && !exp && !single_const {
        return false;
    }
    let args = rw.ssa().block(dest).args().to_vec();
    if !args.iter().any(|&a| rw.ssa().value(a).has_uses()) {
        return false;
    }
    // 各入边送的实参，每个前驱终结符只取一次：几百个分支去同一块的 switch 在 `preds` 里有几百项，逐边逐参数各解析一次整个
    // switch 是立方级（j8 的字节码分派编几分钟不停）
    let mut seen = HashSet::new();
    let mut edges: Vec<Vec<ValueId>> = Vec::with_capacity(preds.len());
    for u in preds.iter().filter(|u| seen.insert(u.op)) {
        let Some(all) = rw.behaviors().branch().all_operands(rw.ssa(), u.op) else { return false };
        edges.extend(rw.ssa().op(u.op).successors().iter().zip(all).filter(|(s, _)| **s == dest).map(|(_, vs)| vs));
    }
    let mut changed = false;
    for (n, a) in args.into_iter().enumerate() {
        if !rw.ssa().value(a).has_uses() {
            continue;
        }
        // 各入边送进来的值都相同（回边送回自己的不算）时换成它；bad：有拿不到实参的边或两个不同的值
        let (mut common, mut bad): (Option<ValueId>, bool) = (None, false);
        for vs in &edges {
            let v = vs.get(n).copied();
            if exp && v == Some(a) {
                continue;
            }
            if v.is_none() || (common.is_some() && common != v) {
                bad = true;
                break;
            }
            common = v;
        }
        if single_const && common.is_some_and(|c| rw.behaviors().fold().scalar_int_of(rw.ctx(), rw.ssa(), c).is_none()) {
            continue;
        }
        if !bad
            && let Some(c) = common
            && c != a
        {
            rw.replace_all_uses(a, c);
            // 边上传的 `a` 也跟着换了
            edges.iter_mut().flatten().filter(|v| **v == a).for_each(|v| *v = c);
            changed = true;
        }
    }
    changed
}

// ---- cf.assert ----

/// `cf.assert true` 删掉
struct AssertTrue;

impl<'a> Rule<'a> for AssertTrue {
    type Root = cf::Assert;

    fn rewrite(&self, r: &cf::Assert, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if rw.behaviors().fold().scalar_int_of(rw.ctx(), rw.ssa(), r.arg).is_none_or(|v| v.unsigned() != 1) {
            return false;
        }
        rw.erase(op);
        true
    }
}

// ---- cf.br ----

/// `BranchOp::canonicalize`：并入唯一前驱的后继块；越过只有跳转的后继；统一的块参数换成传入的值
struct BrCanonicalize;

impl<'a> Rule<'a> for BrCanonicalize {
    type Root = cf::Br;

    fn rewrite(&self, r: &cf::Br, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ssa = rw.ssa();
        let parent = ssa.op(op).parent_block();
        let succ = r.dest;
        // 后继只有这一条入边：把它并进来
        if Some(succ) != parent && ssa.block(succ).preds().len() == 1 && !r.dest_operands.iter().any(|&v| matches!(ssa.value(v).def(), mlircontext::Def::Arg(b, _) if b == succ)) {
            let Some(parent) = parent else { return false };
            rw.erase(op);
            rw.merge_blocks(succ, parent, &r.dest_operands);
            return true;
        }
        // 越过只有跳转的后继
        if Some(succ) != parent
            && let Some((dest, ops)) = collapse(ssa, succ, &r.dest_operands)
        {
            return replace_with_br(rw, op, dest, ops);
        }
        uniform_block_args(rw, succ, false)
    }
}

// ---- cf.cond_br ----

/// 条件是常量：改成无条件跳转
struct ConstCondBranch;

impl<'a> Rule<'a> for ConstCondBranch {
    type Root = cf::CondBr;

    fn rewrite(&self, r: &cf::CondBr, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        match rw.behaviors().fold().scalar_int_of(rw.ctx(), rw.ssa(), r.condition) {
            Some(c) if !c.is_zero() => replace_with_br(rw, op, r.true_dest, r.true_dest_operands.clone()),
            Some(_) => replace_with_br(rw, op, r.false_dest, r.false_dest_operands.clone()),
            None => false,
        }
    }
}

/// 越过只有跳转的后继
struct PassThroughCondBranch;

impl<'a> Rule<'a> for PassThroughCondBranch {
    type Root = cf::CondBr;

    fn rewrite(&self, r: &cf::CondBr, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let t = collapse(rw.ssa(), r.true_dest, &r.true_dest_operands);
        let f = collapse(rw.ssa(), r.false_dest, &r.false_dest_operands);
        if t.is_none() && f.is_none() {
            return false;
        }
        let (true_dest, true_dest_operands) = t.unwrap_or((r.true_dest, r.true_dest_operands.clone()));
        let (false_dest, false_dest_operands) = f.unwrap_or((r.false_dest, r.false_dest_operands.clone()));
        let n = cf::CondBr {
            condition: r.condition,
            branch_weights: r.branch_weights.clone(),
            true_dest,
            true_dest_operands,
            false_dest,
            false_dest_operands,
            ..Default::default()
        };
        rw.create(&n, op);
        rw.replace(op, &[]);
        true
    }
}

/// 两个后继相同：操作数也相同就改成无条件跳转；否则（后继只从这里进）不同的操作数用 `arith.select` 选
struct CondBranchIdenticalSuccessors;

impl<'a> Rule<'a> for CondBranchIdenticalSuccessors {
    type Root = cf::CondBr;

    fn rewrite(&self, r: &cf::CondBr, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let dest = r.true_dest;
        if dest != r.false_dest {
            return false;
        }
        if r.true_dest_operands == r.false_dest_operands {
            return replace_with_br(rw, op, dest, r.true_dest_operands.clone());
        }
        if unique_pred(rw.ssa(), dest) != rw.ssa().op(op).parent_block() {
            return false;
        }
        let mut merged = Vec::with_capacity(r.true_dest_operands.len());
        for (&t, &f) in r.true_dest_operands.iter().zip(&r.false_dest_operands) {
            if t == f {
                merged.push(t);
                continue;
            }
            let result_id = rw.ssa().value(t).ty();
            let s = rw.create(
                &arith::Select {
                    condition: r.condition,
                    true_value: t,
                    false_value: f,
                    result: result_id,
                    ..Default::default()
                },
                op,
            );
            merged.push(rw.ssa().op(s).results()[0]);
        }
        replace_with_br(rw, op, dest, merged)
    }
}

/// 唯一前驱按同一条件分支到这里：条件已知，改成无条件跳转
struct CondBranchFromCondBranchOnSameCondition;

impl<'a> Rule<'a> for CondBranchFromCondBranchOnSameCondition {
    type Root = cf::CondBr;

    fn rewrite(&self, r: &cf::CondBr, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ssa = rw.ssa();
        let Some(current) = ssa.op(op).parent_block() else { return false };
        let Some(pred) = single_pred(ssa, current) else { return false };
        let Some(p) = ssa.block(pred).last_op().and_then(|t| ssa.op(t).get::<cf::CondBr>()) else { return false };
        if p.condition != r.condition {
            return false;
        }
        if current == p.true_dest {
            replace_with_br(rw, op, r.true_dest, r.true_dest_operands.clone())
        } else {
            replace_with_br(rw, op, r.false_dest, r.false_dest_operands.clone())
        }
    }
}

/// 只从这条边进入的后继里，条件的使用换成常量 true / false
struct CondBranchTruthPropagation;

impl CondBranchTruthPropagation {
    fn propagate(rw: &mut Rewriter<'_, '_>, op: OpId, cond: ValueId, dest: BlockId, value: bool) -> bool {
        let ctx = rw.ctx();
        if single_pred(rw.ssa(), dest).is_none() {
            return false;
        }
        let uses = rw.ssa().value(cond).uses().to_vec();
        let mut c = None;
        let mut replaced = false;
        for u in uses {
            if rw.ssa().op(u.op).parent_block() != Some(dest) {
                continue;
            }
            replaced = true;
            let k = *c.get_or_insert_with(|| {
                let n = rw.create(
                    &arith::Constant {
                        value: Const::int(ApInt::new(1, i128::from(value)), Ty::I1).into_attr(ctx),
                        result: mlircontext::Ty::I1,
                        ..Default::default()
                    },
                    op,
                );
                rw.ssa().op(n).results()[0]
            });
            rw.set_operand(u.op, u.index as usize, k);
        }
        replaced
    }
}

impl<'a> Rule<'a> for CondBranchTruthPropagation {
    type Root = cf::CondBr;

    fn rewrite(&self, r: &cf::CondBr, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let t = Self::propagate(rw, op, r.condition, r.true_dest, true);
        let f = Self::propagate(rw, op, r.condition, r.false_dest, false);
        t || f
    }
}

/// 一个后继只有 `ub.unreachable`：改成跳到另一个
struct DropUnreachableCondBranch;

impl<'a> Rule<'a> for DropUnreachableCondBranch {
    type Root = cf::CondBr;

    fn rewrite(&self, r: &cf::CondBr, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ssa = rw.ssa();
        let unreachable = |b: BlockId| ssa.block(b).len() == 1 && ssa.block(b).last_op().is_some_and(|t| ssa.op(t).is::<ub::UnreachableOp>());
        if unreachable(r.true_dest) {
            return replace_with_br(rw, op, r.false_dest, r.false_dest_operands.clone());
        }
        if unreachable(r.false_dest) {
            return replace_with_br(rw, op, r.true_dest, r.true_dest_operands.clone());
        }
        false
    }
}

/// 各后继里统一的块参数换成传入的值（`SimplifyUniformBlockArguments`）
fn uniform_successors(rw: &mut Rewriter<'_, '_>, op: OpId) -> bool {
    let mut changed = false;
    // 大 switch 的许多分支去同一块，看一次就够
    let mut seen = HashSet::new();
    for s in rw.ssa().op(op).successors().to_vec().into_iter().filter(|&s| seen.insert(s)) {
        changed |= uniform_block_args(rw, s, false);
    }
    changed
}

struct UniformBlockArgumentsCondBr;

impl<'a> Rule<'a> for UniformBlockArgumentsCondBr {
    type Root = cf::CondBr;

    fn rewrite(&self, _: &cf::CondBr, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        uniform_successors(rw, op)
    }
}

// ---- cf.switch ----

struct UniformBlockArgumentsSwitch;

impl<'a> Rule<'a> for UniformBlockArgumentsSwitch {
    type Root = cf::Switch;

    fn rewrite(&self, _: &cf::Switch, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        uniform_successors(rw, op)
    }
}

/// 一个分支：值（`case_values` 里的写法）、后继、操作数
pub(crate) struct Case {
    pub(crate) value: String,
    pub(crate) dest: BlockId,
    pub(crate) operands: Vec<ValueId>,
}

/// `case_values` 里各个值的写法（`dense<42>` 是 `n` 个 42）
fn case_values(ctx: &Context, a: Option<Attr>, n: usize) -> Vec<String> {
    let Some(AttrData::Builtin { body, .. }) = a.map(|x| ctx.attr_data(x)) else { return Vec::new() };
    let inner = ctx.sym_str(*body).trim_start_matches('<').trim_end_matches('>').trim();
    match inner.strip_prefix('[') {
        Some(list) => list.trim_end_matches(']').split(',').map(|v| v.trim().to_string()).collect(),
        None => alloc::vec![inner.to_string(); n],
    }
}

pub(crate) fn cases(ctx: &Context, s: &cf::Switch) -> Vec<Case> {
    let values = case_values(ctx, s.case_values, s.case_destinations.len());
    let sizes = Const::ints_of(ctx, s.case_operand_segments).unwrap_or_default();
    let mut at = 0;
    let mut out = Vec::with_capacity(s.case_destinations.len());
    for (i, (&dest, value)) in s.case_destinations.iter().zip(values).enumerate() {
        let n = sizes.get(i).copied().unwrap_or(0) as usize;
        out.push(Case {
            value,
            dest,
            operands: s.case_operands[at..at + n].to_vec(),
        });
        at += n;
    }
    out
}

/// 分支值截断到 `ty` 位宽后的位模式（不是整数时按 64 位）
pub(crate) fn case_bits(ctx: &Context, value: &str, ty: Ty) -> Option<u128> {
    let v: i128 = match value {
        "true" => 1,
        "false" => 0,
        s => s.parse().ok()?,
    };
    let (w, _) = Shaped::int_width_of(ty, ctx).unwrap_or((64, Signedness::Signless));
    let mask = if w >= 128 { u128::MAX } else { (1u128 << w) - 1 };
    Some(v as u128 & mask)
}

/// 按分支新建 `cf.switch`（分支值沿用原来的写法）
pub(crate) fn make_switch(ssa: &StaticSingleAssignment<'_>, flag: ValueId, default_destination: BlockId, default_operands: Vec<ValueId>, cases: Vec<Case>) -> cf::Switch {
    let ctx = ssa.ctx();
    let flag_ty = ssa.value(flag).ty().clone();
    let case_values = (!cases.is_empty()).then(|| {
        let vs: Vec<&str> = cases.iter().map(|c| c.value.as_str()).collect();
        let body = if vs.iter().all(|v| *v == vs[0]) {
            alloc::format!("<{}>", vs[0])
        } else {
            alloc::format!("<[{}]>", vs.join(", "))
        };
        AttrData::Builtin {
            name: ctx.sym("dense"),
            body: ctx.sym(&body),
            ty: Some(mlirformat::Cursor::fixed_type(ctx, &alloc::format!("vector<{}x{}>", vs.len(), Printer::type_text(ctx, flag_ty)))),
        }
    });
    let sizes: Vec<usize> = cases.iter().map(|c| c.operands.len()).collect();
    let mut s = cf::Switch {
        flag,
        default_operands,
        default_destination,
        case_values: case_values.map(|a| ctx.attr(a)),
        case_operand_segments: ctx.dense_array(32, &sizes),
        ..Default::default()
    };
    for c in cases {
        s.case_destinations.push(c.dest);
        s.case_operands.extend(c.operands);
    }
    s
}

fn replace_with_switch(rw: &mut Rewriter<'_, '_>, root: OpId, s: &cf::Switch) -> bool {
    rw.create(s, root);
    rw.replace(root, &[]);
    true
}

/// 按已知的分支值跳转（MLIR 的 `foldSwitch`）
fn fold_switch(rw: &mut Rewriter<'_, '_>, op: OpId, r: &cf::Switch, bits: Option<u128>) -> bool {
    let ctx = rw.ctx();
    let ty = rw.ssa().value(r.flag).ty();
    match cases(ctx, r).into_iter().find(|c| bits.is_some() && case_bits(ctx, &c.value, ty) == bits) {
        Some(c) => replace_with_br(rw, op, c.dest, c.operands),
        None => replace_with_br(rw, op, r.default_destination, r.default_operands.clone()),
    }
}

/// 只有默认分支：改成无条件跳转
struct SwitchWithOnlyDefault;

impl<'a> Rule<'a> for SwitchWithOnlyDefault {
    type Root = cf::Switch;

    fn rewrite(&self, r: &cf::Switch, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        if !r.case_destinations.is_empty() {
            return false;
        }
        replace_with_br(rw, op, r.default_destination, r.default_operands.clone())
    }
}

/// 去掉与默认分支去向、操作数都相同的分支
struct DropSwitchCasesThatMatchDefault;

impl<'a> Rule<'a> for DropSwitchCasesThatMatchDefault {
    type Root = cf::Switch;

    fn rewrite(&self, r: &cf::Switch, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let all = cases(ctx, r);
        let n = all.len();
        let kept: Vec<Case> = all.into_iter().filter(|c| c.dest != r.default_destination || c.operands != r.default_operands).collect();
        if kept.len() == n {
            return false;
        }
        let s = make_switch(rw.ssa(), r.flag, r.default_destination, r.default_operands.clone(), kept);
        replace_with_switch(rw, op, &s)
    }
}

/// 分支值是常量：改成跳到对应分支
struct ConstSwitchValue;

impl<'a> Rule<'a> for ConstSwitchValue {
    type Root = cf::Switch;

    fn rewrite(&self, r: &cf::Switch, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let Some(v) = rw.behaviors().fold().scalar_int_of(rw.ctx(), rw.ssa(), r.flag) else { return false };
        fold_switch(rw, op, r, Some(v.unsigned()))
    }
}

/// 越过只有跳转的后继
struct PassThroughSwitch;

impl<'a> Rule<'a> for PassThroughSwitch {
    type Root = cf::Switch;

    fn rewrite(&self, r: &cf::Switch, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let ssa = rw.ssa();
        let mut changed = false;
        let mut new_cases = Vec::new();
        for mut c in cases(ctx, r) {
            if let Some((d, ops)) = collapse(ssa, c.dest, &c.operands) {
                (c.dest, c.operands) = (d, ops);
                changed = true;
            }
            new_cases.push(c);
        }
        let (default, default_ops) = match collapse(ssa, r.default_destination, &r.default_operands) {
            Some(x) => {
                changed = true;
                x
            }
            None => (r.default_destination, r.default_operands.clone()),
        };
        if !changed {
            return false;
        }
        let mut s = make_switch(ssa, r.flag, default, default_ops, new_cases);
        s.case_values = r.case_values.clone();
        replace_with_switch(rw, op, &s)
    }
}

/// 唯一前驱的 `cf.switch` 按同一个值的某个分支（非默认）跳到这里：值已知，改成无条件跳转
struct SwitchFromSwitchOnSameCondition;

impl<'a> Rule<'a> for SwitchFromSwitchOnSameCondition {
    type Root = cf::Switch;

    fn rewrite(&self, r: &cf::Switch, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let ssa = rw.ssa();
        let Some(current) = ssa.op(op).parent_block() else { return false };
        let Some(pred) = single_pred(ssa, current) else { return false };
        let Some(p) = ssa.block(pred).last_op().and_then(|t| ssa.op(t).get::<cf::Switch>()) else { return false };
        if p.flag != r.flag || p.default_destination == current {
            return false;
        }
        let ty = ssa.value(r.flag).ty();
        match cases(ctx, &p).into_iter().find(|c| c.dest == current) {
            Some(c) => {
                let bits = case_bits(ctx, &c.value, ty);
                fold_switch(rw, op, r, bits)
            }
            None => replace_with_br(rw, op, r.default_destination, r.default_operands.clone()),
        }
    }
}

/// 唯一前驱的 `cf.switch` 按同一个值的默认分支跳到这里：去掉前驱里已由别的分支接走的值
struct SwitchFromDefaultSwitchOnSameCondition;

impl<'a> Rule<'a> for SwitchFromDefaultSwitchOnSameCondition {
    type Root = cf::Switch;

    fn rewrite(&self, r: &cf::Switch, op: OpId, rw: &mut Rewriter<'_, 'a>) -> bool {
        let ctx = rw.ctx();
        let ssa = rw.ssa();
        let Some(current) = ssa.op(op).parent_block() else { return false };
        let Some(pred) = single_pred(ssa, current) else { return false };
        let Some(p) = ssa.block(pred).last_op().and_then(|t| ssa.op(t).get::<cf::Switch>()) else { return false };
        if p.flag != r.flag || p.default_destination != current {
            return false;
        }
        let ty = ssa.value(r.flag).ty();
        let remove: HashSet<Option<u128>> = cases(ctx, &p).iter().filter(|c| c.dest != current).map(|c| case_bits(ctx, &c.value, ty)).collect();
        let all = cases(ctx, r);
        let n = all.len();
        let kept: Vec<Case> = all.into_iter().filter(|c| !remove.contains(&case_bits(ctx, &c.value, ty))).collect();
        if kept.len() == n {
            return false;
        }
        let s = make_switch(ssa, r.flag, r.default_destination, r.default_operands.clone(), kept);
        replace_with_switch(rw, op, &s)
    }
}
