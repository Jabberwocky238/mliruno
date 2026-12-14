//! 循环向量化（LLVM `LoopVectorize` 的最小子集，mliruno 专有，`llvm-loop-vectorize`；SPEC 12.20）。
//!
//! v1 只做只读的整数归约循环（`for w in words(d) { s = s.wrapping_add(w) }` 这类）：
//! - 循环：最内层；循环头以 `cond_br (icmp 归纳变量, 循环不变量)` 出循环（先判后做），循环体是循环头之后一串
//!   只有一个前驱、以 `llvm.br` 结尾、没有块参数的块，最后一块跳回循环头；
//! - 循环头的块参数要么是归纳变量（整数 `+ 常量`，或指针 `getelementptr 常量偏移`），要么是归约（唯一的循环内更新
//!   `add` / `mul` / `and` / `or` / `xor` / `umin` / `umax` / `smin` / `smax`，另一边由循环里的值算出）；
//! - 归约另一边的算式里只能有连续读（地址 = 指针归纳变量 + 常量，读的字节数 = 每圈步长）、能向量化的整数运算、
//!   循环外的值与常量；循环里不能有写、调用、volatile / 原子读（别的纯运算不在算式里就不管）。
//! - 目标没有对应的向量指令（[`IselTarget::vector_op`]）就不动。
//!
//! 做法（同 LLVM 的 skeleton，不原地改原循环）：前置块后接"次数检查"块，够 `K = VF · IC` 圈就进向量循环，否则直接进
//! 原循环；向量循环每圈做原循环 K 圈：读整向量、按道算、累加进 IC 个向量累加器；剩不够 K 圈时到"收尾"块，累加器
//! 两两合并后 `llvm.intr.vector.reduce.*` 归约成标量，带着归纳变量的当前值进原循环把剩下的圈做完（原循环即余数循环）。
//! VF = 向量位宽 / 算式里最宽的道宽，IC = 2。目标没有对应的向量指令时（`i64` 乘、`u128` 乘法取高半）照 LLVM
//! 只交错不向量化：VF = 1、IC = 4 个标量累加器（打断乘法 / 加法的依赖链），收尾逐个合并。

use alloc::vec;
use alloc::vec::Vec;
use core::marker::PhantomData;

use mlircontext::{Attribute, BlockId, IdMap, OpId, RegionId, Str, Traits, Type, ValueId};
use mlirformat::dialects::llvm::{self, ICmpPredicate};
use mlirformat::{At, Def, Exec, SsaCfg};

use super::super::super::conversions::Build;
use super::instcombine::{cint, width};

/// 值 `v` 的整数位宽
fn wv(ssa: &SsaCfg<'_>, v: ValueId) -> Option<u32> {
    width(ssa.value(v).ty())
}

/// 值 `v` 的道宽与是否浮点（整数 / f32 / f64）
fn lane_of(ssa: &SsaCfg<'_>, v: ValueId) -> Option<(u32, bool)> {
    let t = ssa.value(v).ty();
    if let Some(w) = width(t) {
        return Some((w, false));
    }
    match alloc::format!("{t}").as_str() {
        "f32" => Some((32, true)),
        "f64" => Some((64, true)),
        _ => None,
    }
}
use super::licm::ensure_preheader;
use super::loops::{block_in, loops, Cfg, Loop};
use crate::alias::{gep_offset, LlvmLayout};
use crate::behaviors::{IselTarget, ReduceKind, VecOp};
use crate::passes::manager::{isolated_children, run_each};
use crate::{Pass, PassCx, PassError};

/// 交错数：向量化时每圈 2 套向量累加器；只交错（VF = 1）时 4 个标量累加器
const IC_VECTOR: u64 = 2;
const IC_SCALAR: u64 = 4;

/// 循环向量化；目标由类型参数 `T` 定（静态派发），见 [`LoopVectorize::aarch64`] / [`LoopVectorize::x86`]
pub struct LoopVectorize {
    target: Target,
}

#[derive(Clone, Copy)]
enum Target {
    Aarch64,
    X86,
}

impl LoopVectorize {
    /// AArch64（NEON，128 位）
    pub fn aarch64() -> Self {
        Self { target: Target::Aarch64 }
    }

    /// x86-64（SSE2，128 位）
    pub fn x86() -> Self {
        Self { target: Target::X86 }
    }
}

impl Pass for LoopVectorize {
    fn name(&self) -> &str {
        "llvm-loop-vectorize"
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
            match self.target {
                Target::Aarch64 => vectorize_region::<super::super::super::conversions::Aarch64>(cx, ssa, r),
                Target::X86 => vectorize_region::<super::super::super::conversions::X86>(cx, ssa, r),
            }
        }
        Ok(())
    }
}

/// 逐个最内层循环试；改了一个就重算 CFG（新块、改了前置块）
fn vectorize_region<T: IselTarget>(cx: PassCx<'_>, ssa: &mut SsaCfg<'_>, r: RegionId) {
    if T::VECTOR_BITS == 0 {
        return;
    }
    let mut done: Vec<BlockId> = Vec::new();
    for _ in 0..64 {
        let Some(cfg) = Cfg::new(ssa, r) else { return };
        let lps = loops(&cfg);
        let mut changed = false;
        for (i, l) in lps.iter().enumerate() {
            // 最内层：别的循环都不在它里面
            if lps.iter().enumerate().any(|(j, k)| j != i && k.body.len() < l.body.len() && l.contains(k.header)) {
                continue;
            }
            let hb = cfg.blocks[l.header];
            if done.contains(&hb) {
                continue;
            }
            // 没有专门的前置块（进入块以 cond_br 结尾等）先补一个（同 LLVM 的 LoopSimplify），重算 CFG 再来
            if ensure_preheader(cx, ssa, &cfg, l) {
                changed = true;
                break;
            }
            done.push(hb);
            if let Some(plan) = Plan::<T>::analyze(cx, ssa, &cfg, r, l, false).or_else(|| Plan::<T>::analyze(cx, ssa, &cfg, r, l, true)) {
                plan.build(cx, ssa);
                changed = true;
                break;
            }
        }
        if !changed {
            return;
        }
    }
}

/// 归纳变量的步长：整数每圈加的常量，或指针每圈加的字节数
#[derive(Clone, Copy)]
enum Step {
    Int(i64),
    Ptr(i64),
}

/// 循环头块参数的角色
#[derive(Clone, Copy)]
enum Role {
    Iv(Step),
    /// 归约：种类、第几组"另一边的项"（[`Plan::terms`]；同一种运算串起来的链 `s = (s + a) + b` 有多项）
    Red(ReduceKind, usize),
    /// 浮点有序归约（rustc 不给 reassoc，不能重排；同 LLVM）：循环内的 fadd / fmul、另一边的值。累加器保持标量，
    /// 向量循环里另一边按道算好后逐道按原序累加
    Ord(OpId, ValueId),
}

/// 出循环的条件，换成"留在循环里"的形式：`pred(循环头第 iv 个块参数, bound)` 为真时做这一圈
struct Exit {
    iv: usize,
    pred: ICmpPredicate,
    bound: ValueId,
}

/// 算式里的值在向量循环里的样子
#[derive(Clone, Copy, PartialEq, Eq)]
enum Cls {
    /// 循环外的值（或常量）：各道相同
    Uniform,
    /// 地址：`gep` 为 `None` 时是指针归纳变量（循环头第几个块参数）加常量字节偏移；否则是那条 `base[整数归纳变量]`
    /// 的 `getelementptr`（base 在循环外）再加常量字节偏移
    Addr { gep: Option<OpId>, iv: usize, off: i64 },
    /// 整数归纳变量（第几个块参数）加常量：只能当 `getelementptr` 的下标
    Idx(usize, i64),
    /// 各道不同
    Varying,
}

struct Plan<T> {
    header: BlockId,
    pre: BlockId,
    /// 循环里的块（循环头在前）
    blocks: Vec<BlockId>,
    init: Vec<ValueId>,
    roles: Vec<Role>,
    exit: Exit,
    /// 要在向量循环里算的 op（定义先于使用）与各值的分类
    order: Vec<OpId>,
    cls: IdMap<ValueId, Cls>,
    /// 循环里没有 VecOp 的纯运算（只交错时照抄）
    pure: Vec<OpId>,
    /// 各归约链上"另一边的项"
    terms: Vec<Vec<ValueId>>,
    /// 各个读每圈地址前进的字节数
    advance: IdMap<OpId, i64>,
    vf: u64,
    ic: u64,
    /// 只交错不向量化（不问目标的向量指令）
    scalar: bool,
    _t: PhantomData<fn() -> T>,
}

