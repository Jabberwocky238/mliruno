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

use alloc::collections::BTreeMap;
use alloc::vec::Vec;

use mlircontext::{ApInt, Attribute, BlockId, IdMap, IdSet, OpId, RegionId, Traits, ValueId};
use mlirformat::ConstQuery;
use mlirformat::dialects::llvm::{self, ICmpPredicate};
use mlirformat::{At, Def, Exec, SsaCfg};

use super::super::super::conversions::Build;

use super::loops::{block_in, edge_operands, loops, offset_from, pointer_exit, ptr_offset, Cfg};
use crate::passes::manager::{isolated_children, run_each};
use crate::{BranchTable, Pass, PassCx, PassError};

/// 归纳变量范围折比较
pub struct IndVarSimplify {
    branches: BranchTable,
    /// 只合并归纳变量（[`IndVarSimplify::merge_only`]）
    merge_only: bool,
    /// 试验开关 MLIRUNO_EXP_PTRLAG（指针的滞后归纳变量），建 pass 时读一次
    ptrlag: bool,
}

impl Default for IndVarSimplify {
    fn default() -> Self {
        Self::new()
    }
}

impl IndVarSimplify {
    pub fn new() -> Self {
        Self { branches: BranchTable::upstream(), merge_only: false, ptrlag: std::env::var_os("MLIRUNO_EXP_PTRLAG").is_some() }
    }

    /// 只合并同步步进的归纳变量（不做 LFTR、不按范围折比较）：放在 loop-rotate 之后——旋转给头里算出、体里用到的值
    /// 添块参数，同一个计数又成了几个参数（i、i + 1、i + d）
    pub fn merge_only(mut self) -> Self {
        self.merge_only = true;
        self
    }
}

impl Pass for IndVarSimplify {
    fn name(&self) -> &str {
        "llvm-indvars"
    }

