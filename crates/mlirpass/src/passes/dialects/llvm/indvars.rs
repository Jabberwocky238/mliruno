//! `IndVarSimplify`：用归纳变量和支配条件算出的取值范围折掉比较（LLVM `IndVarSimplify` 的 eliminateIVComparisons，
//! 加上 CVP / ConstraintElimination 里按支配条件收窄的部分；mliruno 专有，`llvm-indvars`）。
//!
//! - 范围：无符号区间 `[lo, hi]`（宽度 ≤ 64 的整数）。来源：
//!   - 常量；`zext`、`add` / `sub` 常量（不回绕时）、`and` 常量、`urem` / `udiv` / `lshr` 常量、`select`；
//!   - 归纳变量：循环头的块参数，进入值的范围已知，每条回边上传 `iv + C`（`C` 同号），且算 `iv + C` 的块里
//!     支配条件保证不回绕时，范围是进入值到回边上能到的最远处；递增时回边本身的条件（旋转后的循环 `iv + 1 != K`、
//!     `iv + C < K`，或 `iv < K`）也能给出上界；
//!   - 累加器：回边上传的值比 `acc` 最多大 `G`（经过加非负量、块参数、内层循环，见 `growth`），同一循环头里有步长
//!     已知、不回绕的计数变量定出循环头最多执行 `T` 次，且 `进入值上界 + T · G` 不回绕时，范围是
//!     `[进入值下界, 进入值上界 + (T - 1) · G]`；
//!   - 支配条件：块的支配链上，某块只有一个前驱、由 `cond_br (icmp ..)` 的一边进来时，这条 `icmp` 在它支配的块里成立。
//! - 线性函数测试替换：指针归纳变量的 `icmp eq / ne p, p0 + N` 出口换成同步的整数计数器比较（见 `lftr`），
//!   切片迭代器 + `enumerate` 的下标因此有上界。
//! - 每个整数 `icmp`：两边在它所在的块里的范围能定出结果就换成常量（数组边界检查、溢出检查），之后由 instcombine 删分支；
//!   `x + y` 与 `x` 比（无符号加法溢出检查）时，两边范围说明加法不回绕就按 `x + y ≥ x` 定。

use crate::consts::CtxBuild;
use alloc::vec::Vec;

use functable::Executor;
use mlircontext::{AttrData, OpId, RegionId, Traits, ValueId, Ty};
use mlirformat::ApInt;
use mlirformat::ConstQuery;
use mlirformat::dialects::llvm::{self, ICmpPredicate};
use mlircontext::{At, StaticSingleAssignment};

use crate::analysis::InductionRanges;
use crate::passes::conversions::Build;

use crate::analysis::{edge_operands, loops, offset_from, pointer_exit, ptr_offset, Cfg};
use crate::passes::manager::{isolated_children, run_each};
use crate::{BranchTable, Pass, PassCx, PassError};

/// 归纳变量范围折比较
pub struct IndVarSimplify {
    branches: BranchTable,
    /// 只合并归纳变量（[`IndVarSimplify::merge_only`]）
    merge_only: bool,
}

impl Default for IndVarSimplify {
    fn default() -> Self {
        Self::new()
    }
}

impl IndVarSimplify {
    pub fn new() -> Self {
        Self { branches: BranchTable::upstream(), merge_only: false }
    }

    /// 只合并同步步进的归纳变量（不做 LFTR、不按范围折比较）：放在 loop-rotate 之后——旋转给头里算出、体里用到的值
    /// 添块参数，同一个计数又成了几个参数（i、i + 1、i + d）
    pub fn merge_only(mut self) -> Self {
        self.merge_only = true;
        self
    }
}

impl<E: Executor + Sync> Pass<E> for IndVarSimplify {
    fn name(&self) -> &str {
        "llvm-indvars"
    }

    fn per_function(&self) -> bool {
        true
    }