impl<T: IselTarget> Plan<T> {
    fn analyze(cx: PassCx<'_>, ssa: &SsaCfg<'_>, cfg: &Cfg, r: RegionId, l: &Loop, scalar: bool) -> Option<Self> {
        let [latch] = l.latches[..] else { return None };
        let pre = l.entering(cfg)?;
        let (hb, lb, pb) = (cfg.blocks[l.header], cfg.blocks[latch], cfg.blocks[pre]);
        // 前置块只经一条 `llvm.br` 进循环头
        let pt = ssa.block(pb).last_op()?;
        let init = ssa.op(pt).get::<llvm::BrOp>().filter(|b| b.dest == hb)?.dest_operands;
        // 循环头：cond_br 一边进循环体，一边出循环
        let ht = ssa.block(hb).last_op()?;
        let cb = ssa.op(ht).get::<llvm::CondBrOp>()?;
        let inside = |b: BlockId| cfg.index(b).is_some_and(|i| l.contains(i));
        let (body0, stay_true) = match (inside(cb.true_dest), inside(cb.false_dest)) {
            (true, false) => (cb.true_dest, true),
            (false, true) => (cb.false_dest, false),
            _ => return None,
        };
        let into_body = if stay_true { &cb.true_dest_operands } else { &cb.false_dest_operands };
        if !into_body.is_empty() || body0 == hb {
            return None;
        }
        // 循环体：一串只有一个前驱、没有块参数、以 llvm.br 结尾的块，最后一块跳回循环头
        let mut blocks = vec![hb];
        let mut b = body0;
        let next = loop {
            if blocks.contains(&b) || !ssa.block(b).args().is_empty() || ssa.block(b).preds().len() != 1 {
                return None;
            }
            blocks.push(b);
            let br = ssa.op(ssa.block(b).last_op()?).get::<llvm::BrOp>()?;
            if br.dest == hb {
                (b == lb).then_some(())?;
                break br.dest_operands;
            }
            b = br.dest;
        };
        if blocks.len() != l.body.len() {
            return None;
        }
        let args = ssa.block(hb).args().to_vec();
        if init.len() != args.len() || next.len() != args.len() {
            return None;
        }
        let in_loop = |v: ValueId| match ssa.value(v).def() {
            Def::Arg(b, _) => blocks.contains(&b),
            Def::Result(o, _) => block_in(ssa, o, r).is_some_and(|b| blocks.contains(&b)),
            _ => false,
        };
        // 每个块参数：归纳变量或归约
        let layout = LlvmLayout { ptr_bits: 64 };
        let mut roles = Vec::with_capacity(args.len());
        let mut terms: Vec<Vec<ValueId>> = Vec::new();
        for (i, &a) in args.iter().enumerate() {
            let n = next[i];
            let role = if let Some(c) = ssa.value(n).defining::<llvm::AddOp>().filter(|x| x.lhs == a || x.rhs == a).and_then(|x| cint(ssa, if x.lhs == a { x.rhs } else { x.lhs })) {
                let w = wv(ssa, a)?;
                let c = if w >= 64 { c as i64 } else { ((c << (64 - w)) as i64) >> (64 - w) };
                Role::Iv(Step::Int(c))
            } else if let Some(g) = ssa.value(n).defining::<llvm::GEPOp>().filter(|g| g.base == a) {
                Role::Iv(Step::Ptr(gep_offset(ssa, &g, &layout)?))
            } else {
                let o = ssa.value(n).defining_op()?;
                let op = ssa.op(o);
                let a_uses_ok = ssa.value(a).uses().iter().all(|u| u.op == o || !in_loop_op(ssa, r, &blocks, u.op));
                let n_uses_ok = ssa.value(n).uses().iter().all(|u| u.op == ssa.block(lb).last_op().unwrap_or(o) || !in_loop_op(ssa, r, &blocks, u.op));
                let fop = op.get::<llvm::FAddOp>().map(|f| (f.lhs, f.rhs)).or_else(|| op.get::<llvm::FMulOp>().map(|f| (f.lhs, f.rhs)));
                if let Some((x, y)) = fop {
                    let other = if x == a { y } else if y == a { x } else { return None };
                    if other == a || !a_uses_ok || !n_uses_ok || lane_of(ssa, a).is_none() {
                        return None;
                    }
                    roles.push(Role::Ord(o, other));
                    continue;
                }
                // 同一种可交换、可结合的整数运算串起来、最底下一环用到累加器（整数运算按模算，重排结果不变）
                let (kind, items, bottom) = red_chain(ssa, a, n)?;
                // 累加器在循环里只给链底这一环用；更新的结果在循环里只传回循环头
                let a_ok = ssa.value(a).uses().iter().all(|u| u.op == bottom || !in_loop_op(ssa, r, &blocks, u.op));
                if !a_ok || !n_uses_ok || wv(ssa, a).is_none() {
                    return None;
                }
                terms.push(items);
                Role::Red(kind, terms.len() - 1)
            };
            roles.push(role);
        }
        // 出口条件：icmp(归纳变量, 循环不变量)
        let cmp = ssa.value(cb.condition).defining::<llvm::ICmpOp>()?;
        let (mut pred, iv, bound) = match (args.iter().position(|&a| a == cmp.lhs), args.iter().position(|&a| a == cmp.rhs)) {
            (Some(i), None) if !in_loop(cmp.rhs) => (cmp.predicate, i, cmp.rhs),
            (None, Some(i)) if !in_loop(cmp.lhs) => (swap(cmp.predicate), i, cmp.lhs),
            _ => return None,
        };
        if !stay_true {
            pred = invert(pred);
        }
        let Role::Iv(step) = roles[iv] else { return None };
        let s = match step {
            Step::Int(s) | Step::Ptr(s) => s,
        };
        use ICmpPredicate as P;
        let ok = match pred {
            P::Ne => s != 0,
            P::Ult | P::Ule | P::Slt | P::Sle => s > 0,
            P::Ugt | P::Uge | P::Sgt | P::Sge => s < 0,
            P::Eq => false,
        };
        // 指针只认无符号比较
        if !ok || (matches!(step, Step::Ptr(_)) && matches!(pred, P::Slt | P::Sle | P::Sgt | P::Sge)) {
            return None;
        }
        // 循环里只许纯运算与只读的普通读；没有 VecOp 的纯运算（除法、ctpop、bswap…）记下来，只交错时照抄
        let mut pure = Vec::new();
        for &b in &blocks {
            for o in ssa.block(b).ops() {
                let op = ssa.op(o);
                let plain = op.regions().is_empty() && op.results().len() == 1 && cx.ctx().has_trait(op.data(), Traits::NO_MEMORY_EFFECT);
                if allowed(ssa, o) {
                    continue;
                }
                if !plain {
                    return None;
                }
                pure.push(o);
            }
        }
        let mut plan = Self {
            header: hb,
            pre: pb,
            blocks,
            init,
            roles,
            exit: Exit { iv, pred, bound },
            order: Vec::new(),
            cls: IdMap::default(),
            pure,
            terms,
            advance: IdMap::default(),
            vf: 0,
            ic: if scalar { IC_SCALAR } else { IC_VECTOR },
            scalar,
            _t: PhantomData,
        };
        // 归约的另一边：分类并排好要算的 op
        let mut lanes = Vec::new();
        for i in 0..plan.roles.len() {
            if let Role::Red(kind, t) = plan.roles[i] {
                let w = wv(ssa, args[i])?;
                // 宽于 64 位的只做单位元是 0 / 1 的（u128 的连乘、异或、加）
                if w > 64 && !matches!(kind, ReduceKind::Add | ReduceKind::Mul | ReduceKind::Or | ReduceKind::Xor) {
                    return None;
                }
                lanes.push(w);
                if !scalar && (!T::vector_op(VecOp::Reduce(kind), w, false) || !T::vector_op(red_op(kind), w, false)) {
                    return None;
                }
                for x in plan.terms[t].clone() {
                    plan.classify(ssa, r, x, &mut lanes)?;
                }
            }
            if let Role::Ord(_, other) = plan.roles[i] {
                // 有序累加是串行的，只交错没有好处
                if scalar {
                    return None;
                }
                lanes.push(lane_of(ssa, args[i])?.0);
                plan.classify(ssa, r, other, &mut lanes)?;
            }
        }
        if !plan.roles.iter().any(|x| matches!(x, Role::Red(..) | Role::Ord(..))) {
            return None;
        }
        let widest = lanes.iter().copied().max()?;
        if scalar {
            plan.vf = 1;
            return Some(plan);
        }
        let vf = u64::from(T::VECTOR_BITS / widest);
        if vf < 2 {
            return None;
        }
        // 比最宽的道窄的值只能是读出来、只给扩展用的短向量（v1：目标要答得出短向量的扩展）
        for &o in &plan.order {
            let res = ssa.op(o).result(0);
            let Some((w, _)) = lane_of(ssa, res).filter(|&(w, _)| w > 1 && w < widest) else { continue };
            let only_ext = ssa.op(o).is::<llvm::LoadOp>()
                && ssa.value(res).uses().iter().all(|u| {
                    let user = ssa.op(u.op);
                    (user.is::<llvm::ZExtOp>() && T::vector_op(VecOp::ZExt, w, false))
                        || (user.is::<llvm::SExtOp>() && T::vector_op(VecOp::SExt, w, false))
                        // 窄整数直接转成宽浮点（u32 → f64：ushll + ucvtf）
                        || matches!(vec_op(ssa, u.op), Some(op @ VecOp::IToF { .. }) if lane_of(ssa, user.result(0)).is_some_and(|(fw, _)| T::vector_op(op, fw, true)))
                });
            if !only_ext {
                return None;
            }
        }
        plan.vf = vf;
        Some(plan)
    }