    fn per_function(&self) -> bool {
        true
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, op: OpId, exec: &dyn Exec) -> Result<(), PassError> {
        let ctx = cx.ctx();
        if !ctx.has_trait(ssa.op(op).data(), Traits::IS_ISOLATED_FROM_ABOVE) || ssa.op(op).is::<mlirformat::dialects::builtin::ModuleOp>() {
            let children = isolated_children(ctx, ssa, op);
            return run_each(self, cx, ssa, children, exec);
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
            let decided = Ranges::new(ssa, &cfg, r, &self.branches).decide();
            for (o, k) in decided {
                let res = ssa.op(o).results()[0];
                let ty = mlircontext::IntoStatic::into_static(ssa.value(res).ty().clone());
                let c = Build::new(ssa, cx.dialects()).value(&llvm::ConstantOp { value: Attribute::Bool(k), res: ty, ..Default::default() }, At::Before(o));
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
    fn merge_ivs(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'_>, r: RegionId) -> bool {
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
                let Some(w) = ssa.value(args[i]).ty().scalar_int_width().filter(|&w| w <= 64) else { continue };
                for j in 0..args.len() {
                    if j == i || affine[j].is_some() || ssa.value(args[j]).ty().scalar_int_width() != Some(w) {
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
                    let ty = mlircontext::IntoStatic::into_static(ssa.value(b).ty().clone());
                    let at = ssa.block(hb).first_op().map_or(At::End(hb), At::Before);
                    let repl = if d == 0 {
                        args[i]
                    } else {
                        let mut bld = Build::new(ssa, cx.dialects());
                        let dc = bld.value(&llvm::ConstantOp { value: Attribute::of_int((d as i64) as i128, ty.clone()), res: ty.clone(), ..Default::default() }, at);
                        bld.value(&llvm::AddOp { lhs: args[i], rhs: dc, res: ty, ..Default::default() }, at)
                    };
                    // repl 只用到 a，不用 b：b 的用处全部换掉
                    ssa.value_mut(b).replace_all_uses(repl);
                    return true;
                }
            }
            // 指针版的滞后形状：a 每圈前进 c 字节，b 回边上传 a + K 字节、进入值 init_b = init_a + (K - c)：b 恒等于 gep a[K - c]
            // （core::slice::sort 的 partition：gap 指针总是落后 lst 一个元素，单独占一个寄存器、回边上还要一次复制）。
            // 试验中：开关 MLIRUNO_EXP_PTRLAG
            if self.ptrlag {
                let is_ptr = |v: ValueId| crate::alias::is_llvm_ptr(ssa.value(v).ty());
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
                                let mlirformat::Def::Arg(blk, n) = ssa.value(v).def() else { break };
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
                        let ty = mlircontext::IntoStatic::into_static(ssa.value(b).ty().clone());
                        let at = ssa.block(hb).first_op().map_or(At::End(hb), At::Before);
                        let repl = if d == 0 {
                            args[i]
                        } else {
                            let g = llvm::GEPOp {
                                base: args[i],
                                dynamic_indices: alloc::vec::Vec::new(),
                                raw_constant_indices: Attribute::dense_array(32, &[d]),
                                elem_type: Attribute::Type(mlircontext::Type::int(8)),
                                res: ty,
                                ..Default::default()
                            };
                            Build::new(ssa, cx.dialects()).value(&g, at)
                        };
                        ssa.value_mut(b).replace_all_uses(repl);
                        return true;
                    }
                }
            }
            // （下标，宽度，步长）
            let ivs: Vec<(usize, u32, u64)> = (0..args.len())
                .filter_map(|j| {
                    let w = ssa.value(args[j]).ty().scalar_int_width().filter(|&w| w <= 64)?;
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
                    let uses: Vec<mlirformat::Use> = ssa.value(b).uses().iter().filter(|u| Some(u.op) != nb).copied().collect();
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
                        let ty = mlircontext::IntoStatic::into_static(ssa.value(args[j]).ty().clone());
                        D::Value(Build::new(ssa, cx.dialects()).value(&llvm::SubOp { lhs: init[j], rhs: init[i], res: ty, ..Default::default() }, At::Before(pt)))
                    };
                    let ty = mlircontext::IntoStatic::into_static(ssa.value(b).ty().clone());
                    let at = ssa.block(hb).first_op().map_or(At::End(hb), At::Before);
                    let repl = match d {
                        D::Const(0) => a,
                        D::Const(d) => {
                            let mut bld = Build::new(ssa, cx.dialects());
                            let dc = bld.value(&llvm::ConstantOp { value: Attribute::of_int((d as i64) as i128, ty.clone()), res: ty.clone(), ..Default::default() }, at);
                            bld.value(&llvm::AddOp { lhs: a, rhs: dc, res: ty, ..Default::default() }, at)
                        }
                        D::Value(dv) => Build::new(ssa, cx.dialects()).value(&llvm::AddOp { lhs: a, rhs: dv, res: ty, ..Default::default() }, at),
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
    fn lftr(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'_>, r: RegionId) -> bool {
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
                    let w = ssa.value(a).ty().scalar_int_width()?;
                    let c0 = ssa.const_u64(init[k])?;
                    (offset_from(ssa, next[k], a) == Some(1)).then_some(())?;
                    let end = c0.checked_add(trip)?;
                    (end <= ApInt::low_bits(u64::MAX, w)).then_some((a, end))
                });
                let Some((i, end)) = counter else { continue };
                let ty = mlircontext::IntoStatic::into_static(ssa.value(i).ty().clone());
                let pred = if cmp.predicate == ICmpPredicate::Eq { ICmpPredicate::Uge } else { ICmpPredicate::Ult };
                let mut b = Build::new(ssa, cx.dialects());
                let k = b.value(&llvm::ConstantOp { value: Attribute::of_int(end as i128, ty.clone()), res: ty, ..Default::default() }, At::Before(term));
                let new = b.value(&llvm::ICmpOp { lhs: i, rhs: k, predicate: pred, res: mlircontext::Type::I1, ..Default::default() }, At::Before(term));
                let old = br.condition;
                ssa.value_mut(old).replace_uses_if(new, |u| u.op == term);
                return true;
            }
        }
        false
    }
}

/// 无符号闭区间
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Range {
    lo: u64,
    hi: u64,
}

impl Range {
    fn full(w: u32) -> Self {
        Self { lo: 0, hi: ApInt::low_bits(u64::MAX, w) }
    }

    fn one(k: u64) -> Self {
        Self { lo: k, hi: k }
    }