    fn run(&self, (exec, cx): (&E, PassCx<'_>), ssa: &mut StaticSingleAssignment<'_>, op: OpId) -> Result<(), PassError> {
        let ctx = cx.ctx();
        if !ctx.has_trait(ssa.op(op).data(), Traits::IS_ISOLATED_FROM_ABOVE) || ssa.op(op).is::<mlirformat::dialects::builtin::ModuleOp>() {
            let children = isolated_children(ctx, ssa, op);
            return run_each((exec, cx), self, ssa, children);
        }
        for r in ssa.op(op).regions().to_vec() {
            // 同步步进的归纳变量合并成一个：改一处就重算 CFG
            for _ in 0..16 {
                if !self.merge_ivs(cx, ssa, r) {
                    break;
                }
            }
            if self.merge_only {
                continue;
            }
            // 出口改成比整数计数器（LFTR）：改一处就重算 CFG，次数有上限
            for _ in 0..16 {
                if !self.lftr(cx, ssa, r) {
                    break;
                }
            }
            let Some(cfg) = Cfg::new(ssa, r) else { continue };
            let decided = InductionRanges::new(ssa, &cfg, r, &self.branches).decide(ctx);
            for (o, k) in decided {
                let res = ssa.op(o).results()[0];
                let ty = ssa.value(res).ty();
                let c = Build::new(ssa, cx.dialects()).value(&llvm::ConstantOp { value: ctx.attr(AttrData::Bool(k)), res: ty, ..Default::default() }, At::Before(o));
                ssa.value_mut(res).replace_all_uses(c);
                ssa.op_mut(o).erase();
            }
        }
        Ok(())
    }
}

impl IndVarSimplify {
    /// 同步步进的整数归纳变量合并（同 LLVM IndVarSimplify 删冗余的归纳变量）：同一循环头的块参数 a、b，回边上各传自己加同一个
    /// 常数 C、进入值都是常量（相差 d）或是同一个值（d = 0）时，b 恒等于 a + d（模 2^w 精确，回绕也成立）：b 的用处换成
    /// a + d，之后 b 没人用、由区域化简删掉。bench 的 input()（Range 的下标与 Vec 的写入位置每圈都加 1）：每圈少一次 add、一个寄存器
    fn merge_ivs(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, r: RegionId) -> bool {
        let ctx = cx.ctx();
        let Some(cfg) = Cfg::new(ssa, r) else { return false };
        for l in loops(&cfg) {
            let [latch] = l.latches[..] else { continue };
            let Some(entering) = l.entering(&cfg) else { continue };
            let (hb, lb, pb) = (cfg.blocks[l.header], cfg.blocks[latch], cfg.blocks[entering]);
            let Some((_, _, init)) = edge_operands(ssa, &self.branches, pb, hb) else { continue };
            let Some((_, _, next)) = edge_operands(ssa, &self.branches, lb, hb) else { continue };
            let args = ssa.block(hb).args().to_vec();
            if init.len() != args.len() || next.len() != args.len() {
                continue;
            }
            // 滞后的形状（旋转之后）：b 回边上传 a + K（a 是另一个每圈加 C 的参数的旧值）、进入值 init_b = init_a + (K - C)：
            // b 恒等于 a + (K - C)。进入值按"同一个基值加常数"比
            let split = |v: ValueId| -> (Option<ValueId>, u64) {
                if let Some(c) = ssa.const_u64(v) {
                    return (None, c);
                }
                if let Some(a) = ssa.value(v).defining::<llvm::AddOp>() {
                    if let Some(c) = ssa.const_u64(a.rhs) {
                        return (Some(a.lhs), c);
                    }
                    if let Some(c) = ssa.const_u64(a.lhs) {
                        return (Some(a.rhs), c);
                    }
                }
                (Some(v), 0)
            };
            let affine: Vec<Option<u64>> = (0..args.len()).map(|j| offset_from(ssa, next[j], args[j]).filter(|&c| c != 0)).collect();
            for i in 0..args.len() {
                let Some(c) = affine[i] else { continue };
                let Some(w) = ctx.scalar_int_width(ssa.value(args[i]).ty()).filter(|&w| w <= 64) else { continue };
                for j in 0..args.len() {
                    if j == i || affine[j].is_some() || ctx.scalar_int_width(ssa.value(args[j]).ty()) != Some(w) {
                        continue;
                    }
                    let Some(k) = offset_from(ssa, next[j], args[i]) else { continue };
                    let d = ApInt::low_bits(k.wrapping_sub(c), w);
                    let (bi, oi) = split(init[i]);
                    let (bj, oj) = split(init[j]);
                    if bi != bj || ApInt::low_bits(oj.wrapping_sub(oi), w) != d {
                        continue;
                    }
                    let b = args[j];
                    if !ssa.value(b).has_uses() {
                        continue;
                    }
                    let ty_id = ssa.value(b).ty();
                    let ty = ssa.value(b).ty().clone();
                    let at = ssa.block(hb).first_op().map_or(At::End(hb), At::Before);
                    let repl = if d == 0 {
                        args[i]
                    } else {
                        let mut bld = Build::new(ssa, cx.dialects());
                        let dc = bld.value(&llvm::ConstantOp { value: ctx.attr(AttrData::int((d as i64) as i128, Some(ty.clone()))), res: ty_id, ..Default::default() }, at);
                        bld.value(&llvm::AddOp { lhs: args[i], rhs: dc, res: ty_id, ..Default::default() }, at)
                    };
                    // repl 只用到 a，不用 b：b 的用处全部换掉
                    ssa.value_mut(b).replace_all_uses(repl);
                    return true;
                }
            }
            // 指针版的滞后形状：a 每圈前进 c 字节，b 回边上传 a + K 字节、进入值 init_b = init_a + (K - c)：b 恒等于 gep a[K - c]
            // （core::slice::sort 的 partition：gap 指针总是落后 lst 一个元素，单独占一个寄存器、回边上还要一次复制）。
            let is_ptr = |v: ValueId| crate::layout::is_llvm_ptr(ctx, ssa.value(v).ty());
            let pstep: Vec<Option<i64>> = (0..args.len()).map(|j| if is_ptr(args[j]) { ptr_offset(ssa, next[j], args[j]).filter(|&c| c != 0) } else { None }).collect();
            for i in 0..args.len() {
                let Some(c) = pstep[i] else { continue };
                for j in 0..args.len() {
                    if j == i || pstep[j].is_some() || !is_ptr(args[j]) || !ssa.value(args[j]).has_uses() {
                        continue;
                    }
                    let Some(k) = ptr_offset(ssa, next[j], args[i]) else { continue };
                    let Some(d) = k.checked_sub(c) else { continue };
                    // 进入值可能是只有一个前驱的块（前置块）的块参数：追到那条边上传进来的值
                    let resolve = |mut v: ValueId| {
                        for _ in 0..4 {
                            let mlircontext::Def::Arg(blk, n) = ssa.value(v).def() else { break };
                            let [pu] = ssa.block(blk).preds() else { break };
                            let Some(pb) = ssa.op(pu.op).parent_block() else { break };
                            let Some((_, _, ins)) = edge_operands(ssa, &self.branches, pb, blk) else { break };
                            let Some(&w) = ins.get(n as usize) else { break };
                            v = w;
                        }
                        v
                    };
                    let (ii, ij) = (resolve(init[i]), resolve(init[j]));
                    // 两个进入值各自沿常量下标的 gep 追到根，根相同时比偏移（gap = base + 8、lst = base + 16）
                    let root = |mut v: ValueId| {
                        let mut off = 0i64;
                        for _ in 0..8 {
                            let Some(g) = ssa.value(v).defining::<llvm::GEPOp>() else { break };
                            let Some(o) = ptr_offset(ssa, v, g.base) else { break };
                            off = off.wrapping_add(o);
                            v = g.base;
                        }
                        (v, off)
                    };
                    let ((ri, oi), (rj, oj)) = (root(ii), root(ij));
                    let init_ok = ri == rj && oj.wrapping_sub(oi) == d;
                    if !init_ok || i32::try_from(d).is_err() {
                        continue;
                    }
                    let b = args[j];
                    let ty = ssa.value(b).ty();
                    let at = ssa.block(hb).first_op().map_or(At::End(hb), At::Before);
                    let repl = if d == 0 {
                        args[i]
                    } else {
                        let g = llvm::GEPOp {
                            base: args[i],
                            dynamic_indices: alloc::vec::Vec::new(),
                            raw_constant_indices: ctx.dense_array(32, &[d]),
                            elem_type: ctx.attr(AttrData::Type(Ty::I8)),
                            res: ty,
                            ..Default::default()
                        };
                        Build::new(ssa, cx.dialects()).value(&g, at)
                    };
                    ssa.value_mut(b).replace_all_uses(repl);
                    return true;
                }
            }
            // （下标，宽度，步长）
            let ivs: Vec<(usize, u32, u64)> = (0..args.len())
                .filter_map(|j| {
                    let w = ctx.scalar_int_width(ssa.value(args[j]).ty()).filter(|&w| w <= 64)?;
                    let st = offset_from(ssa, next[j], args[j]).filter(|&c| c != 0)?;
                    Some((j, w, ApInt::low_bits(st, w)))
                })
                .collect();
            for (x, &(i, wi, si)) in ivs.iter().enumerate() {
                for &(j, wj, sj) in &ivs[x + 1..] {
                    if wi != wj || si != sj || !ssa.value(args[j]).has_uses() {
                        continue;
                    }
                    // b 的用处（除了它自己回边上的 b + C）换成 a + d
                    let (a, b) = (args[i], args[j]);
                    let nb = ssa.value(next[j]).defining_op();
                    let uses: Vec<mlircontext::Use> = ssa.value(b).uses().iter().filter(|u| Some(u.op) != nb).copied().collect();
                    if uses.is_empty() {
                        continue;
                    }
                    // 相差 d：都是常量时直接算；否则在入口块的跳转前算一次 init_b - init_a（两个进入值都是这条跳转的实参，在那里可用）
                    enum D {
                        Const(u64),
                        Value(ValueId),
                    }
                    let d = if init[i] == init[j] {
                        D::Const(0)
                    } else if let (Some(a), Some(b)) = (ssa.const_u64(init[i]), ssa.const_u64(init[j])) {
                        D::Const(ApInt::low_bits(b.wrapping_sub(a), wi))
                    } else {
                        let Some(pt) = ssa.block(pb).last_op() else { continue };
                        let ty = ssa.value(args[j]).ty();
                        D::Value(Build::new(ssa, cx.dialects()).value(&llvm::SubOp { lhs: init[j], rhs: init[i], res: ty, ..Default::default() }, At::Before(pt)))
                    };
                    let ty_id = ssa.value(b).ty();
                    let ty = ssa.value(b).ty().clone();
                    let at = ssa.block(hb).first_op().map_or(At::End(hb), At::Before);
                    let repl = match d {
                        D::Const(0) => a,
                        D::Const(d) => {
                            let mut bld = Build::new(ssa, cx.dialects());
                            let dc = bld.value(&llvm::ConstantOp { value: ctx.attr(AttrData::int((d as i64) as i128, Some(ty.clone()))), res: ty_id, ..Default::default() }, at);
                            bld.value(&llvm::AddOp { lhs: a, rhs: dc, res: ty_id, ..Default::default() }, at)
                        }
                        D::Value(dv) => {
                            Build::new(ssa, cx.dialects()).value(&llvm::AddOp { lhs: a, rhs: dv, res: ty_id, ..Default::default() }, at)
                        }
                    };
                    for u in uses {
                        ssa.op_mut(u.op).set_operand(u.index as usize, repl);
                    }
                    return true;
                }
            }
        }
        false
    }