    /// 给值 `v` 分类，要在向量循环里算的 op 按定义先于使用记进 `order`；做不了返回 `None`
    fn classify(&mut self, ssa: &SsaCfg<'_>, r: RegionId, v: ValueId, lanes: &mut Vec<u32>) -> Option<Cls> {
        if let Some(&c) = self.cls.get(&v) {
            return Some(c);
        }
        let c = match ssa.value(v).def() {
            Def::Arg(b, i) if b == self.header => match self.roles[i as usize] {
                Role::Iv(Step::Ptr(_)) => Cls::Addr { gep: None, iv: i as usize, off: 0 },
                Role::Iv(Step::Int(_)) => Cls::Idx(i as usize, 0),
                // 别的归约的累加器：不做
                _ => return None,
            },
            Def::Arg(b, _) if self.blocks.contains(&b) => return None,
            Def::Result(o, _) if block_in(ssa, o, r).is_some_and(|b| self.blocks.contains(&b)) => {
                let op = ssa.op(o);
                if op.is::<llvm::ConstantOp>() {
                    self.order.push(o);
                    Cls::Uniform
                } else if let Some(x) = op.get::<llvm::AddOp>().filter(|x| cint(ssa, x.lhs).is_some() || cint(ssa, x.rhs).is_some()) {
                    // 整数归纳变量 + 常量（下标 i + 3）；不是的话按普通运算
                    let (iv, k) = if cint(ssa, x.rhs).is_some() { (x.lhs, x.rhs) } else { (x.rhs, x.lhs) };
                    match self.classify(ssa, r, iv, lanes)? {
                        Cls::Idx(i, c) => {
                            let w = wv(ssa, v)?;
                            let k = cint(ssa, k)?;
                            let k = if w >= 64 { k as i64 } else { ((k << (64 - w)) as i64) >> (64 - w) };
                            Cls::Idx(i, c.checked_add(k)?)
                        }
                        _ => return self.generic(ssa, r, v, o, lanes),
                    }
                } else if let Some(g) = op.get::<llvm::GEPOp>() {
                    let layout = LlvmLayout { ptr_bits: 64 };
                    match self.classify(ssa, r, g.base, lanes)? {
                        Cls::Addr { gep, iv, off } => Cls::Addr { gep, iv, off: off.checked_add(gep_offset(ssa, &g, &layout)?)? },
                        // base[i + c]：循环外的 base、唯一的下标是整数归纳变量加常量
                        Cls::Uniform => {
                            let Attribute::DenseArray { values, .. } = &g.raw_constant_indices else { return None };
                            let ([k], [ix]) = (&values[..], &g.dynamic_indices[..]) else { return None };
                            if k.trim().parse::<i64>().ok()? != i64::from(i32::MIN) {
                                return None;
                            }
                            let Cls::Idx(i, c) = self.classify(ssa, r, *ix, lanes)? else { return None };
                            let Attribute::Type(et) = &g.elem_type else { return None };
                            let scale = i64::try_from(crate::alias::size_of(&layout, et)?).ok()?;
                            Cls::Addr { gep: Some(o), iv: i, off: c.checked_mul(scale)? }
                        }
                        _ => return None,
                    }
                } else if let Some(ld) = op.get::<llvm::LoadOp>() {
                    let Cls::Addr { gep, iv, .. } = self.classify(ssa, r, ld.addr, lanes)? else { return None };
                    // 每圈地址前进的字节数
                    let advance = match (self.roles[iv], gep) {
                        (Role::Iv(Step::Ptr(s)), None) => s,
                        (Role::Iv(Step::Int(s)), Some(g)) => {
                            let Attribute::Type(et) = &ssa.op(g).get::<llvm::GEPOp>()?.elem_type else { return None };
                            s.checked_mul(i64::try_from(crate::alias::size_of(&LlvmLayout { ptr_bits: 64 }, et)?).ok()?)?
                        }
                        _ => return None,
                    };
                    let (w, _) = lane_of(ssa, v)?;
                    // 向量化要连续：每圈读的字节数正好是地址前进的字节数；只交错时每份按前进的字节数各读各的（步长读）
                    if w % 8 != 0 || advance == 0 || (!self.scalar && (advance < 0 || u64::from(w) != 8 * advance as u64)) {
                        return None;
                    }
                    self.advance.insert(o, advance);
                    lanes.push(w);
                    self.order.push(o);
                    Cls::Varying
                } else {
                    return self.generic(ssa, r, v, o, lanes);
                }
            }
            _ => Cls::Uniform,
        };
        self.cls.insert(v, c);
        Some(c)
    }

    /// 循环里的普通运算：操作数都分类过、至少一个各道不同、目标答得出（只交错时不问）
    fn generic(&mut self, ssa: &SsaCfg<'_>, r: RegionId, v: ValueId, o: OpId, lanes: &mut Vec<u32>) -> Option<Cls> {
        let op = ssa.op(o);
        // 没有 VecOp 的纯运算只在只交错时可以（原样抄 IC 份）
        let vop = match vec_op(ssa, o) {
            Some(x) => Some(x),
            None if self.scalar && self.pure.contains(&o) => None,
            None => return None,
        };
        let operands = op.operands().to_vec();
        let mut any = false;
        for &x in &operands {
            match self.classify(ssa, r, x, lanes)? {
                Cls::Varying => any = true,
                Cls::Uniform => {}
                Cls::Addr { .. } | Cls::Idx(..) => return None,
            }
        }
        if !any {
            // 只用到循环外的值：licm 本该提出去，v1 不管
            return None;
        }
        let res = op.result(0);
        let Some(vop) = vop else {
            self.order.push(o);
            self.cls.insert(v, Cls::Varying);
            return Some(Cls::Varying);
        };
        let (w, rfloat) = lane_of(ssa, res)?;
        // 问目标时的道宽 / 是否浮点：比较看操作数；扩展、截断、浮点宽窄看窄的一边；浮点转整数看源
        let (lane, float) = match vop {
            VecOp::ICmp => (wv(ssa, operands[0])?, false),
            VecOp::ZExt | VecOp::SExt => (wv(ssa, operands[0])?, false),
            VecOp::Trunc => (w, false),
            VecOp::FToI { .. } | VecOp::FPExt => lane_of(ssa, operands[0])?,
            _ => (w, rfloat),
        };
        let vop = match vop {
            VecOp::Shl | VecOp::LShr | VecOp::AShr if cint(ssa, operands[1]).is_none() => match vop {
                VecOp::Shl => VecOp::ShlVar,
                VecOp::LShr => VecOp::LShrVar,
                _ => VecOp::AShrVar,
            },
            x => x,
        };
        if !self.scalar && !T::vector_op(vop, lane, float) {
            return None;
        }
        if w > 1 {
            lanes.push(w);
        }
        self.order.push(o);
        self.cls.insert(v, Cls::Varying);
        Some(Cls::Varying)
    }