    /// 交；空（走不到）时为 `None`
    fn meet(self, o: Self) -> Option<Self> {
        let r = Self { lo: self.lo.max(o.lo), hi: self.hi.min(o.hi) };
        (r.lo <= r.hi).then_some(r)
    }

    fn join(self, o: Self) -> Self {
        Self { lo: self.lo.min(o.lo), hi: self.hi.max(o.hi) }
    }

    /// 都不超过有符号最大值（有符号比较等同无符号）
    fn nonneg(self, w: u32) -> bool {
        self.hi <= ApInt::low_bits(u64::MAX, w) >> 1
    }
}

/// 有符号谓词换成无符号的（两边都非负时用）
fn unsigned(p: ICmpPredicate) -> ICmpPredicate {
    match p {
        ICmpPredicate::Slt => ICmpPredicate::Ult,
        ICmpPredicate::Sle => ICmpPredicate::Ule,
        ICmpPredicate::Sgt => ICmpPredicate::Ugt,
        ICmpPredicate::Sge => ICmpPredicate::Uge,
        p => p,
    }
}

/// 两边交换后的谓词
fn swapped(p: ICmpPredicate) -> ICmpPredicate {
    match p {
        ICmpPredicate::Slt => ICmpPredicate::Sgt,
        ICmpPredicate::Sle => ICmpPredicate::Sge,
        ICmpPredicate::Sgt => ICmpPredicate::Slt,
        ICmpPredicate::Sge => ICmpPredicate::Sle,
        ICmpPredicate::Ult => ICmpPredicate::Ugt,
        ICmpPredicate::Ule => ICmpPredicate::Uge,
        ICmpPredicate::Ugt => ICmpPredicate::Ult,
        ICmpPredicate::Uge => ICmpPredicate::Ule,
        p => p,
    }
}

/// 取反后的谓词
fn inverse(p: ICmpPredicate) -> ICmpPredicate {
    match p {
        ICmpPredicate::Eq => ICmpPredicate::Ne,
        ICmpPredicate::Ne => ICmpPredicate::Eq,
        ICmpPredicate::Slt => ICmpPredicate::Sge,
        ICmpPredicate::Sle => ICmpPredicate::Sgt,
        ICmpPredicate::Sgt => ICmpPredicate::Sle,
        ICmpPredicate::Sge => ICmpPredicate::Slt,
        ICmpPredicate::Ult => ICmpPredicate::Uge,
        ICmpPredicate::Ule => ICmpPredicate::Ugt,
        ICmpPredicate::Ugt => ICmpPredicate::Ule,
        ICmpPredicate::Uge => ICmpPredicate::Ult,
    }
}

/// `a p b` 由范围定得出时的结果
fn decide(p: ICmpPredicate, a: Range, b: Range, w: u32) -> Option<bool> {
    let p = if a.nonneg(w) && b.nonneg(w) { unsigned(p) } else { p };
    match p {
        ICmpPredicate::Eq => {
            if a.lo == a.hi && a == b {
                Some(true)
            } else {
                a.meet(b).is_none().then_some(false)
            }
        }
        ICmpPredicate::Ne => decide(ICmpPredicate::Eq, a, b, w).map(|x| !x),
        ICmpPredicate::Ult => {
            if a.hi < b.lo {
                Some(true)
            } else {
                (a.lo >= b.hi).then_some(false)
            }
        }
        ICmpPredicate::Ule => {
            if a.hi <= b.lo {
                Some(true)
            } else {
                (a.lo > b.hi).then_some(false)
            }
        }
        ICmpPredicate::Ugt => decide(ICmpPredicate::Ult, b, a, w),
        ICmpPredicate::Uge => decide(ICmpPredicate::Ule, b, a, w),
        _ => None,
    }
}

/// 递归深度
const DEPTH: u32 = 8;
/// 累加器增长链的深度
const GROWTH_DEPTH: u32 = 6;