    /// 线性函数测试替换（LLVM `linearFunctionTestReplace` 的一种）：循环头里指针归纳变量 p（每圈 `+ s` 字节）以
    /// `icmp eq / ne p, p0 + N`（N 是 s 的正整数倍）出循环，同一循环头另有从常量 c0 起每圈加 1 的整数计数器 i 时，
    /// 出口条件换成 `icmp uge / ult i, c0 + N / s`。两者同步，i 不超过 `c0 + N / s`，所以等价；之后约束消除与本 pass 的
    /// 范围分析能从出口分支的另一侧得到 `i < c0 + N / s`（切片迭代器 `chunks_exact` + `enumerate` 里的下标越界检查）。
    /// 改了返回真（CFG 要重算）
    fn lftr(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, r: RegionId) -> bool {
        let ctx = cx.ctx();
        let Some(cfg) = Cfg::new(ssa, r) else { return false };
        for l in loops(&cfg) {
            let [latch] = l.latches[..] else { continue };
            let Some(entering) = l.entering(&cfg) else { continue };
            let (hb, lb, pb) = (cfg.blocks[l.header], cfg.blocks[latch], cfg.blocks[entering]);
            let Some((_, _, init)) = edge_operands(ssa, &self.branches, pb, hb) else { continue };
            let Some((_, _, next)) = edge_operands(ssa, &self.branches, lb, hb) else { continue };
            let args = ssa.block(hb).args().to_vec();
            if init.len() != args.len() || next.len() != args.len() {
                continue;
            }
            for &e in &l.body {
                if !cfg.dominates(e, latch) {
                    continue;
                }
                let Some(term) = ssa.block(cfg.blocks[e]).last_op() else { continue };
                let Some(br) = ssa.op(term).get::<llvm::CondBrOp>() else { continue };
                let in_t = cfg.index(br.true_dest).is_some_and(|t| l.contains(t));
                let in_f = cfg.index(br.false_dest).is_some_and(|f| l.contains(f));
                if in_t == in_f {
                    continue;
                }
                let Some(cmp) = ssa.value(br.condition).defining::<llvm::ICmpOp>() else { continue };
                let Some((j, step, n)) = pointer_exit(ssa, &cmp, &args, &init, &next) else { continue };
                let trip = n / step;
                // 整数计数器：常量初值、每圈加 1、终值放得下
                let counter = args.iter().enumerate().find_map(|(k, &a)| {
                    if k == j {
                        return None;
                    }
                    let w = ctx.scalar_int_width(ssa.value(a).ty())?;
                    let c0 = ssa.const_u64(init[k])?;
                    (offset_from(ssa, next[k], a) == Some(1)).then_some(())?;
                    let end = c0.checked_add(trip)?;
                    (end <= ApInt::low_bits(u64::MAX, w)).then_some((a, end))
                });
                let Some((i, end)) = counter else { continue };
                let ty_id = ssa.value(i).ty();
                let ty = ssa.value(i).ty().clone();
                let pred = if cmp.predicate == ICmpPredicate::Eq { ICmpPredicate::Uge } else { ICmpPredicate::Ult };
                let mut b = Build::new(ssa, cx.dialects());
                let k = b.value(&llvm::ConstantOp { value: ctx.attr(AttrData::int(end as i128, Some(ty.clone()))), res: ty_id, ..Default::default() }, At::Before(term));
                let h_res = mlircontext::Ty::I1;
                let new = b.value(&llvm::ICmpOp { lhs: i, rhs: k, predicate: pred, res: h_res, ..Default::default() }, At::Before(term));
                let old = br.condition;
                ssa.value_mut(old).replace_uses_if(new, |u| u.op == term);
                return true;
            }
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use mlircontext::Context;
    use mlirformat::{dialect, Dialects};

    use super::*;
    use crate::{InstCombine, PassManager};

    fn run(src: &str) -> String {
        let mut ds = Dialects::new();
        ds.add(dialect!(Builtin));
        ds.add(dialect!(Llvm));
        let mut ctx = Context::new();
        ds.declare(&mut ctx);
        let mut cfg = ds.parse((&crate::test_exec(), &ctx), src).unwrap();
        let mut ssa = StaticSingleAssignment::new(&mut cfg);
        PassManager::new().add(IndVarSimplify::new()).add(InstCombine::new()).run((&crate::test_exec(), PassCx::new(&ctx, &ds)), &mut ssa).unwrap();
        ds.print((&crate::test_exec(), &ctx), &ssa, false)
    }

    /// 旋转之后的滞后形状：j 回边上传 i 的旧值（初值 0），i 从 1 起每圈加 1：j 恒等于 i - 1
    #[test]
    fn merge_lagging_iv() {
        let got = run(r#"llvm.func @g(i64)
llvm.func @f(%n: i64) {
  %c0 = llvm.mlir.constant(0 : i64) : i64
  %c1 = llvm.mlir.constant(1 : i64) : i64
  llvm.br ^bb1(%c0, %c1 : i64, i64)
^bb1(%j: i64, %i: i64):
  llvm.call @g(%j) : (i64) -> ()
  %i1 = llvm.add %i, %c1 : i64
  %lt = llvm.icmp "ult" %i, %n : i64
  llvm.cond_br %lt, ^bb1(%i, %i1 : i64, i64), ^bb2
^bb2:
  llvm.return
}
"#);
        assert!(got.contains("llvm.call @g(%") && !got.contains("llvm.call @g(%arg"), "{got}");
        assert!(got.contains("constant(-1 : i64)"), "j 换成 i - 1：{got}");
    }

    /// 写入位置 k 从运行时的 len 起、下标 i 从 1 起，每圈都加 1：k = i + (len - 1)，入口算一次差
    #[test]
    fn merge_lockstep_ivs_runtime_init() {
        let got = run(r#"llvm.func @g(i64, i64)
llvm.func @f(%n: i64, %len: i64) {
  %c1 = llvm.mlir.constant(1 : i64) : i64
  llvm.br ^bb1(%c1, %len : i64, i64)
^bb1(%i: i64, %k: i64):
  %lt = llvm.icmp "ult" %i, %n : i64
  llvm.cond_br %lt, ^bb2, ^bb3
^bb2:
  llvm.call @g(%i, %k) : (i64, i64) -> ()
  %i1 = llvm.add %i, %c1 : i64
  %k1 = llvm.add %k, %c1 : i64
  llvm.br ^bb1(%i1, %k1 : i64, i64)
^bb3:
  llvm.return
}
"#);
        // 入口算 len - 1；后面的 instcombine 把 x - C 规范成 x + (-C)（同 LLVM），两种写法都认
        assert!(got.contains("llvm.sub %arg1") || (got.contains("llvm.add %arg1, %") && got.contains("constant(-1 : i64)")), "入口算 len - 1：{got}");
    }

    /// 下标 i 与写入位置 k 都从 0 起每圈加 1：k 换成 i，循环头只剩一个计数参数
    #[test]
    fn merge_lockstep_ivs() {
        let got = run(r#"llvm.func @g(i64, i64)
llvm.func @f(%n: i64) {
  %c0 = llvm.mlir.constant(0 : i64) : i64
  %c1 = llvm.mlir.constant(1 : i64) : i64
  llvm.br ^bb1(%c0, %c0 : i64, i64)
^bb1(%i: i64, %k: i64):
  %lt = llvm.icmp "ult" %i, %n : i64
  llvm.cond_br %lt, ^bb2, ^bb3
^bb2:
  llvm.call @g(%i, %k) : (i64, i64) -> ()
  %i1 = llvm.add %i, %c1 : i64
  %k1 = llvm.add %k, %c1 : i64
  llvm.br ^bb1(%i1, %k1 : i64, i64)
^bb3:
  llvm.return
}
"#);
        assert!(got.lines().any(|l| l.contains("llvm.call @g(%") && { let a: Vec<&str> = l.split(['(', ',', ')']).collect(); a.len() > 2 && a[1].trim() == a[2].trim() }), "两个实参是同一个值：{got}");
    }

    /// i 从 0 到 23：`i < 47`、`46 - i < 47` 两个边界检查都折掉；`i < n` 不知道 n，留下
    #[test]
    fn bounds_checks() {
        let src = r#"llvm.func @f(%p: !llvm.ptr, %n: i64) -> i64 {
  %c0 = llvm.mlir.constant(0 : i64) : i64
  %c1 = llvm.mlir.constant(1 : i64) : i64
  %c23 = llvm.mlir.constant(23 : i64) : i64
  %c46 = llvm.mlir.constant(46 : i64) : i64
  %c47 = llvm.mlir.constant(47 : i64) : i64
  llvm.br ^bb1(%c0 : i64)
^bb1(%i: i64):
  %lt = llvm.icmp "ult" %i, %c23 : i64
  llvm.cond_br %lt, ^bb2, ^bb6
^bb2:
  %j = llvm.sub %c46, %i : i64
  %a = llvm.icmp "ult" %i, %c47 : i64
  llvm.cond_br %a, ^bb3, ^bb5
^bb3:
  %b = llvm.icmp "ult" %j, %c47 : i64
  llvm.cond_br %b, ^bb4, ^bb5
^bb4:
  %q = llvm.icmp "ult" %i, %n : i64
  llvm.cond_br %q, ^bb7, ^bb5
^bb7:
  %g = llvm.getelementptr %p[%j] : (!llvm.ptr, i64) -> !llvm.ptr, i64
  llvm.store %i, %g : i64, !llvm.ptr
  %i2 = llvm.add %i, %c1 : i64
  llvm.br ^bb1(%i2 : i64)
^bb5:
  llvm.return %c0 : i64
^bb6:
  llvm.return %i : i64
}
"#;
        let got = run(src);
        assert_eq!(got.matches("llvm.icmp").count(), 2, "{got}");
        assert!(got.contains(r#"llvm.icmp "ult" %"#) && !got.contains("47"), "{got}");
    }

    /// 旋转后的循环（`i + 1 != 20` 时回到头）里累加 20 个 u32：累加器到不了 2^64，溢出检查折掉；
    /// 次数不知道的同样累加留着检查
    #[test]
    fn rotated_accumulator() {
        let src = r#"llvm.func @f(%p: !llvm.ptr, %n: i64) -> i64 {
  %c0 = llvm.mlir.constant(0 : i64) : i64
  %c1 = llvm.mlir.constant(1 : i64) : i64
  %c20 = llvm.mlir.constant(20 : i64) : i64
  llvm.br ^bb1(%c0, %c0 : i64, i64)
^bb1(%acc: i64, %i: i64):
  %g = llvm.getelementptr %p[%i] : (!llvm.ptr, i64) -> !llvm.ptr, i32
  %x = llvm.load %g : !llvm.ptr -> i32
  %z = llvm.zext %x : i32 to i64
  %s = llvm.add %acc, %z : i64
  %o = llvm.icmp "ult" %s, %acc : i64
  llvm.cond_br %o, ^bb4, ^bb2
^bb2:
  %i2 = llvm.add %i, %c1 : i64
  %e = llvm.icmp "eq" %i2, %c20 : i64
  llvm.cond_br %e, ^bb3(%s : i64), ^bb1(%s, %i2 : i64, i64)
^bb3(%r: i64):
  llvm.br ^bb5(%c0, %c0 : i64, i64)
^bb5(%acc2: i64, %k: i64):
  %g2 = llvm.getelementptr %p[%k] : (!llvm.ptr, i64) -> !llvm.ptr, i32
  %y = llvm.load %g2 : !llvm.ptr -> i32
  %z2 = llvm.zext %y : i32 to i64
  %s2 = llvm.add %acc2, %z2 : i64
  %o2 = llvm.icmp "ult" %s2, %acc2 : i64
  llvm.cond_br %o2, ^bb4, ^bb6
^bb6:
  %k2 = llvm.add %k, %c1 : i64
  %e2 = llvm.icmp "eq" %k2, %n : i64
  llvm.cond_br %e2, ^bb7, ^bb5(%s2, %k2 : i64, i64)
^bb7:
  %t = llvm.add %r, %s2 : i64
  llvm.return %t : i64
^bb4:
  llvm.return %c0 : i64
}
"#;
        let got = run(src);
        assert_eq!(got.matches(r#"llvm.icmp "ult""#).count(), 1, "{got}");
        assert_eq!(got.matches(r#"llvm.icmp "eq""#).count(), 2, "{got}");
    }

    /// 嵌套：外层 4 圈、内层 8 圈，每次加一个 u8，内外两层的累加都到不了 2^64，溢出检查折掉
    #[test]
    fn nested_accumulator() {
        let src = r#"llvm.func @f(%p: !llvm.ptr) -> i64 {
  %c0 = llvm.mlir.constant(0 : i64) : i64
  %c1 = llvm.mlir.constant(1 : i64) : i64
  %c4 = llvm.mlir.constant(4 : i64) : i64
  %c8 = llvm.mlir.constant(8 : i64) : i64
  llvm.br ^bb1(%c0, %c0 : i64, i64)
^bb1(%acc: i64, %i: i64):
  llvm.br ^bb2(%acc, %c0 : i64, i64)
^bb2(%a2: i64, %k: i64):
  %g = llvm.getelementptr %p[%k] : (!llvm.ptr, i64) -> !llvm.ptr, i8
  %x = llvm.load %g : !llvm.ptr -> i8
  %z = llvm.zext %x : i8 to i64
  %s = llvm.add %a2, %z : i64
  %o = llvm.icmp "ult" %s, %a2 : i64
  llvm.cond_br %o, ^bb9, ^bb3
^bb3:
  %k2 = llvm.add %k, %c1 : i64
  %e = llvm.icmp "eq" %k2, %c8 : i64
  llvm.cond_br %e, ^bb4(%s : i64), ^bb2(%s, %k2 : i64, i64)
^bb4(%r: i64):
  %i2 = llvm.add %i, %c1 : i64
  %e2 = llvm.icmp "eq" %i2, %c4 : i64
  llvm.cond_br %e2, ^bb5, ^bb1(%r, %i2 : i64, i64)
^bb5:
  llvm.return %r : i64
^bb9:
  llvm.return %c0 : i64
}
"#;
        let got = run(src);
        assert!(!got.contains(r#"llvm.icmp "ult""#), "{got}");
    }

    /// 递减的归纳变量：i 从 10 往下到 1，`i - 1 < 10` 折掉；初值未知时不折
    #[test]
    fn decreasing() {
        let src = r#"llvm.func @f(%p: !llvm.ptr, %m: i64) {
  %c0 = llvm.mlir.constant(0 : i64) : i64
  %c10 = llvm.mlir.constant(10 : i64) : i64
  %cm1 = llvm.mlir.constant(-1 : i64) : i64
  llvm.br ^bb1(%c10, %m : i64, i64)
^bb1(%i: i64, %k: i64):
  %z = llvm.icmp "eq" %i, %c0 : i64
  llvm.cond_br %z, ^bb4, ^bb2
^bb2:
  %d = llvm.add %i, %cm1 : i64
  %a = llvm.icmp "ult" %d, %c10 : i64
  %b = llvm.icmp "ult" %k, %c10 : i64
  %ab = llvm.and %a, %b : i1
  llvm.cond_br %ab, ^bb3, ^bb4
^bb3:
  %k2 = llvm.add %k, %cm1 : i64
  llvm.br ^bb1(%d, %k2 : i64, i64)
^bb4:
  llvm.return
}
"#;
        let got = run(src);
        assert_eq!(got.matches("llvm.icmp").count(), 2, "{got}");
    }

    /// LFTR：指针归纳变量 `p == p0 + 64`（每圈 + 4）出口换成计数器 `i >= 16`；循环体里 `4i + 3 < 64` 之后可由约束消除证出
    #[test]
    fn pointer_exit_to_counter() {
        let src = r#"llvm.func @f(%p0: !llvm.ptr) -> i64 {
  %c0 = llvm.mlir.constant(0 : i64) : i64
  %c1 = llvm.mlir.constant(1 : i64) : i64
  %end = llvm.getelementptr %p0[64] : (!llvm.ptr) -> !llvm.ptr, i8
  llvm.br ^bb1(%p0, %c0 : !llvm.ptr, i64)
^bb1(%p: !llvm.ptr, %i: i64):
  %e = llvm.icmp "eq" %p, %end : !llvm.ptr
  llvm.cond_br %e, ^bb3, ^bb2
^bb2:
  %pn = llvm.getelementptr %p[4] : (!llvm.ptr) -> !llvm.ptr, i8
  %in = llvm.add %i, %c1 : i64
  llvm.br ^bb1(%pn, %in : !llvm.ptr, i64)
^bb3:
  llvm.return %i : i64
}
"#;
        let out = run(src);
        assert!(out.contains("icmp \"uge\"") && out.contains("16 : i64"), "{out}");
    }
}