    fn build(self, cx: PassCx<'_>, ssa: &mut SsaCfg<'_>) {
        let (k, ic) = (self.vf * self.ic, self.ic);
        let args = ssa.block(self.header).args().to_vec();
        let r = ssa.block(self.header).parent().expect("循环头在 region 里");
        let at = ssa.region(r).blocks().iter().position(|&b| b == self.header).unwrap_or(0);
        let check = ssa.region_mut(r).insert_block(at);
        let body = ssa.region_mut(r).insert_block(at + 1);
        let tail = ssa.region_mut(r).insert_block(at + 2);
        // 向量循环的块参数：归纳变量一个标量，归约 IC 个向量
        let mut vargs: Vec<Vec<ValueId>> = Vec::with_capacity(args.len());
        for (i, &a) in args.iter().enumerate() {
            let ty = ssa.value(a).ty().clone();
            let ty = mlircontext::IntoStatic::into_static(ty);
            let n = match self.roles[i] {
                Role::Iv(_) | Role::Ord(..) => vec![ssa.block_mut(body).add_arg(ty, None)],
                Role::Red(..) => {
                    let vt = vector_ty(&ty, self.vf);
                    (0..ic).map(|_| ssa.block_mut(body).add_arg(vt.clone(), None)).collect()
                }
            };
            vargs.push(n);
        }
        let mut b = Build::new(ssa, cx.dialects());
        // ---- 次数检查：够 K 圈进向量循环，否则进原循环 ----
        let ck = At::End(check);
        let go = self.enough(&mut b, self.init[self.exit.iv], k, ck);
        let mut entry = Vec::new();
        for (i, &a) in args.iter().enumerate() {
            match self.roles[i] {
                Role::Iv(_) | Role::Ord(..) => entry.push(self.init[i]),
                Role::Red(kind, ..) => {
                    let ty = mlircontext::IntoStatic::into_static(b.ssa.value(a).ty().clone());
                    let vt = vector_ty(&ty, self.vf);
                    let w = wv(b.ssa, a).unwrap_or(64);
                    let id = identity(kind, w);
                    let idv = splat_const(&mut b, &ty, &vt, id, w, ck);
                    // 第 0 套的第 0 道放原初值
                    let first = if self.vf == 1 {
                        self.init[i]
                    } else {
                        let zero = int_const(&mut b, &Type::int(64), 0, ck);
                        b.value(&llvm::InsertElementOp { vector: idv, value: self.init[i], position: zero, res: vt.clone(), ..Default::default() }, ck)
                    };
                    entry.push(first);
                    for _ in 1..ic {
                        entry.push(idv);
                    }
                }
            }
        }
        b.op(&llvm::CondBrOp { condition: go, true_dest: body, true_dest_operands: entry, false_dest: self.header, false_dest_operands: self.init.clone(), ..Default::default() }, ck);
        // 前置块改跳检查块
        let pt = b.ssa.block(self.pre).last_op().expect("前置块有终结符");
        b.op(&llvm::BrOp { dest: check, dest_operands: Vec::new(), ..Default::default() }, At::Before(pt));
        b.ssa.op_mut(pt).erase();
        // ---- 向量循环 ----
        let bt = At::End(body);
        let mut parts: IdMap<ValueId, Vec<ValueId>> = IdMap::default();
        let mut uni: IdMap<ValueId, ValueId> = IdMap::default();
        for &o in &self.order {
            self.widen(&mut b, o, &vargs, &mut parts, &mut uni, bt);
        }
        // 归约更新、归纳变量前进 K 圈
        let mut back = Vec::new();
        let mut next_iv: Vec<Option<ValueId>> = vec![None; args.len()];
        for (i, &a) in args.iter().enumerate() {
            match self.roles[i] {
                Role::Iv(step) => {
                    let iv = vargs[i][0];
                    let n = match step {
                        Step::Int(s) => {
                            let ty = mlircontext::IntoStatic::into_static(b.ssa.value(a).ty().clone());
                            let c = int_const(&mut b, &ty, s.wrapping_mul(k as i64), bt);
                            b.value(&llvm::AddOp { lhs: iv, rhs: c, res: ty, ..Default::default() }, bt)
                        }
                        Step::Ptr(s) => byte_gep(&mut b, iv, s.wrapping_mul(k as i64), bt),
                    };
                    next_iv[i] = Some(n);
                    back.push(n);
                }
                Role::Red(kind, t) => {
                    for q in 0..ic as usize {
                        let mut x = self.operand(&mut b, self.terms[t][0], q, &parts, &uni, bt);
                        for &y in &self.terms[t][1..] {
                            let y = self.operand(&mut b, y, q, &parts, &uni, bt);
                            x = red_apply(&mut b, kind, x, y, bt);
                        }
                        let acc = vargs[i][q];
                        back.push(red_apply(&mut b, kind, acc, x, bt));
                    }
                }
                Role::Ord(o, other) => {
                    // 按原来的圈序：第 q 套第 j 道是第 q·VF + j 圈
                    let mut acc = vargs[i][0];
                    let ty = mlircontext::IntoStatic::into_static(b.ssa.value(a).ty().clone());
                    for q in 0..ic as usize {
                        let x = self.operand(&mut b, other, q, &parts, &uni, bt);
                        for j in 0..self.vf {
                            let pos = int_const(&mut b, &Type::int(64), j as i64, bt);
                            let e = b.value(&llvm::ExtractElementOp { vector: x, position: pos, res: ty.clone(), ..Default::default() }, bt);
                            acc = ordered_step(&mut b, o, acc, e, bt);
                        }
                    }
                    back.push(acc);
                }
            }
        }
        let iv_next = next_iv[self.exit.iv].expect("出口的归纳变量");
        let again = self.enough(&mut b, iv_next, k, bt);
        b.op(&llvm::CondBrOp { condition: again, true_dest: body, true_dest_operands: back.clone(), false_dest: tail, false_dest_operands: Vec::new(), ..Default::default() }, bt);
        // ---- 收尾：合并、归约，进原循环做剩下的圈 ----
        let tt = At::End(tail);
        let mut cont = Vec::new();
        let mut at_back = 0usize;
        for (i, &a) in args.iter().enumerate() {
            match self.roles[i] {
                Role::Iv(_) | Role::Ord(..) => {
                    cont.push(back[at_back]);
                    at_back += 1;
                }
                Role::Red(kind, ..) => {
                    let mut acc = back[at_back];
                    for q in 1..ic as usize {
                        acc = red_apply(&mut b, kind, acc, back[at_back + q], tt);
                    }
                    at_back += ic as usize;
                    let ty = mlircontext::IntoStatic::into_static(b.ssa.value(a).ty().clone());
                    cont.push(reduce(&mut b, kind, acc, ty, tt));
                }
            }
        }
        b.op(&llvm::BrOp { dest: self.header, dest_operands: cont, ..Default::default() }, tt);
    }

    /// 从归纳变量的当前值 `x` 起还能做满 `k` 圈（留在循环里的条件对 `x, x + s, …, x + (k - 1)·s` 都成立）
    fn enough(&self, b: &mut Build<'_, '_>, x: ValueId, k: u64, at: At) -> ValueId {
        use ICmpPredicate as P;
        let Role::Iv(step) = self.roles[self.exit.iv] else { unreachable!("出口用的是归纳变量") };
        let (s, ptr) = match step {
            Step::Int(s) => (s, false),
            Step::Ptr(s) => (s, true),
        };
        let bound = self.exit.bound;
        let i64t = Type::int(64);
        let (xi, bi, ty) = if ptr {
            let xi = b.value(&llvm::PtrToIntOp { arg: x, res: i64t.clone(), ..Default::default() }, at);
            let bi = b.value(&llvm::PtrToIntOp { arg: bound, res: i64t.clone(), ..Default::default() }, at);
            (xi, bi, i64t)
        } else {
            (x, bound, mlircontext::IntoStatic::into_static(b.ssa.value(x).ty().clone()))
        };
        let a = s.unsigned_abs();
        // 离出口还有多远（按字节 / 按值）
        let d = if s > 0 {
            b.value(&llvm::SubOp { lhs: bi, rhs: xi, res: ty.clone(), ..Default::default() }, at)
        } else {
            b.value(&llvm::SubOp { lhs: xi, rhs: bi, res: ty.clone(), ..Default::default() }, at)
        };
        let pred = self.exit.pred;
        let (need, strict) = match pred {
            P::Ne => (a.wrapping_mul(k), false),
            P::Ult | P::Slt | P::Ugt | P::Sgt => (a.wrapping_mul(k - 1), true),
            _ => (a.wrapping_mul(k - 1), false),
        };
        let c = int_const(b, &ty, need as i64, at);
        let far = b.value(&llvm::ICmpOp { predicate: if strict { P::Ugt } else { P::Uge }, lhs: d, rhs: c, res: Type::int(1), ..Default::default() }, at);
        if pred == P::Ne {
            return far;
        }
        // 还要保证 x 本身在出口这一侧之内（否则 d 是回绕出来的）
        let inside = b.value(&llvm::ICmpOp { predicate: pred, lhs: xi, rhs: bi, res: Type::int(1), ..Default::default() }, at);
        b.value(&llvm::AndOp { lhs: inside, rhs: far, res: Type::int(1), ..Default::default() }, at)
    }

    /// 值 `v` 第 `q` 套（向量）；各道相同的就铺满
    fn operand(&self, b: &mut Build<'_, '_>, v: ValueId, q: usize, parts: &IdMap<ValueId, Vec<ValueId>>, uni: &IdMap<ValueId, ValueId>, at: At) -> ValueId {
        if let Some(p) = parts.get(&v) {
            return p[q];
        }
        let s = uni.get(&v).copied().unwrap_or(v);
        let ty = mlircontext::IntoStatic::into_static(b.ssa.value(s).ty().clone());
        let vt = vector_ty(&ty, self.vf);
        splat(b, s, &vt, at)
    }