struct Ranges<'s, 'a> {
    ssa: &'s SsaCfg<'a>,
    cfg: &'s Cfg,
    region: RegionId,
    branches: &'s BranchTable,
    /// 块序号 → 进它时成立的条件（`icmp` 的结果，真 / 假）：只有一个前驱、由 `cond_br` 的一边进来
    edge: Vec<Option<(ValueId, bool)>>,
    /// 循环头 → （从外面进来的块，回边起点）
    headers: IdMap<BlockId, (usize, Vec<usize>)>,
    /// 归纳变量的范围（算过的）；算着的记在 `busy`
    ivs: IdMap<ValueId, Option<Range>>,
    /// 计数变量（每条回边都加同号常量、已证不回绕）→ 最小步长的绝对值
    steps: IdMap<ValueId, u64>,
    busy: IdSet<ValueId>,
    /// `growth` 正在穿过的内层循环头块参数
    growing: IdSet<ValueId>,
    /// 算过的 `range(v, b, depth)`（不记的话条件链上层层递归是指数级的）
    memo: BTreeMap<(ValueId, usize, u32), Option<Range>>,
}

impl<'s, 'a> Ranges<'s, 'a> {
    fn new(ssa: &'s SsaCfg<'a>, cfg: &'s Cfg, region: RegionId, branches: &'s BranchTable) -> Self {
        let edge = (0..cfg.blocks.len())
            .map(|d| {
                let [p] = cfg.preds[d].as_slice() else { return None };
                let t = ssa.block(cfg.blocks[*p]).last_op()?;
                let br = ssa.op(t).get::<llvm::CondBrOp>()?;
                if br.true_dest == br.false_dest || !ssa.value(br.condition).defining_op().is_some_and(|o| ssa.op(o).is::<llvm::ICmpOp>()) {
                    return None;
                }
                Some((br.condition, br.true_dest == cfg.blocks[d]))
            })
            .collect();
        let mut headers = IdMap::default();
        for l in loops(cfg) {
            if let Some(e) = l.entering(cfg) {
                headers.insert(cfg.blocks[l.header], (e, l.latches.clone()));
            }
        }
        Self { ssa, cfg, region, branches, edge, headers, ivs: IdMap::default(), steps: IdMap::default(), busy: IdSet::default(), growing: IdSet::default(), memo: BTreeMap::new() }
    }

    /// 能定出结果的 `icmp`
    fn decide(mut self) -> Vec<(OpId, bool)> {
        let mut out = Vec::new();
        for b in 0..self.cfg.blocks.len() {
            if !self.cfg.reachable(b) {
                continue;
            }
            let ops: Vec<OpId> = self.ssa.block(self.cfg.blocks[b]).ops().collect();
            for o in ops {
                let Some(c) = self.ssa.op(o).get::<llvm::ICmpOp>() else { continue };
                let Some(w) = self.ssa.value(c.lhs).ty().scalar_int_width() else { continue };
                if self.ssa.const_u64(c.lhs).is_some() && self.ssa.const_u64(c.rhs).is_some() {
                    continue;
                }
                if let Some(k) = self.overflow_check(c.predicate, c.lhs, c.rhs, w) {
                    out.push((o, k));
                    continue;
                }
                let (Some(a), Some(r)) = (self.range(c.lhs, b, DEPTH), self.range(c.rhs, b, DEPTH)) else { continue };
                if let Some(k) = decide(c.predicate, a, r, w) {
                    out.push((o, k));
                }
            }
        }
        out
    }

    /// `x + y` 与 `x` 的无符号比较：加法不回绕（两边上界之和不超过最大值）时 `x + y ≥ x`
    fn overflow_check(&mut self, p: ICmpPredicate, lhs: ValueId, rhs: ValueId, w: u32) -> Option<bool> {
        let (p, sum, x) = if self.is_add_of(lhs, rhs) {
            (p, lhs, rhs)
        } else if self.is_add_of(rhs, lhs) {
            (swapped(p), rhs, lhs)
        } else {
            return None;
        };
        let add = self.ssa.value(sum).defining::<llvm::AddOp>()?;
        let y = if add.lhs == x { add.rhs } else { add.lhs };
        let bb = self.def_block(sum)?;
        let (rx, ry) = (self.range(x, bb, DEPTH)?, self.range(y, bb, DEPTH)?);
        rx.hi.checked_add(ry.hi).filter(|&h| h <= ApInt::low_bits(u64::MAX, w))?;
        match p {
            ICmpPredicate::Ult => Some(false),
            ICmpPredicate::Uge => Some(true),
            ICmpPredicate::Ugt | ICmpPredicate::Ule | ICmpPredicate::Eq | ICmpPredicate::Ne => {
                // x + y 与 x 相等当且仅当 y == 0
                let zero = ry.hi == 0;
                let pos = ry.lo > 0;
                match p {
                    ICmpPredicate::Ugt if pos => Some(true),
                    ICmpPredicate::Ugt if zero => Some(false),
                    ICmpPredicate::Ule if pos => Some(false),
                    ICmpPredicate::Ule if zero => Some(true),
                    ICmpPredicate::Eq if pos => Some(false),
                    ICmpPredicate::Ne if pos => Some(true),
                    _ => None,
                }
            }
            _ => None,
        }
    }