    /// 在向量循环里算 op `o`：常量照抄，读换成整向量读，其余换成按道的同名 op（IC 套）
    fn widen(&self, b: &mut Build<'_, '_>, o: OpId, vargs: &[Vec<ValueId>], parts: &mut IdMap<ValueId, Vec<ValueId>>, uni: &mut IdMap<ValueId, ValueId>, at: At) {
        let res = b.ssa.op(o).result(0);
        if let Some(c) = b.ssa.op(o).get::<llvm::ConstantOp>() {
            let n = b.value(&c, at);
            uni.insert(res, n);
            return;
        }
        let ty = mlircontext::IntoStatic::into_static(b.ssa.value(res).ty().clone());
        let vt = vector_ty(&ty, self.vf);
        if let Some(ld) = b.ssa.op(o).get::<llvm::LoadOp>() {
            let Some(Cls::Addr { gep, iv, off }) = self.cls.get(&ld.addr).copied() else { return };
            let size = lane_of(b.ssa, res).map_or(1, |(w, _)| i64::from(w / 8));
            // 第 q 套从第 q·VF 圈起：地址前进 q·VF 圈的字节（连续时就是 q·VF·读宽）
            let step = self.advance.get(&o).copied().unwrap_or(size);
            // 本圈第 0 道的地址：指针归纳变量本身，或用向量循环里的整数归纳变量重算 base[i]
            let base = match gep {
                None => vargs[iv][0],
                Some(g) => {
                    let g = b.ssa.op(g).get::<llvm::GEPOp>().expect("分类时是 gep");
                    let gb = uni.get(&g.base).copied().unwrap_or(g.base);
                    b.value(&llvm::GEPOp { base: gb, dynamic_indices: vec![vargs[iv][0]], ..g }, at)
                }
            };
            let mut out = Vec::with_capacity(self.ic as usize);
            for q in 0..self.ic as i64 {
                let addr = byte_gep(b, base, off + q * self.vf as i64 * step, at);
                // 原来的读没写对齐时按元素的自然对齐写明（不写就是整向量的对齐，凭空多声称了对齐）
                let alignment = ld.alignment.clone().or_else(|| Some(Attribute::Int { lit: Str::from(alloc::format!("{size}")), ty: Some(Type::int(64)) }));
                out.push(b.value(&llvm::LoadOp { addr, res: vt.clone(), alignment, ..Default::default() }, at));
            }
            parts.insert(res, out);
            return;
        }
        let operands = b.ssa.op(o).operands().to_vec();
        let mut out = Vec::with_capacity(self.ic as usize);
        for q in 0..self.ic as usize {
            let xs: Vec<ValueId> = operands.iter().map(|&x| self.operand(b, x, q, parts, uni, at)).collect();
            let n = if self.vf == 1 {
                // 只交错：原样抄一份，换操作数
                let copy = b.ssa.op_mut(o).clone_op(&mut mlirformat::Mapping::new());
                b.ssa.op_mut(copy).insert(at);
                for (k, &x) in xs.iter().enumerate() {
                    b.ssa.op_mut(copy).set_operand(k, x);
                }
                b.ssa.op(copy).result(0)
            } else {
                widened(b, o, &xs, self.vf, at)
            };
            out.push(n);
        }
        parts.insert(res, out);
    }
}

/// `op` 在循环 `blocks` 里
fn in_loop_op(ssa: &SsaCfg<'_>, r: RegionId, blocks: &[BlockId], op: OpId) -> bool {
    block_in(ssa, op, r).is_some_and(|b| blocks.contains(&b))
}

/// 循环里允许出现的 op：纯运算、普通读、分支（v1 不许写 / 调用 / volatile / 原子）
fn allowed(ssa: &SsaCfg<'_>, o: OpId) -> bool {
    let op = ssa.op(o);
    if let Some(ld) = op.get::<llvm::LoadOp>() {
        return !ld.volatile_ && ld.ordering.is_none();
    }
    vec_op(ssa, o).is_some()
        || op.is::<llvm::ConstantOp>()
        || op.is::<llvm::GEPOp>()
        || op.is::<llvm::PtrToIntOp>()
        || op.is::<llvm::BrOp>()
        || op.is::<llvm::CondBrOp>()
        || op.is::<llvm::ZeroOp>()
}

/// llvm op 对应的 [`VecOp`]（v1 只有整数）
fn vec_op(ssa: &SsaCfg<'_>, o: OpId) -> Option<VecOp> {
    let op = ssa.op(o);
    Some(if op.is::<llvm::AddOp>() {
        VecOp::Add
    } else if op.is::<llvm::SubOp>() {
        VecOp::Sub
    } else if op.is::<llvm::MulOp>() {
        VecOp::Mul
    } else if op.is::<llvm::AndOp>() {
        VecOp::And
    } else if op.is::<llvm::OrOp>() {
        VecOp::Or
    } else if op.is::<llvm::XOrOp>() {
        VecOp::Xor
    } else if op.is::<llvm::ShlOp>() {
        VecOp::Shl
    } else if op.is::<llvm::LShrOp>() {
        VecOp::LShr
    } else if op.is::<llvm::AShrOp>() {
        VecOp::AShr
    } else if op.is::<llvm::UMinOp>() {
        VecOp::UMin
    } else if op.is::<llvm::UMaxOp>() {
        VecOp::UMax
    } else if op.is::<llvm::SMinOp>() {
        VecOp::SMin
    } else if op.is::<llvm::SMaxOp>() {
        VecOp::SMax
    } else if op.is::<llvm::ICmpOp>() {
        VecOp::ICmp
    } else if op.is::<llvm::SelectOp>() {
        VecOp::Select
    } else if op.is::<llvm::ZExtOp>() {
        VecOp::ZExt
    } else if op.is::<llvm::SExtOp>() {
        VecOp::SExt
    } else if op.is::<llvm::TruncOp>() {
        VecOp::Trunc
    } else if op.is::<llvm::FAddOp>() {
        VecOp::FAdd
    } else if op.is::<llvm::FSubOp>() {
        VecOp::FSub
    } else if op.is::<llvm::FMulOp>() {
        VecOp::FMul
    } else if op.is::<llvm::FDivOp>() {
        VecOp::FDiv
    } else if op.is::<llvm::FNegOp>() {
        VecOp::FNeg
    } else if let Some(c) = op.get::<llvm::UIToFPOp>() {
        VecOp::IToF { signed: false, from: wv(ssa, c.arg)? }
    } else if let Some(c) = op.get::<llvm::SIToFPOp>() {
        VecOp::IToF { signed: true, from: wv(ssa, c.arg)? }
    } else if op.is::<llvm::FPToUIOp>() {
        VecOp::FToI { signed: false, to: wv(ssa, op.result(0))? }
    } else if op.is::<llvm::FPToSIOp>() {
        VecOp::FToI { signed: true, to: wv(ssa, op.result(0))? }
    } else if op.is::<llvm::FPExtOp>() {
        VecOp::FPExt
    } else if op.is::<llvm::FPTruncOp>() {
        VecOp::FPTrunc
    } else {
        return None;
    })
}

/// op `o` 换成按道的同一个 op（操作数换成 `xs`，结果类型换成 `vf` 道的向量）
fn widened(b: &mut Build<'_, '_>, o: OpId, xs: &[ValueId], vf: u64, at: At) -> ValueId {
    let res = b.ssa.op(o).result(0);
    let ty = mlircontext::IntoStatic::into_static(b.ssa.value(res).ty().clone());
    let vt = vector_ty(&ty, vf);
    let op = b.ssa.op(o);
    if let Some(x) = op.get::<llvm::AddOp>() {
        return b.value(&llvm::AddOp { lhs: xs[0], rhs: xs[1], res: vt, ..x }, at);
    }
    if let Some(x) = op.get::<llvm::SubOp>() {
        return b.value(&llvm::SubOp { lhs: xs[0], rhs: xs[1], res: vt, ..x }, at);
    }
    if let Some(x) = op.get::<llvm::MulOp>() {
        return b.value(&llvm::MulOp { lhs: xs[0], rhs: xs[1], res: vt, ..x }, at);
    }
    if let Some(x) = op.get::<llvm::AndOp>() {
        return b.value(&llvm::AndOp { lhs: xs[0], rhs: xs[1], res: vt, ..x }, at);
    }
    if let Some(x) = op.get::<llvm::OrOp>() {
        return b.value(&llvm::OrOp { lhs: xs[0], rhs: xs[1], res: vt, ..x }, at);
    }
    if let Some(x) = op.get::<llvm::XOrOp>() {
        return b.value(&llvm::XOrOp { lhs: xs[0], rhs: xs[1], res: vt, ..x }, at);
    }
    if let Some(x) = op.get::<llvm::ShlOp>() {
        return b.value(&llvm::ShlOp { lhs: xs[0], rhs: xs[1], res: vt, ..x }, at);
    }
    if let Some(x) = op.get::<llvm::LShrOp>() {
        return b.value(&llvm::LShrOp { lhs: xs[0], rhs: xs[1], res: vt, ..x }, at);
    }
    if let Some(x) = op.get::<llvm::AShrOp>() {
        return b.value(&llvm::AShrOp { lhs: xs[0], rhs: xs[1], res: vt, ..x }, at);
    }
    if let Some(x) = op.get::<llvm::UMinOp>() {
        return b.value(&llvm::UMinOp { a: xs[0], b: xs[1], res: vt, ..x }, at);
    }
    if let Some(x) = op.get::<llvm::UMaxOp>() {
        return b.value(&llvm::UMaxOp { a: xs[0], b: xs[1], res: vt, ..x }, at);
    }
    if let Some(x) = op.get::<llvm::SMinOp>() {
        return b.value(&llvm::SMinOp { a: xs[0], b: xs[1], res: vt, ..x }, at);
    }
    if let Some(x) = op.get::<llvm::SMaxOp>() {
        return b.value(&llvm::SMaxOp { a: xs[0], b: xs[1], res: vt, ..x }, at);
    }
    if let Some(x) = op.get::<llvm::ICmpOp>() {
        return b.value(&llvm::ICmpOp { lhs: xs[0], rhs: xs[1], res: vector_ty(&Type::int(1), vf), ..x }, at);
    }
    if let Some(x) = op.get::<llvm::SelectOp>() {
        return b.value(&llvm::SelectOp { condition: xs[0], true_value: xs[1], false_value: xs[2], res: vt, ..x }, at);
    }
    if let Some(x) = op.get::<llvm::ZExtOp>() {
        return b.value(&llvm::ZExtOp { arg: xs[0], res: vt, ..x }, at);
    }
    if let Some(x) = op.get::<llvm::SExtOp>() {
        return b.value(&llvm::SExtOp { arg: xs[0], res: vt, ..x }, at);
    }
    if let Some(x) = op.get::<llvm::TruncOp>() {
        return b.value(&llvm::TruncOp { arg: xs[0], res: vt, ..x }, at);
    }
    if let Some(x) = op.get::<llvm::FAddOp>() {
        return b.value(&llvm::FAddOp { lhs: xs[0], rhs: xs[1], res: vt, ..x }, at);
    }
    if let Some(x) = op.get::<llvm::FSubOp>() {
        return b.value(&llvm::FSubOp { lhs: xs[0], rhs: xs[1], res: vt, ..x }, at);
    }
    if let Some(x) = op.get::<llvm::FMulOp>() {
        return b.value(&llvm::FMulOp { lhs: xs[0], rhs: xs[1], res: vt, ..x }, at);
    }
    if let Some(x) = op.get::<llvm::FDivOp>() {
        return b.value(&llvm::FDivOp { lhs: xs[0], rhs: xs[1], res: vt, ..x }, at);
    }
    if let Some(x) = op.get::<llvm::FNegOp>() {
        return b.value(&llvm::FNegOp { operand: xs[0], res: vt, ..x }, at);
    }
    if let Some(x) = op.get::<llvm::UIToFPOp>() {
        return b.value(&llvm::UIToFPOp { arg: xs[0], res: vt, ..x }, at);
    }
    if let Some(x) = op.get::<llvm::SIToFPOp>() {
        return b.value(&llvm::SIToFPOp { arg: xs[0], res: vt, ..x }, at);
    }
    if let Some(x) = op.get::<llvm::FPToUIOp>() {
        return b.value(&llvm::FPToUIOp { arg: xs[0], res: vt, ..x }, at);
    }
    if let Some(x) = op.get::<llvm::FPToSIOp>() {
        return b.value(&llvm::FPToSIOp { arg: xs[0], res: vt, ..x }, at);
    }
    if let Some(x) = op.get::<llvm::FPExtOp>() {
        return b.value(&llvm::FPExtOp { arg: xs[0], res: vt, ..x }, at);
    }
    if let Some(x) = op.get::<llvm::FPTruncOp>() {
        return b.value(&llvm::FPTruncOp { arg: xs[0], res: vt, ..x }, at);
    }
    unreachable!("分类时只放进了能向量化的 op")
}

/// `op` 是可作归约的整数运算时：（种类，两个操作数）
fn red_kind(ssa: &SsaCfg<'_>, o: OpId) -> Option<(ReduceKind, ValueId, ValueId)> {
    let op = ssa.op(o);
    Some(if let Some(x) = op.get::<llvm::AddOp>() {
        (ReduceKind::Add, x.lhs, x.rhs)
    } else if let Some(x) = op.get::<llvm::MulOp>() {
        (ReduceKind::Mul, x.lhs, x.rhs)
    } else if let Some(x) = op.get::<llvm::AndOp>() {
        (ReduceKind::And, x.lhs, x.rhs)
    } else if let Some(x) = op.get::<llvm::OrOp>() {
        (ReduceKind::Or, x.lhs, x.rhs)
    } else if let Some(x) = op.get::<llvm::XOrOp>() {
        (ReduceKind::Xor, x.lhs, x.rhs)
    } else if let Some(x) = op.get::<llvm::UMinOp>() {
        (ReduceKind::UMin, x.a, x.b)
    } else if let Some(x) = op.get::<llvm::UMaxOp>() {
        (ReduceKind::UMax, x.a, x.b)
    } else if let Some(x) = op.get::<llvm::SMinOp>() {
        (ReduceKind::SMin, x.a, x.b)
    } else if let Some(x) = op.get::<llvm::SMaxOp>() {
        (ReduceKind::SMax, x.a, x.b)
    } else {
        return None;
    })
}

/// 回边值 `n` 是从累加器 `a` 起、同一种归约运算串起来的链（`((a ⊕ x) ⊕ y) ⊕ z`，每环只有下一环用）：
/// （种类，链上另一边的各项，用到累加器的链底 op）
fn red_chain(ssa: &SsaCfg<'_>, a: ValueId, n: ValueId) -> Option<(ReduceKind, Vec<ValueId>, OpId)> {
    let top = ssa.value(n).defining_op()?;
    let (kind, _, _) = red_kind(ssa, top)?;
    let mut items = Vec::new();
    let mut cur = top;
    for _ in 0..8 {
        let (k, x, y) = red_kind(ssa, cur)?;
        if k != kind {
            return None;
        }
        if x == a || y == a {
            let other = if x == a { y } else { x };
            if other == a {
                return None;
            }
            items.push(other);
            return Some((kind, items, cur));
        }
        // 往下走的一环：同一种运算、只给这一环用
        let link = |v: ValueId| {
            ssa.value(v).defining_op().filter(|&d| ssa.value(v).uses().len() == 1 && red_kind(ssa, d).is_some_and(|(k2, ..)| k2 == kind))
        };
        let (next, other) = match (link(x), link(y)) {
            (Some(d), _) => (d, y),
            (None, Some(d)) => (d, x),
            _ => return None,
        };
        items.push(other);
        cur = next;
    }
    None
}

/// 浮点有序归约的一步：照原来的 fadd / fmul（保留它的 fastmath 标志）。只换结合顺序之外的东西都不动：
/// 交换两边在 IEEE 下逐位相同，所以累加器放左边即可
fn ordered_step(b: &mut Build<'_, '_>, o: OpId, acc: ValueId, x: ValueId, at: At) -> ValueId {
    let res = mlircontext::IntoStatic::into_static(b.ssa.value(acc).ty().clone());
    if let Some(f) = b.ssa.op(o).get::<llvm::FAddOp>() {
        return b.value(&llvm::FAddOp { lhs: acc, rhs: x, res, ..f }, at);
    }
    let f = b.ssa.op(o).get::<llvm::FMulOp>().expect("有序归约是 fadd / fmul");
    b.value(&llvm::FMulOp { lhs: acc, rhs: x, res, ..f }, at)
}

/// 归约种类对应的按道运算
fn red_op(kind: ReduceKind) -> VecOp {
    match kind {
        ReduceKind::Add => VecOp::Add,
        ReduceKind::Mul => VecOp::Mul,
        ReduceKind::And => VecOp::And,
        ReduceKind::Or => VecOp::Or,
        ReduceKind::Xor => VecOp::Xor,
        ReduceKind::SMax => VecOp::SMax,
        ReduceKind::SMin => VecOp::SMin,
        ReduceKind::UMax => VecOp::UMax,
        ReduceKind::UMin => VecOp::UMin,
    }
}

/// 累加器 `acc` 与 `x` 按道归约一步
fn red_apply(b: &mut Build<'_, '_>, kind: ReduceKind, acc: ValueId, x: ValueId, at: At) -> ValueId {
    let res = mlircontext::IntoStatic::into_static(b.ssa.value(acc).ty().clone());
    match kind {
        ReduceKind::Add => b.value(&llvm::AddOp { lhs: acc, rhs: x, res, ..Default::default() }, at),
        ReduceKind::Mul => b.value(&llvm::MulOp { lhs: acc, rhs: x, res, ..Default::default() }, at),
        ReduceKind::And => b.value(&llvm::AndOp { lhs: acc, rhs: x, res, ..Default::default() }, at),
        ReduceKind::Or => b.value(&llvm::OrOp { lhs: acc, rhs: x, res, ..Default::default() }, at),
        ReduceKind::Xor => b.value(&llvm::XOrOp { lhs: acc, rhs: x, res, ..Default::default() }, at),
        ReduceKind::SMax => b.value(&llvm::SMaxOp { a: acc, b: x, res, ..Default::default() }, at),
        ReduceKind::SMin => b.value(&llvm::SMinOp { a: acc, b: x, res, ..Default::default() }, at),
        ReduceKind::UMax => b.value(&llvm::UMaxOp { a: acc, b: x, res, ..Default::default() }, at),
        ReduceKind::UMin => b.value(&llvm::UMinOp { a: acc, b: x, res, ..Default::default() }, at),
    }
}

/// 向量 `v` 横向归约成 `ty` 型标量
fn reduce(b: &mut Build<'_, '_>, kind: ReduceKind, v: ValueId, res: Type<'static>, at: At) -> ValueId {
    // 只交错时累加器本来就是标量
    if crate::alias::fixed_vector(b.ssa.value(v).ty()).is_none() {
        return v;
    }
    match kind {
        ReduceKind::Add => b.value(&llvm::VectorReduceAddOp { in_: v, res, ..Default::default() }, at),
        ReduceKind::Mul => b.value(&llvm::VectorReduceMulOp { in_: v, res, ..Default::default() }, at),
        ReduceKind::And => b.value(&llvm::VectorReduceAndOp { in_: v, res, ..Default::default() }, at),
        ReduceKind::Or => b.value(&llvm::VectorReduceOrOp { in_: v, res, ..Default::default() }, at),
        ReduceKind::Xor => b.value(&llvm::VectorReduceXorOp { in_: v, res, ..Default::default() }, at),
        ReduceKind::SMax => b.value(&llvm::VectorReduceSMaxOp { in_: v, res, ..Default::default() }, at),
        ReduceKind::SMin => b.value(&llvm::VectorReduceSMinOp { in_: v, res, ..Default::default() }, at),
        ReduceKind::UMax => b.value(&llvm::VectorReduceUMaxOp { in_: v, res, ..Default::default() }, at),
        ReduceKind::UMin => b.value(&llvm::VectorReduceUMinOp { in_: v, res, ..Default::default() }, at),
    }
}