    /// `sum` 是 `x + 某值`
    fn is_add_of(&self, sum: ValueId, x: ValueId) -> bool {
        self.ssa.value(sum).defining::<llvm::AddOp>().is_some_and(|a| a.lhs == x || a.rhs == x)
    }

    /// 回边 `l → hb` 上 `next`（`= iv + c`，`c > 0`）的上界：由回边自己的条件给出
    fn latch_bound(&mut self, l: usize, hb: BlockId, v: ValueId, next: ValueId, c: u64, init: Range, w: u32) -> Option<u64> {
        let ssa = self.ssa;
        let t = ssa.block(self.cfg.blocks[l]).last_op()?;
        let br = ssa.op(t).get::<llvm::CondBrOp>()?;
        if br.true_dest == br.false_dest || (br.true_dest != hb && br.false_dest != hb) {
            return None;
        }
        let holds = br.true_dest == hb;
        let cmp = ssa.value(br.condition).defining::<llvm::ICmpOp>()?;
        let max = ApInt::low_bits(u64::MAX, w);
        for (x, add) in [(next, 0), (v, c)] {
            let (p, other) = if cmp.lhs == x && cmp.rhs != x {
                (cmp.predicate, cmp.rhs)
            } else if cmp.rhs == x && cmp.lhs != x {
                (swapped(cmp.predicate), cmp.lhs)
            } else {
                continue;
            };
            let p = if holds { p } else { inverse(p) };
            let o = self.range(other, l, DEPTH - 1)?;
            // 步长 1 一路往上：`next != K`、开始时不超过 K - 1，就到不了 K 以上
            if p == ICmpPredicate::Ne && x == next && c == 1 && o.lo == o.hi && init.hi < o.lo {
                return Some(o.lo - 1);
            }
            let hi = narrow(Range::full(w), p, o, w)?.hi;
            if hi < max {
                return hi.checked_add(add).filter(|&h| h <= max);
            }
        }
        None
    }

    /// `x` 最多比 `v`（循环头 `hb` 的块参数）大多少（假定一路不回绕，由调用者验证）：`x` 是 `v`；`a + s`（`s` 的
    /// 上界已知）；只经由前驱边传来的块参数；内层循环头的块参数（进入值的增长 + 内层次数 · 每圈增长）
    fn growth(&mut self, x: ValueId, v: ValueId, hb: BlockId, depth: u32) -> Option<u64> {
        if x == v {
            return Some(0);
        }
        if depth == 0 {
            return None;
        }
        let ssa = self.ssa;
        if let Some(a) = ssa.value(x).defining::<llvm::AddOp>() {
            let bb = self.def_block(x)?;
            for (p, q) in [(a.lhs, a.rhs), (a.rhs, a.lhs)] {
                if let Some(g) = self.growth(p, v, hb, depth - 1) {
                    return g.checked_add(self.range(q, bb, DEPTH - 1)?.hi);
                }
            }
            return None;
        }
        let Def::Arg(b, j) = ssa.value(x).def() else { return None };
        if b == hb {
            return None;
        }
        let j = j as usize;
        if let Some((e, latches)) = self.headers.get(&b).cloned() {
            if !self.growing.insert(x) {
                return None;
            }
            let r = (|| {
                let init = edge_operands(ssa, self.branches, self.cfg.blocks[e], b)?.2.get(j).copied()?;
                let g0 = self.growth(init, v, hb, depth - 1)?;
                let mut m = 0u64;
                for &l in &latches {
                    let next = edge_operands(ssa, self.branches, self.cfg.blocks[l], b)?.2.get(j).copied()?;
                    m = m.max(self.growth(next, x, b, depth - 1)?);
                }
                let t = self.trip_bound(b, x)?;
                g0.checked_add(t.checked_mul(m)?)
            })();
            self.growing.remove(&x);
            return r;
        }
        let bi = self.cfg.index(b)?;
        let mut g = 0;
        for p in self.cfg.preds[bi].clone() {
            let op = edge_operands(ssa, self.branches, self.cfg.blocks[p], b)?.2.get(j).copied()?;
            g = g.max(self.growth(op, v, hb, depth - 1)?);
        }
        Some(g)
    }