/// 归约的单位元（`w` 位，按无符号的位）
fn identity(kind: ReduceKind, w: u32) -> u64 {
    let all = if w >= 64 { u64::MAX } else { (1u64 << w) - 1 };
    match kind {
        ReduceKind::Add | ReduceKind::Or | ReduceKind::Xor | ReduceKind::UMax => 0,
        ReduceKind::Mul => 1,
        ReduceKind::And | ReduceKind::UMin => all,
        // smax 的单位元是最小的有符号数，smin 是最大的
        ReduceKind::SMax => 1u64 << (w - 1),
        ReduceKind::SMin => all >> 1,
    }
}

/// `vector<vf x t>`
fn vector_ty(t: &Type<'_>, vf: u64) -> Type<'static> {
    if vf == 1 {
        return mlircontext::IntoStatic::into_static(t.clone());
    }
    mlirformat::Cursor::fixed_type(&alloc::format!("vector<{vf}x{t}>"))
}

/// `ty` 型整数常量（按无符号的位给）
fn int_const(b: &mut Build<'_, '_>, ty: &Type<'static>, v: i64, at: At) -> ValueId {
    b.value(&llvm::ConstantOp { value: Attribute::Int { lit: Str::from(alloc::format!("{v}")), ty: Some(ty.clone()) }, res: ty.clone(), ..Default::default() }, at)
}

/// 标量 `s` 铺满 `vt` 的各道（insertelement 进第 0 道再 shufflevector 全取第 0 道）
fn splat(b: &mut Build<'_, '_>, s: ValueId, vt: &Type<'static>, at: At) -> ValueId {
    if crate::alias::fixed_vector(vt).is_none() {
        return s;
    }
    let p = b.value(&llvm::PoisonOp { res: vt.clone(), ..Default::default() }, at);
    let zero = int_const(b, &Type::int(64), 0, at);
    let v = b.value(&llvm::InsertElementOp { vector: p, value: s, position: zero, res: vt.clone(), ..Default::default() }, at);
    let n = lanes_of(vt);
    let mask = Attribute::DenseArray { ty: Type::int(32), values: (0..n).map(|_| Str::from("0")).collect::<Vec<_>>().into_boxed_slice() };
    b.value(&llvm::ShuffleVectorOp { v1: v, v2: v, mask, res: vt.clone(), ..Default::default() }, at)
}

/// 各道都是 `c`（`w` 位）的 `vt` 向量：全 0 用 llvm.mlir.zero，否则铺满
fn splat_const(b: &mut Build<'_, '_>, ty: &Type<'static>, vt: &Type<'static>, c: u64, w: u32, at: At) -> ValueId {
    if c == 0 && crate::alias::fixed_vector(vt).is_some() {
        return b.value(&llvm::ZeroOp { res: vt.clone(), ..Default::default() }, at);
    }
    let x = if w >= 64 { c as i64 } else { ((c << (64 - w)) as i64) >> (64 - w) };
    let s = int_const(b, ty, x, at);
    splat(b, s, vt, at)
}

/// `vector<N x T>` 的 N
fn lanes_of(vt: &Type<'_>) -> u64 {
    crate::alias::fixed_vector(vt).map_or(1, |(n, _)| n)
}

/// 指针 `p` 加 `d` 字节
fn byte_gep(b: &mut Build<'_, '_>, p: ValueId, d: i64, at: At) -> ValueId {
    if d == 0 {
        return p;
    }
    let res = b.ty(p);
    b.value(
        &llvm::GEPOp {
            base: p,
            raw_constant_indices: Attribute::DenseArray { ty: Type::int(32), values: vec![Str::from(alloc::format!("{d}"))].into_boxed_slice() },
            elem_type: Attribute::Type(Type::int(8)),
            res,
            ..Default::default()
        },
        at,
    )
}

/// 谓词两边对调
fn swap(p: ICmpPredicate) -> ICmpPredicate {
    use ICmpPredicate as P;
    match p {
        P::Eq => P::Eq,
        P::Ne => P::Ne,
        P::Ult => P::Ugt,
        P::Ugt => P::Ult,
        P::Ule => P::Uge,
        P::Uge => P::Ule,
        P::Slt => P::Sgt,
        P::Sgt => P::Slt,
        P::Sle => P::Sge,
        P::Sge => P::Sle,
    }
}

/// 谓词取反
fn invert(p: ICmpPredicate) -> ICmpPredicate {
    use ICmpPredicate as P;
    match p {
        P::Eq => P::Ne,
        P::Ne => P::Eq,
        P::Ult => P::Uge,
        P::Uge => P::Ult,
        P::Ule => P::Ugt,
        P::Ugt => P::Ule,
        P::Slt => P::Sge,
        P::Sge => P::Slt,
        P::Sle => P::Sgt,
        P::Sgt => P::Sle,
    }
}

#[cfg(test)]
mod tests {
    use mlircontext::Context;
    use mlirformat::{dialect, Dialects};

    use super::*;
    use crate::PassManager;

    fn run(src: &str) -> String {
        let mut ds = Dialects::new();
        ds.add(dialect!(Builtin));
        ds.add(dialect!(Llvm));
        let mut ctx = Context::new();
        ds.declare_traits(&mut ctx);
        let mut ssa = ds.parse(&ctx, src, &crate::test_exec()).unwrap();
        PassManager::new().add(LoopVectorize::aarch64()).run(PassCx::new(&ctx, &ds), &mut ssa, &crate::test_exec()).unwrap();
        ds.print(&ctx, &ssa, false, &crate::test_exec())
    }

    /// 切片迭代器上的 u64 求和（`for w in words(d) { s = s.wrapping_add(w) }` 读合并后的样子）：
    /// VF = 2、IC = 2，向量循环每圈读 2 × vector<2xi64>，收尾 vector.reduce.add，原循环留作余数循环
    #[test]
    fn sum_u64_slice() {
        let src = r#"llvm.func @f(%p: !llvm.ptr, %e: !llvm.ptr) -> i64 {
  %c0 = llvm.mlir.constant(0 : i64) : i64
  llvm.br ^bb1(%p, %c0 : !llvm.ptr, i64)
^bb1(%q: !llvm.ptr, %s: i64):
  %done = llvm.icmp "eq" %q, %e : !llvm.ptr
  llvm.cond_br %done, ^bb3, ^bb2
^bb2:
  %x = llvm.load %q {alignment = 1 : i64} : !llvm.ptr -> i64
  %s2 = llvm.add %s, %x : i64
  %q2 = llvm.getelementptr %q[8] : (!llvm.ptr) -> !llvm.ptr, i8
  llvm.br ^bb1(%q2, %s2 : !llvm.ptr, i64)
^bb3:
  llvm.return %s : i64
}
"#;
        let got = run(src);
        assert!(got.contains("-> vector<2xi64>") && got.contains("llvm.intr.vector.reduce.add"), "{got}");
        assert_eq!(got.matches("llvm.load").count(), 3, "两个整向量读 + 余数循环的标量读：{got}");
    }

    /// 整数下标：`for i in 0..n { s += a[i] * a[i + 3] }`（i32）：VF = 4，按 base[i] 重算地址读整向量
    #[test]
    fn int_index() {
        let src = r#"llvm.func @f(%a: !llvm.ptr, %n: i64) -> i32 {
  %c0 = llvm.mlir.constant(0 : i64) : i64
  %z = llvm.mlir.constant(0 : i32) : i32
  llvm.br ^bb1(%c0, %z : i64, i32)
^bb1(%i: i64, %s: i32):
  %go = llvm.icmp "ult" %i, %n : i64
  llvm.cond_br %go, ^bb2, ^bb3
^bb2:
  %p = llvm.getelementptr %a[%i] : (!llvm.ptr, i64) -> !llvm.ptr, i32
  %x = llvm.load %p {alignment = 4 : i64} : !llvm.ptr -> i32
  %c3 = llvm.mlir.constant(3 : i64) : i64
  %i3 = llvm.add %i, %c3 : i64
  %p3 = llvm.getelementptr %a[%i3] : (!llvm.ptr, i64) -> !llvm.ptr, i32
  %y = llvm.load %p3 {alignment = 4 : i64} : !llvm.ptr -> i32
  %m = llvm.mul %x, %y : i32
  %s2 = llvm.add %s, %m : i32
  %c1 = llvm.mlir.constant(1 : i64) : i64
  %i1 = llvm.add %i, %c1 : i64
  llvm.br ^bb1(%i1, %s2 : i64, i32)
^bb3:
  llvm.return %s : i32
}
"#;
        let got = run(src);
        assert!(got.contains("-> vector<4xi32>") && got.contains("llvm.intr.vector.reduce.add"), "{got}");
    }

    /// 进入块以 cond_br 结尾（先判 p == e 再进循环）、没有专门的前置块：先补前置块再向量化
    #[test]
    fn guarded_entry() {
        let src = r#"llvm.func @f(%p: !llvm.ptr, %e: !llvm.ptr) -> i64 {
  %c0 = llvm.mlir.constant(0 : i64) : i64
  %empty = llvm.icmp "eq" %p, %e : !llvm.ptr
  llvm.cond_br %empty, ^bb3(%c0 : i64), ^bb1(%p, %c0 : !llvm.ptr, i64)
^bb1(%q: !llvm.ptr, %s: i64):
  %done = llvm.icmp "eq" %q, %e : !llvm.ptr
  llvm.cond_br %done, ^bb3(%s : i64), ^bb2
^bb2:
  %x = llvm.load %q {alignment = 1 : i64} : !llvm.ptr -> i64
  %s2 = llvm.xor %s, %x : i64
  %q2 = llvm.getelementptr %q[8] : (!llvm.ptr) -> !llvm.ptr, i8
  llvm.br ^bb1(%q2, %s2 : !llvm.ptr, i64)
^bb3(%r: i64):
  llvm.return %r : i64
}
"#;
        let got = run(src);
        assert!(got.contains("llvm.intr.vector.reduce.xor"), "{got}");
    }

    /// u64 连乘：aarch64 没有 64 位向量乘，只交错不向量化（4 个标量累加器，收尾相乘），不出向量
    #[test]
    fn mul_u64_interleave_only() {
        let src = r#"llvm.func @f(%p: !llvm.ptr, %e: !llvm.ptr) -> i64 {
  %c1 = llvm.mlir.constant(1 : i64) : i64
  llvm.br ^bb1(%p, %c1 : !llvm.ptr, i64)
^bb1(%q: !llvm.ptr, %s: i64):
  %done = llvm.icmp "eq" %q, %e : !llvm.ptr
  llvm.cond_br %done, ^bb3, ^bb2
^bb2:
  %x = llvm.load %q {alignment = 1 : i64} : !llvm.ptr -> i64
  %y = llvm.or %x, %c1 : i64
  %s2 = llvm.mul %s, %y : i64
  %q2 = llvm.getelementptr %q[8] : (!llvm.ptr) -> !llvm.ptr, i8
  llvm.br ^bb1(%q2, %s2 : !llvm.ptr, i64)
^bb3:
  llvm.return %s : i64
}
"#;
        let got = run(src);
        assert!(!got.contains("vector"), "{got}");
        // 4 个累加器的乘法 + 收尾合并 3 次 + 余数循环 1 次
        assert_eq!(got.matches("llvm.mul").count(), 8, "{got}");
    }

    /// f64 求和（有序）：读与乘按道做（vector<2xf64>），累加逐道按原序 fadd，不出 vector.reduce
    #[test]
    fn fsum_ordered() {
        let src = r#"llvm.func @f(%p: !llvm.ptr, %e: !llvm.ptr, %k: f64) -> f64 {
  %z = llvm.mlir.constant(0.0 : f64) : f64
  llvm.br ^bb1(%p, %z : !llvm.ptr, f64)
^bb1(%q: !llvm.ptr, %s: f64):
  %done = llvm.icmp "eq" %q, %e : !llvm.ptr
  llvm.cond_br %done, ^bb3, ^bb2
^bb2:
  %x = llvm.load %q {alignment = 8 : i64} : !llvm.ptr -> f64
  %y = llvm.fmul %x, %k : f64
  %s2 = llvm.fadd %s, %y : f64
  %q2 = llvm.getelementptr %q[8] : (!llvm.ptr) -> !llvm.ptr, i8
  llvm.br ^bb1(%q2, %s2 : !llvm.ptr, f64)
^bb3:
  llvm.return %s : f64
}
"#;
        let got = run(src);
        assert!(got.contains("llvm.fmul") && got.contains(": vector<2xf64>") && !got.contains("vector.reduce"), "{got}");
        // 向量循环 2 套 × 2 道 = 4 次逐道 fadd，加余数循环 1 次
        assert_eq!(got.matches("llvm.fadd").count(), 5, "{got}");
    }

    /// 除以常量（没有 VecOp 的纯运算）：只交错，向量循环里 udiv 抄 4 份，加余数循环 1 份
    #[test]
    fn udiv_interleave_only() {
        let src = r#"llvm.func @f(%p: !llvm.ptr, %e: !llvm.ptr) -> i64 {
  %c0 = llvm.mlir.constant(0 : i64) : i64
  %c10 = llvm.mlir.constant(10 : i64) : i64
  llvm.br ^bb1(%p, %c0 : !llvm.ptr, i64)
^bb1(%q: !llvm.ptr, %s: i64):
  %done = llvm.icmp "eq" %q, %e : !llvm.ptr
  llvm.cond_br %done, ^bb3, ^bb2
^bb2:
  %x = llvm.load %q {alignment = 1 : i64} : !llvm.ptr -> i64
  %y = llvm.udiv %x, %c10 : i64
  %s2 = llvm.add %s, %y : i64
  %q2 = llvm.getelementptr %q[8] : (!llvm.ptr) -> !llvm.ptr, i8
  llvm.br ^bb1(%q2, %s2 : !llvm.ptr, i64)
^bb3:
  llvm.return %s : i64
}
"#;
        let got = run(src);
        assert!(!got.contains("vector"), "{got}");
        assert_eq!(got.matches("llvm.udiv").count(), 5, "{got}");
    }

    /// 归约链 `s = (s + a) + b`（sext_zext 的样子）：重排成 `s += a + b`，向量化
    #[test]
    fn add_chain() {
        let src = r#"llvm.func @f(%p: !llvm.ptr, %e: !llvm.ptr) -> i64 {
  %c0 = llvm.mlir.constant(0 : i64) : i64
  llvm.br ^bb1(%p, %c0 : !llvm.ptr, i64)
^bb1(%q: !llvm.ptr, %s: i64):
  %done = llvm.icmp "eq" %q, %e : !llvm.ptr
  llvm.cond_br %done, ^bb3, ^bb2
^bb2:
  %x = llvm.load %q {alignment = 8 : i64} : !llvm.ptr -> i64
  %y = llvm.xor %x, %c0 : i64
  %t = llvm.add %s, %x : i64
  %s2 = llvm.add %t, %y : i64
  %q2 = llvm.getelementptr %q[8] : (!llvm.ptr) -> !llvm.ptr, i8
  llvm.br ^bb1(%q2, %s2 : !llvm.ptr, i64)
^bb3:
  llvm.return %s : i64
}
"#;
        let got = run(src);
        assert!(got.contains("llvm.intr.vector.reduce.add"), "{got}");
    }

    /// 步长读（每圈前进 3 字节、读 1 字节，stride_load 的样子）：不能向量化，只交错，每份地址各加 3 字节
    #[test]
    fn strided_interleave() {
        let src = r#"llvm.func @f(%p: !llvm.ptr, %e: !llvm.ptr) -> i64 {
  %c0 = llvm.mlir.constant(0 : i64) : i64
  llvm.br ^bb1(%p, %c0 : !llvm.ptr, i64)
^bb1(%q: !llvm.ptr, %s: i64):
  %done = llvm.icmp "uge" %q, %e : !llvm.ptr
  llvm.cond_br %done, ^bb3, ^bb2
^bb2:
  %x = llvm.load %q {alignment = 1 : i64} : !llvm.ptr -> i8
  %w = llvm.zext %x : i8 to i64
  %s2 = llvm.add %s, %w : i64
  %q2 = llvm.getelementptr %q[3] : (!llvm.ptr) -> !llvm.ptr, i8
  llvm.br ^bb1(%q2, %s2 : !llvm.ptr, i64)
^bb3:
  llvm.return %s : i64
}
"#;
        let got = run(src);
        assert!(!got.contains("vector"), "{got}");
        assert_eq!(got.matches("llvm.load").count(), 5, "{got}");
    }

    /// 不变（保守）：循环里有写，v1 不做
    #[test]
    fn store_in_loop_kept() {
        let src = r#"llvm.func @f(%p: !llvm.ptr, %e: !llvm.ptr, %o: !llvm.ptr) -> i64 {
  %c0 = llvm.mlir.constant(0 : i64) : i64
  llvm.br ^bb1(%p, %c0 : !llvm.ptr, i64)
^bb1(%q: !llvm.ptr, %s: i64):
  %done = llvm.icmp "eq" %q, %e : !llvm.ptr
  llvm.cond_br %done, ^bb3, ^bb2
^bb2:
  %x = llvm.load %q : !llvm.ptr -> i64
  %s2 = llvm.add %s, %x : i64
  llvm.store %s2, %o : i64, !llvm.ptr
  %q2 = llvm.getelementptr %q[8] : (!llvm.ptr) -> !llvm.ptr, i8
  llvm.br ^bb1(%q2, %s2 : !llvm.ptr, i64)
^bb3:
  llvm.return %s : i64
}
"#;
        let got = run(src);
        assert!(!got.contains("vector"), "{got}");
    }
}