    /// 循环头 `hb` 最多执行几次：同一循环头里不回绕的计数变量 `(hi - lo) / 步长 + 1` 取最小
    fn trip_bound(&mut self, hb: BlockId, except: ValueId) -> Option<u64> {
        let args = self.ssa.block(hb).args().to_vec();
        let mut best: Option<u64> = None;
        for a in args {
            if a == except || self.busy.contains(&a) {
                continue;
            }
            let Some(w) = self.ssa.value(a).ty().scalar_int_width() else { continue };
            let Some(r) = self.induction(a, w) else { continue };
            let Some(&step) = self.steps.get(&a) else { continue };
            // 区间可能覆盖整个 u64：次数放不下就不用它
            let Some(t) = r.hi.checked_sub(r.lo).and_then(|d| (d / step).checked_add(1)) else { continue };
            best = Some(best.map_or(t, |b| b.min(t)));
        }
        best
    }

    /// 定义 `v` 的块（region 顶层）
    fn def_block(&self, v: ValueId) -> Option<usize> {
        let b = match self.ssa.value(v).def() {
            Def::Result(o, _) => block_in(self.ssa, o, self.region)?,
            Def::Arg(b, _) => b,
            Def::Forward => return None,
        };
        self.cfg.index(b)
    }

    /// `v` 在块 `b` 里的范围；走不到时为 `None`
    fn range(&mut self, v: ValueId, b: usize, depth: u32) -> Option<Range> {
        let w = self.ssa.value(v).ty().scalar_int_width()?;
        if let Some(r) = self.memo.get(&(v, b, depth)) {
            return *r;
        }
        let base = if depth == 0 { Range::full(w) } else { self.base(v, b, w, depth - 1) };
        let r = self.facts(v, b, base, w, depth);
        self.memo.insert((v, b, depth), r);
        r
    }

    /// 支配链上的条件收窄 `r`
    fn facts(&mut self, v: ValueId, b: usize, mut r: Range, w: u32, depth: u32) -> Option<Range> {
        let mut d = Some(b);
        while let Some(x) = d {
            if let Some((cond, holds)) = self.edge[x] {
                let c = self.ssa.value(cond).defining::<llvm::ICmpOp>().expect("icmp");
                let (p, other) = if c.lhs == v && c.rhs != v {
                    (c.predicate, c.rhs)
                } else if c.rhs == v && c.lhs != v {
                    (swapped(c.predicate), c.lhs)
                } else {
                    d = self.cfg.idom(x);
                    continue;
                };
                let p = if holds { p } else { inverse(p) };
                let o = if depth == 0 { self.ssa.const_u64(other).map_or(Range::full(w), Range::one) } else { self.range(other, x, depth - 1)? };
                r = narrow(r, p, o, w)?;
            }
            d = self.cfg.idom(x);
        }
        Some(r)
    }

    /// 按定义算的范围（不看 `v` 自己的支配条件）
    fn base(&mut self, v: ValueId, b: usize, w: u32, depth: u32) -> Range {
        let full = Range::full(w);
        if let Some(k) = self.ssa.const_u64(v) {
            return Range::one(k);
        }
        let ssa = self.ssa;
        let Some(o) = ssa.value(v).defining_op() else {
            return self.induction(v, w).unwrap_or(full);
        };
        let op = ssa.op(o);
        let max = ApInt::low_bits(u64::MAX, w);
        if let Some(z) = op.get::<llvm::ZExtOp>() {
            return self.range(z.arg, b, depth).unwrap_or(full);
        }
        if let Some(a) = op.get::<llvm::AddOp>() {
            let (Some(x), Some(y)) = (self.range(a.lhs, b, depth), self.range(a.rhs, b, depth)) else { return full };
            // 加负常量 = 减
            for (x, y) in [(x, y), (y, x)] {
                if y.lo == y.hi && y.lo > max >> 1 {
                    let d = ApInt::low_bits(y.lo.wrapping_neg(), w);
                    return if x.lo >= d { Range { lo: x.lo - d, hi: x.hi - d } } else { full };
                }
            }
            return match (x.hi.checked_add(y.hi), x.lo.checked_add(y.lo)) {
                (Some(hi), Some(lo)) if hi <= max => Range { lo, hi },
                _ => full,
            };
        }
        if let Some(s) = op.get::<llvm::SubOp>() {
            let (Some(x), Some(y)) = (self.range(s.lhs, b, depth), self.range(s.rhs, b, depth)) else { return full };
            return if x.lo >= y.hi { Range { lo: x.lo - y.hi, hi: x.hi - y.lo } } else { full };
        }
        if let Some(a) = op.get::<llvm::AndOp>() {
            let m = [a.lhs, a.rhs].iter().filter_map(|&x| ssa.const_u64(x)).min();
            let x = self.range(a.lhs, b, depth).unwrap_or(full);
            let y = self.range(a.rhs, b, depth).unwrap_or(full);
            let hi = x.hi.min(y.hi).min(m.unwrap_or(max));
            return Range { lo: 0, hi };
        }
        if let Some(u) = op.get::<llvm::URemOp>() {
            let Some(k) = ssa.const_u64(u.rhs).filter(|&k| k != 0) else { return full };
            let x = self.range(u.lhs, b, depth).unwrap_or(full);
            return if x.hi < k { x } else { Range { lo: 0, hi: k - 1 } };
        }
        if let Some(u) = op.get::<llvm::UDivOp>() {
            let Some(k) = ssa.const_u64(u.rhs).filter(|&k| k != 0) else { return full };
            let x = self.range(u.lhs, b, depth).unwrap_or(full);
            return Range { lo: x.lo / k, hi: x.hi / k };
        }
        if let Some(u) = op.get::<llvm::LShrOp>() {
            let Some(k) = ssa.const_u64(u.rhs).filter(|&k| k < u64::from(w)) else { return full };
            let x = self.range(u.lhs, b, depth).unwrap_or(full);
            return Range { lo: x.lo >> k, hi: x.hi >> k };
        }
        if let Some(s) = op.get::<llvm::SelectOp>() {
            let (Some(x), Some(y)) = (self.range(s.true_value, b, depth), self.range(s.false_value, b, depth)) else { return full };
            return x.join(y);
        }
        full
    }

    /// 循环头的块参数 `v` 是归纳变量时的范围
    fn induction(&mut self, v: ValueId, w: u32) -> Option<Range> {
        if let Some(r) = self.ivs.get(&v) {
            return *r;
        }
        if !self.busy.insert(v) {
            return None;
        }
        let r = self.induction_uncached(v, w);
        self.busy.remove(&v);
        self.ivs.insert(v, r);
        r
    }

    fn induction_uncached(&mut self, v: ValueId, w: u32) -> Option<Range> {
        let ssa = self.ssa;
        let Def::Arg(hb, j) = ssa.value(v).def() else { return None };
        let (e, latches) = self.headers.get(&hb)?.clone();
        let j = j as usize;
        let init = edge_operands(ssa, self.branches, self.cfg.blocks[e], hb)?.2.get(j).copied()?;
        let init_r = self.range(init, e, DEPTH - 1)?;
        let mut r = init_r;
        let max = ApInt::low_bits(u64::MAX, w);
        let mut up: Option<bool> = None;
        let mut step = u64::MAX;
        // 只由回边条件定上界的递增步长（最后要验证不回绕）
        let mut unchecked = 0;
        // 累加器：回边上加的不是常量时，每次最多加多少
        let mut acc_step: Option<u64> = None;
        for &l in &latches {
            let next = edge_operands(ssa, self.branches, self.cfg.blocks[l], hb)?.2.get(j).copied()?;
            let c = ssa.value(next).defining::<llvm::AddOp>().and_then(|a| if a.lhs == v { ssa.const_u64(a.rhs) } else if a.rhs == v { ssa.const_u64(a.lhs) } else { None });
            let Some(c) = c else {
                // 累加器：回边上的值比 v 最多大多少
                let g = self.growth(next, v, hb, GROWTH_DEPTH)?;
                if up == Some(false) {
                    return None;
                }
                up = Some(true);
                acc_step = Some(acc_step.unwrap_or(0).max(g));
                continue;
            };
            let ab = self.def_block(next)?;
            let inc = c != 0 && c <= max >> 1;
            if c == 0 || up.is_some_and(|u| u != inc) {
                return None;
            }
            up = Some(inc);
            // 算 iv + C 的地方 iv 的范围：只看支配条件
            let at = self.facts(v, ab, Range::full(w), w, DEPTH - 1)?;
            if inc {
                step = step.min(c);
                acc_step = acc_step.map(|a| a.max(c));
                let by_facts = at.hi.checked_add(c).filter(|&h| h <= max);
                let by_edge = self.latch_bound(l, hb, v, next, c, init_r, w);
                let hi = match (by_facts, by_edge) {
                    (Some(a), Some(b)) => a.min(b),
                    (Some(a), None) => a,
                    (None, Some(b)) => {
                        unchecked = unchecked.max(c);
                        b
                    }
                    (None, None) => {
                        // 也许是累加器式的（常量步长、循环次数由别的变量定）
                        acc_step = Some(acc_step.unwrap_or(0).max(c));
                        continue;
                    }
                };
                r.hi = r.hi.max(hi);
            } else {
                let d = ApInt::low_bits(c.wrapping_neg(), w);
                step = step.min(d);
                let lo = at.lo.checked_sub(d)?;
                r.lo = r.lo.min(lo);
            }
        }
        if let Some(m) = acc_step {
            // 循环头最多执行 T 次：最多经过 T - 1 次回边
            // 每一圈里的中间值都不超过 v + m，最后一圈也不回绕才保证一路单调
            let t = self.trip_bound(hb, v)?;
            init_r.hi.checked_add(t.checked_mul(m)?).filter(|&h| h <= max)?;
            let hi = init_r.hi + (t - 1) * m;
            return Some(Range { lo: init_r.lo, hi: hi.max(r.hi) });
        }
        if unchecked > 0 && r.hi.checked_add(unchecked).is_none_or(|h| h > max) {
            return None;
        }
        if step != u64::MAX {
            self.steps.insert(v, step);
        }
        Some(r)
    }
}

/// `v p o`（`v` 当前范围 `r`）成立时收窄 `r`
fn narrow(r: Range, p: ICmpPredicate, o: Range, w: u32) -> Option<Range> {
    let max = ApInt::low_bits(u64::MAX, w);
    let smax = max >> 1;
    let p = if r.nonneg(w) && o.nonneg(w) { unsigned(p) } else { p };
    let bound = match p {
        ICmpPredicate::Eq => o,
        ICmpPredicate::Ne => {
            if o.lo == o.hi && r.lo == o.lo {
                Range { lo: r.lo.checked_add(1)?, hi: r.hi }
            } else if o.lo == o.hi && r.hi == o.lo {
                Range { lo: r.lo, hi: r.hi.checked_sub(1)? }
            } else {
                r
            }
        }
        ICmpPredicate::Ult => Range { lo: 0, hi: o.hi.checked_sub(1)? },
        ICmpPredicate::Ule => Range { lo: 0, hi: o.hi },
        ICmpPredicate::Ugt => Range { lo: o.lo.checked_add(1).filter(|&x| x <= max)?, hi: max },
        ICmpPredicate::Uge => Range { lo: o.lo, hi: max },
        // 另一边非负时：v >s o 推出 v 非负且 > o
        ICmpPredicate::Sgt if o.nonneg(w) => Range { lo: o.lo.checked_add(1).filter(|&x| x <= smax)?, hi: smax },
        ICmpPredicate::Sge if o.nonneg(w) => Range { lo: o.lo, hi: smax },
        _ => r,
    };
    r.meet(bound)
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
        ds.declare_traits(&mut ctx);
        let mut ssa = ds.parse(&ctx, src, &crate::test_exec()).unwrap();
        PassManager::new().add(IndVarSimplify::new()).add(InstCombine::new()).run(PassCx::new(&ctx, &ds), &mut ssa, &crate::test_exec()).unwrap();
        ds.print(&ctx, &ssa, false, &crate::test_exec())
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
