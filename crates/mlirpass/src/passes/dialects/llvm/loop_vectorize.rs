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
//! VF = 向量位宽 / 算式里最宽的道宽，IC 至多 4、累加器（128 位子向量）至多 [`MAX_ACCUMULATORS`] 个。目标没有对应的向量指令时（`i64` 乘、`u128` 乘法取高半）照 LLVM
//! 只交错不向量化：VF = 1、IC = 4 个标量累加器（打断乘法 / 加法的依赖链），收尾逐个合并。
//!
//! AArch64 上（[`Mode::Lanes`]；原试验开关 MLIRUNO_EXP_LANEDIV，统筹 12 轮 A/B op_sdiv_const 0.845，已转默认）：算式里只有 `i64` 除 / 取余常量没有向量指令时，除法按道做标量、结果
//! `insertelement` 拼成向量，其余的加减与累加走向量（同 LLVM 的 scalarize）。标量那边每个元素省下累加的 ALU 运算。

use alloc::vec;
use alloc::vec::Vec;
use core::marker::PhantomData;

use mlircontext::{ApInt, Attribute, BlockId, IdMap, OpId, RegionId, Str, Traits, Type, ValueId};
use mlirformat::ConstQuery;
use mlirformat::dialects::llvm::{self, ICmpPredicate};
use mlirformat::{At, Def, Exec, SsaCfg};

use super::super::super::conversions::Build;


/// 值 `v` 的整数位宽
fn wv(ssa: &SsaCfg<'_>, v: ValueId) -> Option<u32> {
    width_128(ssa.value(v).ty())
}

/// 整数位宽（1..=128）：128 位的只能只交错（VF = 1；目标没有 128 位道的向量运算，问 vector_op 都是否），
/// 如 mul128 的 u128 乘积归约、mulhi64 的 u128 乘取高半——同 LLVM 交错打断依赖链
fn width_128(t: &Type<'_>) -> Option<u32> {
    match t {
        Type::Integer { width, .. } if (1..=128).contains(width) => Some(*width),
        _ => None,
    }
}

/// 值 `v` 的道宽与是否浮点（整数 / f32 / f64）
fn lane_of(ssa: &SsaCfg<'_>, v: ValueId) -> Option<(u32, bool)> {
    let t = ssa.value(v).ty();
    if let Some(w) = width_128(t) {
        return Some((w, false));
    }
    match t {
        Type::Float(mlircontext::FloatKind::F32) => Some((32, true)),
        Type::Float(mlircontext::FloatKind::F64) => Some((64, true)),
        _ => None,
    }
}
use super::licm::ensure_preheader;
use super::loops::{block_in, loops, Cfg, Loop};
use crate::alias::{gep_offset, AliasExp, AliasResult, FuncAlias, LlvmLayout, P64};
use crate::behaviors::{IselTarget, ReduceKind, Reduction, VecOp, WidenTable};
use crate::passes::manager::{isolated_children, run_each};
use crate::{Pass, PassCx, PassError};

/// 留给完全展开的循环：次数不超过这么多、次数 × 循环里的 op 数不超过这么多（llvm-loop-unroll 的缺省上限）
const UNROLL_MAX_TRIP: u64 = 32;
const UNROLL_MAX_OPS: u64 = 600;

/// 向量化时的最大交错数（4 条独立依赖链盖住乘法 4 拍的延迟，同 LLVM AArch64 的最大交错数 4）；只交错（VF = 1）时 4 个标量累加器
const IC_VECTOR: u64 = 4;
/// 向量化时累加器（128 位子向量）的上限：每套子向量多时少交错（u8 读、u64 累加每套 8 个子向量 → 2 套 16 个累加器，
/// 同 LLVM 在 sum_u8 上的选择；AArch64 有 32 个向量寄存器）
const MAX_ACCUMULATORS: u64 = 16;
const IC_SCALAR: u64 = 4;

/// 循环向量化；目标由类型参数 `T` 定（静态派发），见 [`LoopVectorize::aarch64`] / [`LoopVectorize::x86`]
pub struct LoopVectorize {
    target: Target,
    /// 本 pass 自己的试验开关，建 pass 时读一次
    exp: Exp,
    /// 别名层的试验开关（[`AliasExp`]），建 pass 时读一次
    alias: AliasExp,
    /// 各逐元素 op 怎么换成向量版（行为表，op 自己实现）
    widen: WidenTable,
}

/// 本 pass 的试验开关
#[derive(Clone, Copy)]
struct Exp {
    /// MLIRUNO_EXP_ICEXT（见 [`Plan::budget_ic`]）
    icext: bool,
    /// 试 [`Mode::Lanes`]：只给 AArch64（SSE2 没有把通用寄存器插进第 1 道的指令）
    lanediv: bool,
    /// MLIRUNO_EXP_VLOOPCNT（见 [`Plan::trip_count`]）
    vloopcnt: bool,
}

/// 循环怎么向量化
#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    /// 算式里每个 op 都有向量指令
    Vector,
    /// 没有向量指令的 `i64` 除 / 取余按道做标量再拼成向量，其余同 `Vector`
    Lanes,
    /// 只交错（VF = 1）
    Scalar,
}

#[derive(Clone, Copy)]
enum Target {
    Aarch64,
    X86,
}

impl LoopVectorize {
    /// AArch64（NEON，128 位）
    pub fn aarch64() -> Self {
        Self::new(Target::Aarch64)
    }

    /// x86-64（SSE2，128 位）
    pub fn x86() -> Self {
        Self::new(Target::X86)
    }

    fn new(target: Target) -> Self {
        let exp = Exp {
            icext: std::env::var_os("MLIRUNO_EXP_ICEXT").is_some(),
            lanediv: matches!(target, Target::Aarch64),
            vloopcnt: std::env::var_os("MLIRUNO_EXP_VLOOPCNT").is_some(),
        };
        Self { target, exp, alias: AliasExp::read(), widen: WidenTable::upstream() }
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
                Target::Aarch64 => vectorize_region::<super::super::super::conversions::Aarch64>(cx, ssa, op, r, &self.widen, self.exp, self.alias),
                Target::X86 => vectorize_region::<super::super::super::conversions::X86>(cx, ssa, op, r, &self.widen, self.exp, self.alias),
            }
        }
        Ok(())
    }
}

/// 逐个最内层循环试；改了一个就重算 CFG（新块、改了前置块）
fn vectorize_region<T: IselTarget>(cx: PassCx<'_>, ssa: &mut SsaCfg<'_>, func: OpId, r: RegionId, widen: &WidenTable, exp: Exp, alias: AliasExp) {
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
            mixed_mul_to_signed::<T>(cx, ssa, &cfg, l);
            narrow_mul::<T>(cx, ssa, &cfg, l);
            let plan = |mode: Mode| Plan::<T>::analyze(cx, widen, ssa, func, &cfg, r, l, mode, exp, alias);
            if let Some(plan) = plan(Mode::Vector).or_else(|| exp.lanediv.then(|| plan(Mode::Lanes))?).or_else(|| plan(Mode::Scalar)) {
                // 次数是小常量、整个展开也不大的循环留给 llvm-loop-unroll 整个展开（同 LLVM：完全展开在循环向量化之前）；
                // 向量化后它成了向量循环 + 余数循环，展开不了，数组也就留在栈上（sha1 的 `words = [0u32; 16]` 与填它的循环）
                if plan.const_trip(ssa).is_some_and(|n| n <= UNROLL_MAX_TRIP && n.saturating_mul(plan.body_ops(ssa)) <= UNROLL_MAX_OPS) {
                    continue;
                }
                plan.build(cx, ssa, exp.vloopcnt);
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

struct Plan<'w, T> {
    widen: &'w WidenTable,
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
    /// 各个读写每圈地址前进的字节数
    advance: IdMap<OpId, i64>,
    /// 要在运行时查不重叠的（写，另一个读写）
    checks: Vec<(OpId, OpId)>,
    /// 步长读：逐道读标量拼成整向量
    gathers: Vec<OpId>,
    /// 步长读里成对的交错访问（同一基址、步长两个元素、组内偏移 0 与 1 两个读都在）：成员 → 组内偏移 k。
    /// 按整向量读两次、shufflevector 取偶 / 奇道（同 LLVM 的交错访问组；选指令成 uzp1 / uzp2）
    pairs: IdMap<OpId, u64>,
    /// 步长读里同一个结构体的几个字段（同一基址、同一步长 S 字节、同一个元素；字段宽度可不同、中间可有空隙，同 LLVM 带间隙的交错访问组）：
    /// 成员 →（字段相对组起点的字节偏移，组跨的字节数：组起点到最后一个字段的末尾）。VF 道按字节整块读（16 字节一个，最后一个
    /// 与前一个重叠、恰好止于最后一道最后一个字段的末尾，不多读界外），每个字段按字节 shufflevector 挑到各道再 bitcast
    bytes: IdMap<OpId, (i64, i64)>,
    /// 当数据用的整数归纳变量（加常量）：向量循环里按道建 <i, i+s, …>（[`Plan::iv_parts`]）
    iv_data: Vec<ValueId>,
    vf: u64,
    ic: u64,
    /// 只交错不向量化（不问目标的向量指令）
    scalar: bool,
    /// [`Mode::Lanes`] 时按道做标量的 op：除 / 取余，与只给它们用的读；别的模式为 `None`
    laned: Option<Vec<OpId>>,
    _t: PhantomData<fn() -> T>,
}

impl<'w, T: IselTarget> Plan<'w, T> {
    #[allow(clippy::too_many_arguments)]
    fn analyze(cx: PassCx<'_>, widen: &'w WidenTable, ssa: &SsaCfg<'_>, func: OpId, cfg: &Cfg, r: RegionId, l: &Loop, mode: Mode, exp: Exp, alias: AliasExp) -> Option<Self> {
        let scalar = mode == Mode::Scalar;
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
        let layout = LlvmLayout::<P64>::new();
        let mut roles = Vec::with_capacity(args.len());
        let mut terms: Vec<Vec<ValueId>> = Vec::new();
        for (i, &a) in args.iter().enumerate() {
            let n = next[i];
            let role = if let Some(c) = ssa.value(n).defining::<llvm::AddOp>().filter(|x| x.lhs == a || x.rhs == a).and_then(|x| ssa.const_u64(if x.lhs == a { x.rhs } else { x.lhs })) {
                let w = wv(ssa, a)?;
                let c = if w >= 64 { c as i64 } else { ((c << (64 - w)) as i64) >> (64 - w) };
                Role::Iv(Step::Int(c))
            } else if let Some(g) = ssa.value(n).defining::<llvm::GEPOp>().filter(|g| g.base == a) {
                Role::Iv(Step::Ptr(gep_offset(ssa, &g, &layout)?))
            } else {
                let o = ssa.value(n).defining_op()?;
                // 累加器在循环里只给更新用；循环头的出口边把它传出循环也行（剩下的圈由原循环算完，传出的值照样对）
                let exit_use = |u: &mlirformat::Use| u.op == ht && u.index > 0;
                let a_uses_ok = ssa.value(a).uses().iter().all(|u| u.op == o || exit_use(u) || !in_loop_op(ssa, r, &blocks, u.op));
                let n_uses_ok = ssa.value(n).uses().iter().all(|u| u.op == ssa.block(lb).last_op().unwrap_or(o) || !in_loop_op(ssa, r, &blocks, u.op));
                if let Some((Reduction::Ordered, x, y)) = widen.reduction(ssa, o) {
                    let other = if x == a { y } else if y == a { x } else { return None };
                    if other == a || !a_uses_ok || !n_uses_ok || lane_of(ssa, a).is_none() {
                        return None;
                    }
                    roles.push(Role::Ord(o, other));
                    continue;
                }
                // 同一种可交换、可结合的整数运算串起来、最底下一环用到累加器（整数运算按模算，重排结果不变）
                let (kind, items, bottom) = red_chain(widen, ssa, a, n)?;
                // 累加器在循环里只给链底这一环用；更新的结果在循环里只传回循环头
                let a_ok = ssa.value(a).uses().iter().all(|u| u.op == bottom || exit_use(u) || !in_loop_op(ssa, r, &blocks, u.op));
                // 只交错（VF = 1）时累加器照原类型复制 IC 份，宽度不限：128 位整数的乘积归约（mul128）也打断依赖链，同 LLVM
                let wide_ok = scalar && ssa.value(a).ty().int_width().is_some_and(|(w, _)| w == 128);
                if !a_ok || !n_uses_ok || (wv(ssa, a).is_none() && !wide_ok) {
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
            (None, Some(i)) if !in_loop(cmp.lhs) => (cmp.predicate.swapped(), i, cmp.lhs),
            _ => return None,
        };
        if !stay_true {
            pred = pred.inverse();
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
                // 登记了 Widen 但这个实例做不了向量版的（i64 除以常量等）也照抄
                if !widen.covers(ssa, o) || widen.lanes(ssa, o).is_none() {
                    pure.push(o);
                }
            }
        }
        let mut plan = Self {
            widen,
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
            checks: Vec::new(),
            gathers: Vec::new(),
            pairs: IdMap::default(),
            bytes: IdMap::default(),
            iv_data: Vec::new(),
            vf: 0,
            ic: if scalar { IC_SCALAR } else { IC_VECTOR },
            scalar,
            laned: (mode == Mode::Lanes).then(Vec::new),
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
                // 项是各道不同的值、循环外的值，或整数归纳变量本身（`s += i`：按道建步长向量 <i, i+s, …>，见 iv_parts；
                // 不能当循环外的值铺满——那会用到原循环头的块参数，向量化后它不支配向量循环）；地址当数据用的不做
                for x in plan.terms[t].clone() {
                    match plan.classify(ssa, r, x, &mut lanes)? {
                        Cls::Varying | Cls::Uniform => {}
                        Cls::Idx(..) => plan.iv_as_data(ssa, x, &mut lanes)?,
                        Cls::Addr { .. } => return None,
                    }
                }
            }
            if let Role::Ord(_, other) = plan.roles[i] {
                // 有序累加是串行的，只交错没有好处
                if scalar {
                    return None;
                }
                lanes.push(lane_of(ssa, args[i])?.0);
                if !matches!(plan.classify(ssa, r, other, &mut lanes)?, Cls::Varying | Cls::Uniform) {
                    return None;
                }
            }
        }
        // 写：先逐个排进去；再看向量循环里会执行的每对"写 × 其余读写"：别名层证明不重叠、或同一个地址值
        // （同一圈先读后写）就行；否则在次数检查里加运行时检查（两边在剩下的圈里碰到的字节区间不重叠，同 LLVM memcheck）
        let mut stores: Vec<OpId> = Vec::new();
        for &b in &plan.blocks {
            stores.extend(ssa.block(b).ops().filter(|&o| ssa.op(o).is::<llvm::StoreOp>()));
        }
        for &st in &stores {
            plan.store(ssa, r, st, &mut lanes)?;
        }
        if !stores.is_empty() {
            let fa = FuncAlias::<P64>::new(ssa, func, r, alias);
            let addr = |o: OpId| ssa.op(o).get::<llvm::StoreOp>().map(|s| s.addr).or_else(|| ssa.op(o).get::<llvm::LoadOp>().map(|l| l.addr));
            let mem: Vec<OpId> = plan.order.iter().copied().filter(|&o| addr(o).is_some()).collect();
            for (i, &st) in stores.iter().enumerate() {
                let sa = cx.dialects().mem_access(cx.ctx(), ssa, st)?;
                for &m in &mem {
                    // 写 × 写只看一次
                    if m == st || (ssa.op(m).is::<llvm::StoreOp>() && stores[..i].contains(&m)) || (addr(m) == addr(st) && ssa.op(m).is::<llvm::LoadOp>()) {
                        continue;
                    }
                    let ma = cx.dialects().mem_access(cx.ctx(), ssa, m)?;
                    if sa.iter().all(|x| ma.iter().all(|y| fa.alias(ssa, x, y) == AliasResult::No)) {
                        continue;
                    }
                    // 运行时检查要两边地址都随圈数单调前进
                    let fwd = |o: OpId| plan.advance.get(&o).is_some_and(|&a| a > 0);
                    if !fwd(st) || !fwd(m) {
                        return None;
                    }
                    plan.checks.push((st, m));
                }
            }
        }
        if stores.is_empty() && !plan.roles.iter().any(|x| matches!(x, Role::Red(..) | Role::Ord(..))) {
            return None;
        }
        let widest = lanes.iter().copied().max()?;
        if scalar {
            plan.vf = 1;
            return Some(plan);
        }
        // VF 按最窄的道定（同 LLVM 取最窄类型的做法）：道宽 w 的值拆成 w / 最窄 个 128 位的子向量（u8 读、u64 累加：
        // 一次读 16 字节，累加器 8 个 <2xi64>）；子向量多时不再交错，免得累加器太多
        let narrowest = lanes.iter().copied().filter(|&w| w > 1).min()?;
        let vf = u64::from(T::VECTOR_BITS / narrowest);
        if vf < 2 {
            return None;
        }
        let max_sub = u64::from(widest / narrowest);
        plan.vf = vf;
        plan.ic = IC_VECTOR.min(MAX_ACCUMULATORS / max_sub).max(1);
        // 逐道拼的按子向量各拼一个（每个子向量都是 128 位整向量，选指令的放道规则认得）
        // 变宽的只做整数扩展（逐级取半再扩展一倍）、窄整数转宽浮点（先扩展再同宽转换）与 f32 → f64（取半再 fpext）；
        // 变窄的只做 f64 → f32（两个子向量各 fptrunc 再拼）
        for &o in &plan.order {
            let op = ssa.op(o);
            let (Some(&res), Some(&x)) = (op.results().first(), op.operands().first()) else { continue };
            // select 的条件要来自同宽的比较（子向量一一对应），或各道相同
            if let Some(sel) = op.get::<llvm::SelectOp>() {
                let same = match plan.cls.get(&sel.condition) {
                    Some(Cls::Varying) => {
                        let cmp_lane = ssa.value(sel.condition).defining::<llvm::ICmpOp>().map(|c| c.lhs).or_else(|| ssa.value(sel.condition).defining::<llvm::FCmpOp>().map(|c| c.lhs));
                        cmp_lane.is_some_and(|x| lane_of(ssa, x).map(|x| x.0) == lane_of(ssa, res).map(|x| x.0))
                    }
                    _ => true,
                };
                if !same {
                    return None;
                }
                continue;
            }
            if op.is::<llvm::LoadOp>() || op.is::<llvm::ICmpOp>() || op.is::<llvm::FCmpOp>() {
                continue;
            }
            let (Some((wi, _)), Some((wo, fo))) = (lane_of(ssa, x), lane_of(ssa, res)) else { continue };
            if wi == wo {
                continue;
            }
            // f32 ⇄ f64：一步（目标按窄的一边 32 位道回答）
            if op.is::<llvm::FPExtOp>() || op.is::<llvm::FPTruncOp>() {
                let k = if op.is::<llvm::FPExtOp>() { VecOp::FPExt } else { VecOp::FPTrunc };
                if (wi.min(wo), wi.max(wo)) != (32, 64) || !T::vector_op(k, 32, true) {
                    return None;
                }
                continue;
            }
            let ext = op.is::<llvm::ZExtOp>() || op.is::<llvm::SExtOp>() || op.is::<llvm::UIToFPOp>() || op.is::<llvm::SIToFPOp>();
            if !ext || wi > wo {
                return None;
            }
            let signed = op.is::<llvm::SExtOp>() || op.is::<llvm::SIToFPOp>();
            let step = if signed { VecOp::SExt } else { VecOp::ZExt };
            let mut cw = wi;
            while cw < wo {
                if !T::vector_op(step, cw, false) {
                    return None;
                }
                cw *= 2;
            }
            if fo && !T::vector_op(VecOp::IToF { signed, from: wo }, wo, true) {
                return None;
            }
        }
        // 有逐道拼的读时估一下划不划算（逐道拼每道一条，窄读、少运算的循环拼完反而更慢，如每圈 3 字节读 1 字节求和）
        plan.find_pairs(ssa);
        if !plan.gathers.is_empty() && !plan.gather_pays(ssa) {
            return None;
        }
        if plan.laned.is_some() && !plan.settle_lanes(ssa, r, &lanes) {
            return None;
        }
        plan.budget_ic(ssa, exp.icext);
        Some(plan)
    }

    /// [`Mode::Lanes`] 收尾：确实有按道做的除法、各值都是 64 位整数、没有步长读与写；给除法当操作数的读只给除法用时也按道读。
    /// 除法的操作数只能是这样的读、别的按道做的除法或循环外的值（不从向量里取道：取出来一条，比标量读贵）
    fn settle_lanes(&mut self, ssa: &SsaCfg<'_>, r: RegionId, lanes: &[u32]) -> bool {
        let Some(laned) = &mut self.laned else { return false };
        if laned.is_empty() || lanes.iter().any(|&w| w != 64) || !self.gathers.is_empty() {
            return false;
        }
        if !self.roles.iter().all(|x| matches!(x, Role::Iv(_) | Role::Red(ReduceKind::Add, _))) || self.order.iter().any(|&o| ssa.op(o).is::<llvm::StoreOp>()) {
            return false;
        }
        for &o in &self.order {
            let op = ssa.op(o);
            if op.is::<llvm::LoadOp>() && ssa.value(op.result(0)).uses().iter().all(|u| laned.contains(&u.op) || !in_loop_op(ssa, r, &self.blocks, u.op)) {
                laned.push(o);
            }
        }
        let divs = laned.iter().filter(|&&o| !ssa.op(o).is::<llvm::LoadOp>());
        divs.flat_map(|&o| ssa.op(o).operands()).all(|&x| match self.cls.get(&x) {
            Some(Cls::Varying) => ssa.value(x).defining_op().is_some_and(|d| laned.contains(&d)),
            _ => true,
        })
    }

    /// 按向量寄存器预算收 IC（同 LLVM selectInterleaveCount：可用寄存器 / 每套同时活着的向量值）：每套里累加器（每个归约按
    /// 子向量数）与读出的值（整向量读、逐道拼的读按子向量数）都要活过循环体的大半；宽累加器拆的子向量也算进去
    /// （struct_aos：u64 累加 × 4 道要 2 个子向量，IC 4 时连同各字段的读超过 32 个，溢出到栈上）
    fn budget_ic(&mut self, ssa: &SsaCfg<'_>, icext: bool) {
        if self.vf == 1 {
            return;
        }
        let mut per = 0u64;
        let args = ssa.block(self.header).args().to_vec();
        for (i, &a) in args.iter().enumerate() {
            if matches!(self.roles[i], Role::Red(..)) {
                per += self.sub(lane_of(ssa, a).map_or(64, |(w, _)| w));
            }
        }
        // 试验中（开关 MLIRUNO_EXP_ICEXT）：读出来就被 sext / zext 加宽的，按加宽后的道宽算（加宽后的值也要活到乘加之后）——
        // op_sext_zext 读 i8 / i16、扩到 i64 再乘加，按读的宽度算 IC 取 4，循环里向量寄存器溢出到栈上；LLVM 取 2
        let ext = icext;
        for &o in &self.order {
            // 按道读进通用寄存器的不占向量寄存器
            if ssa.op(o).is::<llvm::LoadOp>() && !self.laned.as_ref().is_some_and(|l| l.contains(&o)) {
                let r = ssa.op(o).result(0);
                let mut w = lane_of(ssa, r).map_or(64, |(w, _)| w);
                if ext {
                    for u in ssa.value(r).uses() {
                        let uo = ssa.op(u.op);
                        if (uo.is::<llvm::SExtOp>() || uo.is::<llvm::ZExtOp>())
                            && let Some((uw, _)) = lane_of(ssa, uo.result(0))
                        {
                            w = w.max(uw);
                        }
                    }
                }
                per += self.sub(w);
            }
        }
        let budget = u64::from(T::VECTOR_REGS);
        self.ic = self.ic.min((budget / per.max(1)).max(1));
    }

    /// 向量循环一圈（VF 个原圈）的指令数粗估是否少于 VF 个原圈：逐道拼的读每道 1 条，整向量读 / 逐元素运算每个子向量 1 条，
    /// 扩展每级按输出子向量数计（最后一级只被 add / sub / mul 用时算 0：选指令并进 uaddw / umlal / umull）；
    /// 原圈每个读、每个非扩展运算 1 条（扩展并进读或运算）
    /// 找成对的交错访问（见 [`Plan::pairs`]）：只认完整的组——两个成员都读，组里每个字节原循环本来就读，
    /// 整向量读不会多读到界外（有空缺的组 LLVM 要留标量尾圈，这里不做）
    fn find_pairs(&mut self, ssa: &SsaCfg<'_>) {
        if self.scalar {
            return;
        }
        // （地址的 gep, 归纳变量, 组号, 元素字节, 元素类型的文本）→ 各成员（op, 组内偏移）
        let mut groups: alloc::collections::BTreeMap<(Option<OpId>, usize, i64, i64, alloc::string::String), Vec<(OpId, u64)>> = alloc::collections::BTreeMap::new();
        for &o in &self.gathers {
            let Some(ld) = ssa.op(o).get::<llvm::LoadOp>() else { continue };
            let Some(Cls::Addr { gep, iv, off }) = self.cls.get(&ld.addr).copied() else { continue };
            let Some(&step) = self.advance.get(&o) else { continue };
            let Some((w, float)) = lane_of(ssa, ssa.op(o).result(0)) else { continue };
            let size = i64::from(w / 8);
            if size == 0 || step != 2 * size || off.rem_euclid(step) % size != 0 || !T::vector_op(VecOp::Shuffle, w, float) {
                continue;
            }
            let k = (off.rem_euclid(step) / size) as u64;
            let ty = alloc::format!("{}", ssa.value(ssa.op(o).result(0)).ty());
            groups.entry((gep, iv, off.div_euclid(step), size, ty)).or_default().push((o, k));
        }
        for members in groups.values() {
            let full = (0..2u64).all(|k| members.iter().any(|&(_, x)| x == k));
            if full {
                for &(o, k) in members {
                    self.pairs.insert(o, k);
                }
            }
        }
        self.find_byte_groups(ssa);
    }

    /// 找按字节整块读的结构体字段组（见 [`Plan::bytes`]）：成对交错之外的步长读，按（gep, 归纳变量, 步长, 元素号）分组，
    /// 组里至少两个字段；字段是 1 / 2 / 4 / 8 字节的整数
    fn find_byte_groups(&mut self, ssa: &SsaCfg<'_>) {
        if !T::vector_op(VecOp::Shuffle, 8, false) || !T::vector_op(VecOp::Load, 8, false) {
            return;
        }
        // （gep, 归纳变量, 步长, 元素号）→ 各成员（op, 字段在元素里的偏移, 字节数）
        let mut groups: alloc::collections::BTreeMap<(Option<OpId>, usize, i64, i64), Vec<(OpId, i64, i64)>> = alloc::collections::BTreeMap::new();
        for &o in &self.gathers {
            if self.pairs.contains_key(&o) {
                continue;
            }
            let Some(ld) = ssa.op(o).get::<llvm::LoadOp>() else { continue };
            let Some(Cls::Addr { gep, iv, off }) = self.cls.get(&ld.addr).copied() else { continue };
            let Some(&step) = self.advance.get(&o) else { continue };
            let Some((w, false)) = lane_of(ssa, ssa.op(o).result(0)) else { continue };
            let size = i64::from(w / 8);
            if !matches!(size, 1 | 2 | 4 | 8) || step <= size || step > 64 {
                continue;
            }
            groups.entry((gep, iv, step, off.div_euclid(step))).or_default().push((o, off.rem_euclid(step), size));
        }
        for ((_, _, step, _), members) in groups {
            if members.len() < 2 {
                continue;
            }
            let lo = members.iter().map(|&(_, f, _)| f).min().unwrap_or(0);
            let hi = members.iter().map(|&(_, f, n)| f + n).max().unwrap_or(0);
            // 组整个在一个元素里（不跨到下一个元素）
            if hi - lo > step {
                continue;
            }
            for (o, f, n) in members {
                // 最后一道之后不多读：整块读的总字节数要够 16（最后一个 16 字节的读与前一个重叠）
                let w = u32::try_from(n * 8).unwrap_or(0);
                let l = self.sub_lanes(w) as i64;
                if (l - 1) * step + (hi - lo) < 16 || l * n > 16 {
                    continue;
                }
                self.bytes.insert(o, (f - lo, hi - lo));
            }
        }
    }

    /// 字节整块读的一组：VF 道要读的 16 字节块数与一个字段要的 shufflevector 次数（[`Plan::bytes`]）
    fn byte_cost(&self, o: OpId, w: u32) -> (u64, u64) {
        let Some(&(rel, span)) = self.bytes.get(&o) else { return (0, 0) };
        let step = self.advance.get(&o).copied().unwrap_or(0);
        let l = self.sub_lanes(w) as i64;
        let total = (l - 1) * step + span;
        let chunks = ((total + 15) / 16) as u64;
        let n = i64::from(w / 8);
        let touched: alloc::collections::BTreeSet<usize> = (0..l).flat_map(|j| (0..n).map(move |i| j * step + rel + i)).map(|src| chunk_of(src, total)).collect();
        (chunks, touched.len().max(2) as u64)
    }

    fn gather_pays(&self, ssa: &SsaCfg<'_>) -> bool {
        let (mut scalar, mut vector) = (0u64, 0u64);
        for &o in &self.order {
            let op = ssa.op(o);
            let Some(&res) = op.results().first() else { continue };
            let Some((w, _)) = lane_of(ssa, res) else { continue };
            if op.is::<llvm::LoadOp>() {
                scalar += 1;
                // 成对的交错访问：每个成员按整向量读一次（两个成员各读一半的量，之后 CSE 合并）+ 一次 shufflevector
                vector += if self.pairs.contains_key(&o) {
                    2 * self.sub(w)
                } else if self.bytes.contains_key(&o) {
                    // 块的读由组里的字段平摊（之后 CSE 合并），这里按一个字段算一半；shufflevector 按块数，加最后取到 L·b 字节的一次
                    let (chunks, shuffles) = self.byte_cost(o, w);
                    (chunks.div_ceil(2) + shuffles) * self.sub(w)
                } else if self.gathers.contains(&o) {
                    self.vf
                } else {
                    self.sub(w)
                };
                continue;
            }
            let ext = op.is::<llvm::ZExtOp>() || op.is::<llvm::SExtOp>();
            let wi = op.operands().first().and_then(|&x| lane_of(ssa, x)).map_or(w, |x| x.0);
            if ext && wi < w {
                let fused = ssa.value(res).uses().iter().all(|u| {
                    let n = ssa.op(u.op).name();
                    n == "llvm.add" || n == "llvm.sub" || n == "llvm.mul"
                });
                let mut cw = wi;
                while cw < w {
                    if !(fused && cw * 2 == w) {
                        vector += self.sub(cw * 2);
                    }
                    cw *= 2;
                }
                continue;
            }
            scalar += 1;
            vector += self.sub(w);
        }
        vector < scalar * self.vf
    }

    /// 整数归纳变量（加常量）`v` 当数据用：记进 `iv_data`，道宽计入 `lanes`；向量模式要目标有铺满与加法
    fn iv_as_data(&mut self, ssa: &SsaCfg<'_>, v: ValueId, lanes: &mut Vec<u32>) -> Option<()> {
        let w = wv(ssa, v)?;
        if !self.scalar && (!T::vector_op(VecOp::Splat, w, false) || !T::vector_op(VecOp::Add, w, false)) {
            return None;
        }
        if !self.iv_data.contains(&v) {
            self.iv_data.push(v);
        }
        lanes.push(w);
        Some(())
    }

    /// 当数据用的归纳变量 `v`（= 第 i 个块参数 + c，步长 s）在向量循环里的各套各子向量（同 `parts` 的排法）：
    /// 第 q 套第 t 个子向量第 j 道是第 q·VF + t·L + j 圈，值 = iv + c + (q·VF + t·L + j)·s；
    /// 向量时 = splat(iv + c) + 常量向量（同 LLVM 的 induction widening；常量向量由 licm 提出循环），只交错时是标量加常量
    fn iv_parts(&self, b: &mut Build<'_, '_>, v: ValueId, vargs: &[Vec<ValueId>], at: At) -> Option<Vec<ValueId>> {
        let Cls::Idx(i, c) = *self.cls.get(&v)? else { return None };
        let Role::Iv(Step::Int(s)) = self.roles[i] else { return None };
        let w = wv(b.ssa, v)?;
        let ty = Type::int(w);
        let wrap = |x: i128| -> i64 { (((x as u128) << (128 - w)) as i128 >> (128 - w)) as i64 };
        let iv = vargs[i][0];
        let base = if c == 0 { iv } else {
            let k = int_const(b, &ty, wrap(i128::from(c)), at);
            b.value(&llvm::AddOp { lhs: iv, rhs: k, res: b.ssa.interners().legacy_ty(&ty), ..Default::default() }, at)
        };
        let (sub, l) = (self.sub(w), self.sub_lanes(w));
        let mut out = Vec::with_capacity((self.ic * sub) as usize);
        for q in 0..self.ic {
            for t in 0..sub {
                let first = i128::from(q * self.vf + t * l);
                if l == 1 {
                    let off = wrap(first * i128::from(s));
                    out.push(if off == 0 { base } else {
                        let k = int_const(b, &ty, off, at);
                        b.value(&llvm::AddOp { lhs: base, rhs: k, res: b.ssa.interners().legacy_ty(&ty), ..Default::default() }, at)
                    });
                    continue;
                }
                let vt = vector_ty(&ty, l);
                let lanes: Vec<String> = (0..l).map(|j| alloc::format!("{}", wrap((first + i128::from(j)) * i128::from(s)))).collect();
                let value = Attribute::Builtin { name: Str::from("dense"), body: Str::from(alloc::format!("<[{}]>", lanes.join(", "))), ty: Some(vt.clone()) };
                let h_res = b.ssa.interners().legacy_ty(&vt);
                let offs = b.value(&llvm::ConstantOp { value, res: h_res, ..Default::default() }, at);
                let sp = splat(b, base, &vt, at);
                out.push(b.value(&llvm::AddOp { lhs: sp, rhs: offs, res: b.ssa.interners().legacy_ty(&vt), ..Default::default() }, at));
            }
        }
        Some(out)
    }

    /// 循环的次数（出口归纳变量的初值与界都是常量，或指针从同一基址的常量偏移走到常量偏移）；不知道为 `None`
    fn const_trip(&self, ssa: &SsaCfg<'_>) -> Option<u64> {
        let Role::Iv(step) = self.roles[self.exit.iv] else { return None };
        let (from, to, s) = match step {
            Step::Int(s) => (i128::from(ssa.const_u64(self.init[self.exit.iv])? as i64), i128::from(ssa.const_u64(self.exit.bound)? as i64), i128::from(s)),
            Step::Ptr(s) => {
                let (b0, o0) = crate::alias::decompose(ssa, self.init[self.exit.iv]);
                let (b1, o1) = crate::alias::decompose(ssa, self.exit.bound);
                if b0 != b1 {
                    return None;
                }
                (i128::from(o0), i128::from(o1), i128::from(s))
            }
        };
        if s == 0 {
            return None;
        }
        let n = (to - from) / s;
        u64::try_from(n).ok()
    }

    /// 循环里的 op 数
    fn body_ops(&self, ssa: &SsaCfg<'_>) -> u64 {
        self.blocks.iter().map(|&b| ssa.block(b).ops().count() as u64).sum()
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
                } else if let Some(x) = op.get::<llvm::AddOp>().filter(|x| ssa.const_u64(x.lhs).is_some() || ssa.const_u64(x.rhs).is_some()) {
                    // 整数归纳变量 + 常量（下标 i + 3）；不是的话按普通运算
                    let (iv, k) = if ssa.const_u64(x.rhs).is_some() { (x.lhs, x.rhs) } else { (x.rhs, x.lhs) };
                    match self.classify(ssa, r, iv, lanes)? {
                        Cls::Idx(i, c) => {
                            let w = wv(ssa, v)?;
                            let k = ssa.const_u64(k)?;
                            let k = if w >= 64 { k as i64 } else { ((k << (64 - w)) as i64) >> (64 - w) };
                            Cls::Idx(i, c.checked_add(k)?)
                        }
                        _ => return self.generic(ssa, r, v, o, lanes),
                    }
                } else if let Some(g) = op.get::<llvm::GEPOp>() {
                    let layout = LlvmLayout::<P64>::new();
                    match self.classify(ssa, r, g.base, lanes)? {
                        Cls::Addr { gep, iv, off } => Cls::Addr { gep, iv, off: off.checked_add(gep_offset(ssa, &g, &layout)?)? },
                        // base[i + c]：循环外的 base、唯一的下标是整数归纳变量加常量
                        Cls::Uniform => {
                            let Attribute::DenseArray { values, .. } = &g.raw_constant_indices else { return None };
                            let ([k], [ix]) = (&values[..], &g.dynamic_indices[..]) else { return None };
                            if *k != i64::from(i32::MIN) {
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
                    let advance = self.advance_of(ssa, gep, iv)?;
                    let (w, float) = lane_of(ssa, v)?;
                    // 整向量读（短向量读由扩展那条问）
                    if !self.scalar && !T::vector_op(VecOp::Load, w, float) {
                        return None;
                    }
                    // 向量化：连续读整向量；步长读（每圈前进多于读宽，结构体数组的字段）逐道读标量、按道放进整向量
                    // （LLVM 的 ld1 {v.s}[k]；要整向量道宽，见分析末尾的检查）。只交错时每份按前进的字节数各读各的
                    if w % 8 != 0 || advance == 0 || (!self.scalar && advance < 0) {
                        return None;
                    }
                    if !self.scalar && u64::from(w) != 8 * advance as u64 {
                        if !T::vector_op(VecOp::Insert, w, float) {
                            return None;
                        }
                        self.gathers.push(o);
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

    /// 地址每圈前进的字节数：指针归纳变量的步长，或整数归纳变量的步长 × 元素字节
    fn advance_of(&self, ssa: &SsaCfg<'_>, gep: Option<OpId>, iv: usize) -> Option<i64> {
        match (self.roles[iv], gep) {
            (Role::Iv(Step::Ptr(s)), None) => Some(s),
            (Role::Iv(Step::Int(s)), Some(g)) => {
                let Attribute::Type(et) = &ssa.op(g).get::<llvm::GEPOp>()?.elem_type else { return None };
                s.checked_mul(i64::try_from(crate::alias::size_of(&LlvmLayout::<P64>::new(), et)?).ok()?)
            }
            _ => None,
        }
    }

    /// 循环里的写 `o`：地址同读（向量化要连续，只交错可以步长写），写的值按道算或各道相同；排进 `order`
    fn store(&mut self, ssa: &SsaCfg<'_>, r: RegionId, o: OpId, lanes: &mut Vec<u32>) -> Option<()> {
        let st = ssa.op(o).get::<llvm::StoreOp>()?;
        let Cls::Addr { gep, iv, .. } = self.classify(ssa, r, st.addr, lanes)? else { return None };
        let advance = self.advance_of(ssa, gep, iv)?;
        let (w, float) = lane_of(ssa, st.value)?;
        if !self.scalar && !T::vector_op(VecOp::Store, w, float) {
            return None;
        }
        if w % 8 != 0 || advance == 0 || (!self.scalar && (advance < 0 || u64::from(w) != 8 * advance as u64)) {
            return None;
        }
        match self.classify(ssa, r, st.value, lanes)? {
            Cls::Varying => {}
            Cls::Uniform => {
                if !self.scalar && !T::vector_op(VecOp::Splat, w, float) {
                    return None;
                }
            }
            _ => return None,
        }
        self.advance.insert(o, advance);
        lanes.push(w);
        self.order.push(o);
        Some(())
    }

    /// 循环里的普通运算：操作数都分类过、至少一个各道不同、目标答得出（只交错时不问）
    fn generic(&mut self, ssa: &SsaCfg<'_>, r: RegionId, v: ValueId, o: OpId, lanes: &mut Vec<u32>) -> Option<Cls> {
        let op = ssa.op(o);
        // 问目标的内容由 op 自己给（[`crate::behaviors::Widen`]）；没有的纯运算只在只交错时可以（原样抄 IC 份）
        let lanes_q = match self.widen.lanes(ssa, o) {
            Some(x) => Some(x),
            None if self.scalar && self.pure.contains(&o) => None,
            None if self.lane_div(ssa, o) => return self.laned_op(ssa, r, v, o, lanes),
            None => return None,
        };
        let operands = op.operands().to_vec();
        let (mut any, mut all) = (false, true);
        for &x in &operands {
            match self.classify(ssa, r, x, lanes)? {
                Cls::Varying => any = true,
                // 各道相同的操作数要铺满
                Cls::Uniform => {
                    all = false;
                    if !self.scalar && !lane_of(ssa, x).is_some_and(|(w, f)| T::vector_op(VecOp::Splat, w, f)) && wv(ssa, x) != Some(1) {
                        return None;
                    }
                }
                Cls::Idx(..) => {
                    self.iv_as_data(ssa, x, lanes)?;
                    any = true;
                }
                Cls::Addr { .. } => return None,
            }
        }
        if !any {
            // 只用到循环外的值：licm 本该提出去，v1 不管
            return None;
        }
        let res = op.result(0);
        let Some(q) = lanes_q else {
            self.order.push(o);
            self.cls.insert(v, Cls::Varying);
            return Some(Cls::Varying);
        };
        let w = lane_of(ssa, res)?.0;
        if !self.scalar && !T::vector_op(q.op, q.lane, q.float) && !(all && mul_wide::<T>(ssa, o)) {
            return None;
        }
        if w > 1 {
            lanes.push(w);
        }
        self.order.push(o);
        self.cls.insert(v, Cls::Varying);
        Some(Cls::Varying)
    }

    /// [`Mode::Lanes`] 里按道做的：`i64` 除 / 取余循环外的值
    fn lane_div(&self, ssa: &SsaCfg<'_>, o: OpId) -> bool {
        let op = ssa.op(o);
        let div = op.is::<llvm::SDivOp>() || op.is::<llvm::SRemOp>() || op.is::<llvm::UDivOp>() || op.is::<llvm::URemOp>();
        self.laned.is_some() && div && self.pure.contains(&o) && lane_of(ssa, op.result(0)) == Some((64, false)) && T::vector_op(VecOp::Insert, 64, false) && ssa.const_u64(op.operands()[1]).is_some()
    }

    /// 按道做的除法 `o` 的分类：操作数各道不同，不用铺满
    fn laned_op(&mut self, ssa: &SsaCfg<'_>, r: RegionId, v: ValueId, o: OpId, lanes: &mut Vec<u32>) -> Option<Cls> {
        let [x, d] = ssa.op(o).operands()[..] else { return None };
        if self.classify(ssa, r, x, lanes)? != Cls::Varying || self.classify(ssa, r, d, lanes)? != Cls::Uniform {
            return None;
        }
        self.laned.as_mut()?.push(o);
        self.order.push(o);
        self.cls.insert(v, Cls::Varying);
        Some(Cls::Varying)
    }

    /// 按道做 op `o`（除法，或只给除法用的读）：第 q·VF + j 圈一份标量，记进 `scal`；除法的结果再拼成向量记进 `parts`
    #[allow(clippy::too_many_arguments)]
    fn laned_copy(&self, b: &mut Build<'_, '_>, o: OpId, vargs: &[Vec<ValueId>], parts: &mut IdMap<ValueId, Vec<ValueId>>, uni: &IdMap<ValueId, ValueId>, scal: &mut IdMap<ValueId, Vec<ValueId>>, at: At) {
        let res = b.ssa.op(o).result(0);
        let k = (self.vf * self.ic) as usize;
        if let Some(ld) = b.ssa.op(o).get::<llvm::LoadOp>() {
            let alignment = ld.alignment.clone().or_else(|| Some(Attribute::of_int(8, Type::int(64))));
            let mut out = Vec::with_capacity(k);
            for i in 0..k as i64 {
                let step = self.advance.get(&o).copied().unwrap_or(8);
                let Some(a0) = self.part_addr(b, o, ld.addr, 8, 0, 0, vargs, uni, at) else { return };
                let addr = byte_gep(b, a0, i * step, at);
                out.push(b.value(&llvm::LoadOp { addr, res: ld.res, alignment: alignment.clone(), ..Default::default() }, at));
            }
            scal.insert(res, out);
            return;
        }
        let operands = b.ssa.op(o).operands().to_vec();
        let mut out = Vec::with_capacity(k);
        for i in 0..k {
            let copy = b.ssa.op_mut(o).clone_op(&mut mlirformat::Mapping::new());
            b.ssa.op_mut(copy).insert(at);
            for (n, x) in operands.iter().enumerate() {
                let y = scal.get(x).map_or_else(|| uni.get(x).copied().unwrap_or(*x), |s| s[i]);
                b.ssa.op_mut(copy).set_operand(n, y);
            }
            out.push(b.ssa.op(copy).result(0));
        }
        let vt = vector_ty(&Type::int(64), self.vf);
        let h_res = b.ssa.interners().legacy_ty(&vt);
        let mut vecs = Vec::with_capacity(self.ic as usize);
        for xs in out.chunks(self.vf as usize) {
            // 从全 0 起拼：第 0 道成 `fmov d, x`，不依赖寄存器的旧值
            let h_res = b.ssa.interners().legacy_ty(&vt);
            let mut v = b.value(&llvm::ZeroOp { res: h_res, ..Default::default() }, at);
            for (j, &value) in xs.iter().enumerate() {
                let position = int_const(b, &Type::int(64), j as i64, at);
                v = b.value(&llvm::InsertElementOp { vector: v, value, position, res: h_res, ..Default::default() }, at);
            }
            vecs.push(v);
        }
        scal.insert(res, out);
        parts.insert(res, vecs);
    }

    fn build(self, cx: PassCx<'_>, ssa: &mut SsaCfg<'_>, vloopcnt: bool) {
        let (k, ic) = (self.vf * self.ic, self.ic);
        let args = ssa.block(self.header).args().to_vec();
        let r = ssa.block(self.header).parent().expect("循环头在 region 里");
        let at = ssa.block(self.header).index();
        let check = ssa.region_mut(r).insert_block(at);
        let body = ssa.region_mut(r).insert_block(at + 1);
        let tail = ssa.region_mut(r).insert_block(at + 2);
        // 向量循环的块参数：归纳变量一个标量，归约 IC 个向量
        let mut vargs: Vec<Vec<ValueId>> = Vec::with_capacity(args.len());
        for (i, &a) in args.iter().enumerate() {
            let ty = ssa.value(a).ty().clone();
            let ty = mlircontext::IntoStatic::into_static(ty);
            let n = match self.roles[i] {
                Role::Iv(_) | Role::Ord(..) => vec![{ let h_ty = ssa.interners().legacy_ty(&ty); ssa.block_mut(body).add_arg(h_ty, None) }],
                Role::Red(..) => {
                    let w = lane_of(ssa, a).map_or(64, |(w, _)| w);
                    let vt = vector_ty(&ty, self.sub_lanes(w));
                    (0..ic * self.sub(w)).map(|_| { let h_ty = ssa.interners().legacy_ty(&vt); ssa.block_mut(body).add_arg(h_ty, None) }).collect()
                }
            };
            vargs.push(n);
        }
        let mut b = Build::new(ssa, cx.dialects());
        // ---- 次数检查：够 K 圈进向量循环，否则进原循环 ----
        let ck = At::End(check);
        let mut go = self.enough(&mut b, self.init[self.exit.iv], k, ck);
        if !self.checks.is_empty() {
            let ok = self.no_overlap(&mut b, ck);
            go = b.value(&llvm::AndOp { lhs: go, rhs: ok, res: mlircontext::Ty::I1, ..Default::default() }, ck);
        }
        // 试验开关 MLIRUNO_EXP_VLOOPCNT：出口的归纳变量换成向量圈数计数器（见 [`Self::trip_count`]）
        // 出口的归纳变量在循环体里不能有别的用处：既不能当数据（iv_data），也不能当地址下标（Cls::Addr 用它重算 base[i]，
        // 见 part_addr——op_stride_load / op_bounds 开着时算错，第十二轮校验值不一致）
        let exit_free = !self.iv_data.contains(&args[self.exit.iv]) && !self.cls.values().any(|c| matches!(c, Cls::Addr { iv, .. } if *iv == self.exit.iv));
        let cnt = if vloopcnt && exit_free { self.trip_count(&mut b, k, ck) } else { None };
        let mut entry = Vec::new();
        for (i, &a) in args.iter().enumerate() {
            match self.roles[i] {
                Role::Iv(_) if i == self.exit.iv && cnt.is_some() => entry.push(cnt.expect("刚判过").0),
                Role::Iv(_) | Role::Ord(..) => entry.push(self.init[i]),
                Role::Red(kind, ..) => {
                    let ty = cx.ctx().interners().legacy_type(b.ssa.value(a).ty_id());
                    let w = wv(b.ssa, a).unwrap_or(64);
                    let vt = vector_ty(ty, self.sub_lanes(w));
                    let id = identity(kind, w);
                    let idv = splat_const(&mut b, ty, &vt, id, w, ck);
                    // 第 0 套的第 0 道放原初值
                    let first = if self.vf == 1 {
                        self.init[i]
                    } else {
                        let zero = int_const(&mut b, &Type::int(64), 0, ck);
                        b.value(&llvm::InsertElementOp { vector: idv, value: self.init[i], position: zero, res: b.ssa.interners().legacy_ty(&vt), ..Default::default() }, ck)
                    };
                    entry.push(first);
                    for _ in 1..ic * self.sub(w) {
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
        for &v in &self.iv_data {
            let p = self.iv_parts(&mut b, v, &vargs, bt).expect("分析时认过是整数归纳变量");
            parts.insert(v, p);
        }
        let mut scal: IdMap<ValueId, Vec<ValueId>> = IdMap::default();
        for &o in &self.order {
            if self.laned.as_ref().is_some_and(|l| l.contains(&o)) {
                self.laned_copy(&mut b, o, &vargs, &mut parts, &uni, &mut scal, bt);
                continue;
            }
            self.widen(&mut b, o, &vargs, &mut parts, &mut uni, bt);
        }
        // 归约更新、归纳变量前进 K 圈
        let mut back = Vec::new();
        let mut next_iv: Vec<Option<ValueId>> = vec![None; args.len()];
        for (i, &a) in args.iter().enumerate() {
            match self.roles[i] {
                Role::Iv(_) if i == self.exit.iv && cnt.is_some() => {
                    let c = vargs[i][0];
                    let ty_id = b.ssa.value(c).ty_id();
                    let ty = cx.ctx().interners().legacy_type(b.ssa.value(c).ty_id());
                    let one = int_const(&mut b, ty, 1, bt);
                    let n = b.value(&llvm::SubOp { lhs: c, rhs: one, res: ty_id, ..Default::default() }, bt);
                    next_iv[i] = Some(n);
                    back.push(n);
                }
                Role::Iv(step) => {
                    let iv = vargs[i][0];
                    let n = match step {
                        Step::Int(s) => {
                            let ty_id = b.ssa.value(a).ty_id();
                            let ty = cx.ctx().interners().legacy_type(b.ssa.value(a).ty_id());
                            let c = int_const(&mut b, ty, s.wrapping_mul(k as i64), bt);
                            b.value(&llvm::AddOp { lhs: iv, rhs: c, res: ty_id, ..Default::default() }, bt)
                        }
                        Step::Ptr(s) => byte_gep(&mut b, iv, s.wrapping_mul(k as i64), bt),
                    };
                    next_iv[i] = Some(n);
                    back.push(n);
                }
                Role::Red(kind, tm) => {
                    let w = lane_of(b.ssa, a).map_or(64, |(w, _)| w);
                    let sub = self.sub(w);
                    for q in 0..ic as usize {
                        for t in 0..sub as usize {
                            let mut x = self.operand(&mut b, self.terms[tm][0], q, t, sub, &parts, &uni, bt);
                            for &y in &self.terms[tm][1..] {
                                let y = self.operand(&mut b, y, q, t, sub, &parts, &uni, bt);
                                x = red_apply(&mut b, kind, x, y, bt);
                            }
                            let acc = vargs[i][q * sub as usize + t];
                            back.push(red_apply(&mut b, kind, acc, x, bt));
                        }
                    }
                }
                Role::Ord(o, other) => {
                    // 按原来的圈序：第 q 套第 t 个子向量第 j 道是第 q·VF + t·L + j 圈
                    let mut acc = vargs[i][0];
                    let ty_id = b.ssa.value(a).ty_id();
                    let ty = mlircontext::IntoStatic::into_static(b.ssa.value(a).ty().clone());
                    let w = lane_of(b.ssa, a).map_or(64, |(w, _)| w);
                    let (sub, l) = (self.sub(w), self.sub_lanes(w));
                    for (q, t) in (0..ic as usize).flat_map(|q| (0..sub as usize).map(move |t| (q, t))) {
                        let x = self.operand(&mut b, other, q, t, sub, &parts, &uni, bt);
                        for j in 0..l {
                            let pos = int_const(&mut b, &Type::int(64), j as i64, bt);
                            let e = b.value(&llvm::ExtractElementOp { vector: x, position: pos, res: ty_id, ..Default::default() }, bt);
                            // 有序累加一步：照原来那条 fadd / fmul 建标量版（保留它的标志；累加器放左边，交换两边在 IEEE 下逐位相同）
                            acc = self.widen.widen(b.ssa, o, &[acc, e], ty.clone(), bt).expect("有序归约的 op 在表里");
                        }
                    }
                    back.push(acc);
                }
            }
        }
        let iv_next = next_iv[self.exit.iv].expect("出口的归纳变量");
        let again = if cnt.is_some() {
            let ty = cx.ctx().interners().legacy_type(b.ssa.value(iv_next).ty_id());
            let zero = int_const(&mut b, ty, 0, bt);
            b.value(&llvm::ICmpOp { predicate: ICmpPredicate::Ne, lhs: iv_next, rhs: zero, res: mlircontext::Ty::I1, ..Default::default() }, bt)
        } else {
            self.enough(&mut b, iv_next, k, bt)
        };
        b.op(&llvm::CondBrOp { condition: again, true_dest: body, true_dest_operands: back.clone(), false_dest: tail, false_dest_operands: Vec::new(), ..Default::default() }, bt);
        // ---- 收尾：合并、归约，进原循环做剩下的圈 ----
        let tt = At::End(tail);
        let mut cont = Vec::new();
        let mut at_back = 0usize;
        for (i, &a) in args.iter().enumerate() {
            match self.roles[i] {
                // 计数器：原归纳变量做到的值 = 初值 ± n·K·|步长|（左移；n·K 圈都做完了）
                Role::Iv(_) if i == self.exit.iv && let Some((n, sh, up)) = cnt => {
                    let ty_id = b.ssa.value(a).ty_id();
                    let ty = cx.ctx().interners().legacy_type(b.ssa.value(a).ty_id());
                    let c = int_const(&mut b, ty, i64::from(sh), tt);
                    let off = b.value(&llvm::ShlOp { lhs: n, rhs: c, res: ty_id, ..Default::default() }, tt);
                    let end = if up {
                        b.value(&llvm::AddOp { lhs: self.init[i], rhs: off, res: ty_id, ..Default::default() }, tt)
                    } else {
                        b.value(&llvm::SubOp { lhs: self.init[i], rhs: off, res: ty_id, ..Default::default() }, tt)
                    };
                    cont.push(end);
                    at_back += 1;
                }
                Role::Iv(_) | Role::Ord(..) => {
                    cont.push(back[at_back]);
                    at_back += 1;
                }
                Role::Red(kind, ..) => {
                    let n = ic as usize * self.sub(lane_of(b.ssa, a).map_or(64, |(w, _)| w)) as usize;
                    let mut acc = back[at_back];
                    for q in 1..n {
                        acc = red_apply(&mut b, kind, acc, back[at_back + q], tt);
                    }
                    at_back += n;
                    let ty = mlircontext::IntoStatic::into_static(b.ssa.value(a).ty().clone());
                    cont.push(reduce(&mut b, kind, acc, ty, tt));
                }
            }
        }
        b.op(&llvm::BrOp { dest: self.header, dest_operands: cont, ..Default::default() }, tt);
        // 原循环成了余数循环：回边标上不再按运行时次数展开（同 LLVM 给余数循环的 llvm.loop.unroll.runtime.disable），免得二次展开膨胀
        let ssa = b.ssa;
        let anno = mlircontext::Attribute::Extended {
            ext: alloc::boxed::Box::new(mlircontext::Extended {
                name: mlircontext::Str::from("llvm.loop_annotation"),
                body: Some(mlircontext::Str::from("<unroll = #llvm.loop_unroll<runtimeDisable = true>>")),
                params: Vec::new(),
            }),
            ty: None,
        };
        let latches: Vec<OpId> = ssa.block(self.header).preds().iter().map(|u| u.op).filter(|&o| ssa.op(o).parent_block().is_some_and(|p| p != check && p != body && p != tail && p != self.pre)).collect();
        for o in latches {
            if let Some(mut br) = ssa.op(o).get::<llvm::BrOp>() {
                br.loop_annotation = Some(anno.clone());
                let _ = ssa.op_mut(o).update(&br);
            } else if let Some(mut br) = ssa.op(o).get::<llvm::CondBrOp>() {
                br.loop_annotation = Some(anno.clone());
                let _ = ssa.op_mut(o).update(&br);
            }
        }
    }

    /// 运行时检查（在次数检查块里，用进入时的归纳变量）：各对读写在剩下最多 n 圈里碰到的字节区间不重叠。
    /// n 取到出口的距离 ÷ 步长再加 1（只会多算，检查更保守）
    fn no_overlap(&self, b: &mut Build<'_, '_>, at: At) -> ValueId {
        let i64t = Type::int(64);
        let Role::Iv(step) = self.roles[self.exit.iv] else { unreachable!("出口用的是归纳变量") };
        let s = match step {
            Step::Int(s) | Step::Ptr(s) => s,
        };
        let x = self.init[self.exit.iv];
        let (xi, bi) = match step {
            Step::Ptr(_) => (
                b.value(&llvm::PtrToIntOp { arg: x, res: b.ssa.interners().legacy_ty(&i64t), ..Default::default() }, at),
                b.value(&llvm::PtrToIntOp { arg: self.exit.bound, res: b.ssa.interners().legacy_ty(&i64t), ..Default::default() }, at),
            ),
            Step::Int(_) => {
                let w = wv(b.ssa, x).unwrap_or(64);
                let (xi, bi) = (x, self.exit.bound);
                if w < 64 {
                    (b.value(&llvm::ZExtOp { arg: xi, res: b.ssa.interners().legacy_ty(&i64t), ..Default::default() }, at), b.value(&llvm::ZExtOp { arg: bi, res: b.ssa.interners().legacy_ty(&i64t), ..Default::default() }, at))
                } else {
                    (xi, bi)
                }
            }
        };
        let h_res = b.ssa.interners().legacy_ty(&i64t);
        let d = if s > 0 { b.value(&llvm::SubOp { lhs: bi, rhs: xi, res: h_res, ..Default::default() }, at) } else { b.value(&llvm::SubOp { lhs: xi, rhs: bi, res: b.ssa.interners().legacy_ty(&i64t), ..Default::default() }, at) };
        let a = int_const(b, &i64t, s.unsigned_abs() as i64, at);
        let h_res = b.ssa.interners().legacy_ty(&i64t);
        let n = b.value(&llvm::UDivOp { lhs: d, rhs: a, res: h_res, ..Default::default() }, at);
        let one = int_const(b, &i64t, 1, at);
        let h_res = b.ssa.interners().legacy_ty(&i64t);
        let n = b.value(&llvm::AddOp { lhs: n, rhs: one, res: h_res, ..Default::default() }, at);
        let init: Vec<Vec<ValueId>> = self.init.iter().map(|&v| vec![v]).collect();
        let empty = IdMap::default();
        // 读写 `o` 的区间 [起点, 起点 + n·前进 + 宽)
        let range = |b: &mut Build<'_, '_>, o: OpId| -> Option<(ValueId, ValueId)> {
            let (addr, val) = match b.ssa.op(o).get::<llvm::StoreOp>() {
                Some(st) => (st.addr, st.value),
                None => {
                    let ld = b.ssa.op(o).get::<llvm::LoadOp>()?;
                    (ld.addr, b.ssa.op(o).result(0))
                }
            };
            let size = lane_of(b.ssa, val).map_or(1, |(w, _)| i64::from(w / 8));
            let p = self.part_addr(b, o, addr, size, 0, 0, &init, &empty, at)?;
            let h_res = b.ssa.interners().legacy_ty(&i64t);
            let lo = b.value(&llvm::PtrToIntOp { arg: p, res: h_res, ..Default::default() }, at);
            let adv = int_const(b, &i64t, *self.advance.get(&o)?, at);
            let h_res = b.ssa.interners().legacy_ty(&i64t);
            let span = b.value(&llvm::MulOp { lhs: n, rhs: adv, res: h_res, ..Default::default() }, at);
            let w = int_const(b, &i64t, size, at);
            let h_res = b.ssa.interners().legacy_ty(&i64t);
            let span = b.value(&llvm::AddOp { lhs: span, rhs: w, res: h_res, ..Default::default() }, at);
            let h_res = b.ssa.interners().legacy_ty(&i64t);
            let hi = b.value(&llvm::AddOp { lhs: lo, rhs: span, res: h_res, ..Default::default() }, at);
            Some((lo, hi))
        };
        let h_res = mlircontext::Ty::I1;
        let mut ok = b.value(&llvm::ConstantOp { value: Attribute::Bool(true), res: h_res, ..Default::default() }, at);
        for &(st, m) in &self.checks {
            let (Some((l1, h1)), Some((l2, h2))) = (range(b, st), range(b, m)) else {
                // 算不出就当重叠（不进向量循环）
                return b.value(&llvm::ConstantOp { value: Attribute::Bool(false), res: mlircontext::Ty::I1, ..Default::default() }, at);
            };
            let h_res = mlircontext::Ty::I1;
            let c1 = b.value(&llvm::ICmpOp { predicate: ICmpPredicate::Ule, lhs: h1, rhs: l2, res: h_res, ..Default::default() }, at);
            let h_res = mlircontext::Ty::I1;
            let c2 = b.value(&llvm::ICmpOp { predicate: ICmpPredicate::Ule, lhs: h2, rhs: l1, res: h_res, ..Default::default() }, at);
            let h_res = mlircontext::Ty::I1;
            let apart = b.value(&llvm::OrOp { lhs: c1, rhs: c2, res: h_res, ..Default::default() }, at);
            ok = b.value(&llvm::AndOp { lhs: ok, rhs: apart, res: mlircontext::Ty::I1, ..Default::default() }, at);
        }
        ok
    }

    /// 试验开关 MLIRUNO_EXP_VLOOPCNT：向量循环要做的圈数 n（在次数检查块里，从进入时的出口归纳变量算），向量循环里出口的
    /// 归纳变量换成从 n 数到 0 的计数器（`sub` + `cbnz`，同 LLVM 先算向量圈数；原来每圈 `sub` 前进再 `cmp` 阈值 `b.hs`），收尾按 n
    /// 推回原归纳变量。只认：整数归纳变量、无符号比较朝出口走（递增 `ult` / `ule` / `ne`，递减 `ugt` / `uge` / `ne`），|步长| 与 K 都是
    /// 2 的幂；非严格比较要 |步长| ≥ 2（剩余圈数 floor(d/a) + 1 不会溢出）。调用方另保证出口的归纳变量在循环体里没有别的用处。
    /// 返回（n，收尾左移的位数 log2(|步长|·K)，是否递增）；n 只在进得了向量循环（[`Self::enough`] 为真）时有意义
    fn trip_count(&self, b: &mut Build<'_, '_>, k: u64, at: At) -> Option<(ValueId, u32, bool)> {
        use ICmpPredicate as P;
        let Role::Iv(Step::Int(s)) = self.roles[self.exit.iv] else { return None };
        let x = self.init[self.exit.iv];
        let bound = self.exit.bound;
        let ty_id = b.ssa.value(x).ty_id();
        let ty = mlircontext::IntoStatic::into_static(b.ssa.value(x).ty().clone());
        ty.scalar_int_width()?;
        let a = s.unsigned_abs();
        if !a.is_power_of_two() || !k.is_power_of_two() {
            return None;
        }
        let (la, lk) = (a.trailing_zeros(), k.trailing_zeros());
        let pred = self.exit.pred;
        let up = s > 0 && matches!(pred, P::Ult | P::Ule | P::Ne);
        let down = s < 0 && matches!(pred, P::Ugt | P::Uge | P::Ne);
        if !(up || down) {
            return None;
        }
        let strict = matches!(pred, P::Ult | P::Ugt);
        if matches!(pred, P::Ule | P::Uge) && a < 2 {
            return None;
        }
        // 离出口的距离 d（按值）
        let d = if up {
            b.value(&llvm::SubOp { lhs: bound, rhs: x, res: ty_id, ..Default::default() }, at)
        } else {
            b.value(&llvm::SubOp { lhs: x, rhs: bound, res: ty_id, ..Default::default() }, at)
        };
        let shr = |b: &mut Build<'_, '_>, v: ValueId, n: u32| -> ValueId {
            if n == 0 {
                return v;
            }
            let c = int_const(b, &ty, i64::from(n), at);
            b.value(&llvm::LShrOp { lhs: v, rhs: c, res: ty_id, ..Default::default() }, at)
        };
        // 剩余的原循环圈数 R：ne：d / a；严格：ceil(d / a)；非严格：floor(d / a) + 1
        let q = shr(b, d, la);
        let r = if pred == P::Ne {
            q
        } else if strict {
            if a > 1 {
                let m = int_const(b, &ty, (a - 1) as i64, at);
                let low = b.value(&llvm::AndOp { lhs: d, rhs: m, res: ty_id, ..Default::default() }, at);
                let z = int_const(b, &ty, 0, at);
                let nz = b.value(&llvm::ICmpOp { predicate: P::Ne, lhs: low, rhs: z, res: mlircontext::Ty::I1, ..Default::default() }, at);
                let e = b.value(&llvm::ZExtOp { arg: nz, res: ty_id, ..Default::default() }, at);
                b.value(&llvm::AddOp { lhs: q, rhs: e, res: ty_id, ..Default::default() }, at)
            } else {
                q
            }
        } else {
            let one = int_const(b, &ty, 1, at);
            b.value(&llvm::AddOp { lhs: q, rhs: one, res: ty_id, ..Default::default() }, at)
        };
        Some((shr(b, r, lk), la + lk, up))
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
            let h_res = b.ssa.interners().legacy_ty(&i64t);
            let xi = b.value(&llvm::PtrToIntOp { arg: x, res: h_res, ..Default::default() }, at);
            let h_res = b.ssa.interners().legacy_ty(&i64t);
            let bi = b.value(&llvm::PtrToIntOp { arg: bound, res: h_res, ..Default::default() }, at);
            (xi, bi, i64t)
        } else {
            (x, bound, mlircontext::IntoStatic::into_static(b.ssa.value(x).ty().clone()))
        };
        let a = s.unsigned_abs();
        // 无符号比较、朝出口走：折成和阈值比一次（同 LLVM 先算向量圈数）。c = a·(k-1)：
        // 递增 x <u B / x ≤u B：x 与 B − c 比（B < c 时做不满）；递减 x ≥u B / x >u B：x 与 B + c 比（回绕时做不满）
        if let Some(w) = ty.scalar_int_width()
            && let Some(c) = a.checked_mul(k - 1).filter(|&c| c <= ApInt::low_bits(u64::MAX, w))
        {
            let max = ApInt::low_bits(u64::MAX, w);
            let up = s > 0 && matches!(self.exit.pred, P::Ult | P::Ule);
            let down = s < 0 && matches!(self.exit.pred, P::Uge | P::Ugt);
            let pred = self.exit.pred;
            if up || down {
                let fals = || llvm::ConstantOp { value: Attribute::Bool(false), res: mlircontext::Ty::I1, ..Default::default() };
                let t = match b.ssa.const_u64(bi) {
                    Some(bc) if up => match bc.checked_sub(c) {
                        Some(t) => Some(int_const(b, &ty, t as i64, at)),
                        None => return b.value(&fals(), at),
                    },
                    Some(bc) => match bc.checked_add(c).filter(|&t| t <= max) {
                        Some(t) => Some(int_const(b, &ty, t as i64, at)),
                        None => return b.value(&fals(), at),
                    },
                    // B 是运行时的值：严格比较时用 select 兜住回绕（阈值循环不变，LICM 提出去）
                    None if pred == P::Ult => {
                        let cc = int_const(b, &ty, c as i64, at);
                        let h_res = mlircontext::Ty::I1;
                        let ge = b.value(&llvm::ICmpOp { predicate: P::Uge, lhs: bi, rhs: cc, res: h_res, ..Default::default() }, at);
                        let h_res = b.ssa.interners().legacy_ty(&ty);
                        let sub = b.value(&llvm::SubOp { lhs: bi, rhs: cc, res: h_res, ..Default::default() }, at);
                        let z = int_const(b, &ty, 0, at);
                        Some(b.value(&llvm::SelectOp { condition: ge, true_value: sub, false_value: z, res: b.ssa.interners().legacy_ty(&ty), ..Default::default() }, at))
                    }
                    None if pred == P::Ugt => {
                        let cc = int_const(b, &ty, c as i64, at);
                        let h_res = b.ssa.interners().legacy_ty(&ty);
                        let add = b.value(&llvm::AddOp { lhs: bi, rhs: cc, res: h_res, ..Default::default() }, at);
                        let h_res = mlircontext::Ty::I1;
                        let ovf = b.value(&llvm::ICmpOp { predicate: P::Ult, lhs: add, rhs: bi, res: h_res, ..Default::default() }, at);
                        let m = int_const(b, &ty, max as i64, at);
                        Some(b.value(&llvm::SelectOp { condition: ovf, true_value: m, false_value: add, res: b.ssa.interners().legacy_ty(&ty), ..Default::default() }, at))
                    }
                    None => None,
                };
                if let Some(t) = t {
                    return b.value(&llvm::ICmpOp { predicate: pred, lhs: xi, rhs: t, res: mlircontext::Ty::I1, ..Default::default() }, at);
                }
            }
        }
        // 离出口还有多远（按字节 / 按值）
        let d = if s > 0 {
            b.value(&llvm::SubOp { lhs: bi, rhs: xi, res: b.ssa.interners().legacy_ty(&ty), ..Default::default() }, at)
        } else {
            b.value(&llvm::SubOp { lhs: xi, rhs: bi, res: b.ssa.interners().legacy_ty(&ty), ..Default::default() }, at)
        };
        let pred = self.exit.pred;
        let (need, strict) = match pred {
            P::Ne => (a.wrapping_mul(k), false),
            P::Ult | P::Slt | P::Ugt | P::Sgt => (a.wrapping_mul(k - 1), true),
            _ => (a.wrapping_mul(k - 1), false),
        };
        let c = int_const(b, &ty, need as i64, at);
        let h_res = mlircontext::Ty::I1;
        let far = b.value(&llvm::ICmpOp { predicate: if strict { P::Ugt } else { P::Uge }, lhs: d, rhs: c, res: h_res, ..Default::default() }, at);
        if pred == P::Ne {
            return far;
        }
        // 还要保证 x 本身在出口这一侧之内（否则 d 是回绕出来的）
        let h_res = mlircontext::Ty::I1;
        let inside = b.value(&llvm::ICmpOp { predicate: pred, lhs: xi, rhs: bi, res: h_res, ..Default::default() }, at);
        b.value(&llvm::AndOp { lhs: inside, rhs: far, res: mlircontext::Ty::I1, ..Default::default() }, at)
    }

    /// 道宽 `w` 的值每套拆成几个 128 位子向量（只交错时 1）
    fn sub(&self, w: u32) -> u64 {
        if self.vf == 1 {
            return 1;
        }
        (self.vf * u64::from(w) / u64::from(T::VECTOR_BITS)).max(1)
    }

    /// 道宽 `w` 的子向量道数
    fn sub_lanes(&self, w: u32) -> u64 {
        self.vf / self.sub(w)
    }

    /// 值 `v` 第 `q` 套第 `t` 个子向量（`sub` 是这一处要的子向量数，各道相同的值按它铺满）
    #[allow(clippy::too_many_arguments)]
    fn operand(&self, b: &mut Build<'_, '_>, v: ValueId, q: usize, t: usize, sub: u64, parts: &IdMap<ValueId, Vec<ValueId>>, uni: &IdMap<ValueId, ValueId>, at: At) -> ValueId {
        if let Some(p) = parts.get(&v) {
            let n = p.len() / self.ic as usize;
            debug_assert_eq!(n as u64, sub, "子向量数不一致");
            return p[q * n + t];
        }
        let s = uni.get(&v).copied().unwrap_or(v);
        let ty = b.ssa.value(s).ty();
        let vt = vector_ty(ty, self.vf / sub);
        splat(b, s, &vt, at)
    }

    /// 子向量 `v`（`l` 道、道宽 `cw` 位）逐级取低半 / 高半再扩展一倍，到道宽 `to`：按道序给出各子向量
    #[allow(clippy::too_many_arguments)]
    fn extend(&self, b: &mut Build<'_, '_>, v: ValueId, l: u64, cw: u32, to: u32, signed: bool, at: At) -> Vec<ValueId> {
        if cw >= to {
            return vec![v];
        }
        let et = Type::int(cw);
        let wt = Type::int(cw * 2);
        let half = l / 2;
        let mut out = Vec::new();
        for h in 0..2 {
            let mask = Attribute::DenseArray { ty: Type::int(32), values: (0..half).map(|k| (h * half + k) as i64).collect() };
            let h_res = b.ssa.interners().legacy_ty(&vector_ty(&et, half));
            let part = b.value(&llvm::ShuffleVectorOp { v1: v, v2: v, mask, res: h_res, ..Default::default() }, at);
            let x = if signed {
                b.value(&llvm::SExtOp { arg: part, res: b.ssa.interners().legacy_ty(&vector_ty(&wt, half)), ..Default::default() }, at)
            } else {
                b.value(&llvm::ZExtOp { arg: part, res: b.ssa.interners().legacy_ty(&vector_ty(&wt, half)), ..Default::default() }, at)
            };
            out.extend(self.extend(b, x, half, cw * 2, to, signed, at));
        }
        out
    }

    /// 在向量循环里算 op `o`：常量照抄，读换成整向量读，其余换成按道的同名 op（IC 套）
    /// 读写 `o`（地址 `addr`、读写宽 `size` 字节）第 q 套的地址：本圈第 0 道的地址加 q·VF 圈前进的字节
    #[allow(clippy::too_many_arguments)]
    fn part_addr(&self, b: &mut Build<'_, '_>, o: OpId, addr: ValueId, size: i64, q: i64, t: i64, vargs: &[Vec<ValueId>], uni: &IdMap<ValueId, ValueId>, at: At) -> Option<ValueId> {
        let Some(Cls::Addr { gep, iv, off }) = self.cls.get(&addr).copied() else { return None };
        let step = self.advance.get(&o).copied().unwrap_or(size);
        // 指针归纳变量本身，或用向量循环里的整数归纳变量重算 base[i]
        let base = match gep {
            None => vargs[iv][0],
            Some(g) => {
                let g = b.ssa.op(g).get::<llvm::GEPOp>()?;
                let gb = uni.get(&g.base).copied().unwrap_or(g.base);
                b.value(&llvm::GEPOp { base: gb, dynamic_indices: vec![vargs[iv][0]], ..g }, at)
            }
        };
        // 第 t 个子向量从第 q·VF + t·L 圈起（L 是子向量道数）
        let l = self.sub_lanes((size * 8) as u32) as i64;
        Some(byte_gep(b, base, off + (q * self.vf as i64 + t * l) * step, at))
    }

    /// 在向量循环里算 op `o`：常量照抄；读换成整向量读（每套各子向量）；扩展逐级取半；其余换成按道的同名 op。
    /// 结果按"第 q 套第 t 个子向量"存进 `parts`（下标 q·sub + t）
    fn widen(&self, b: &mut Build<'_, '_>, o: OpId, vargs: &[Vec<ValueId>], parts: &mut IdMap<ValueId, Vec<ValueId>>, uni: &mut IdMap<ValueId, ValueId>, at: At) {
        let ic = self.ic as usize;
        let align = |a: &Option<Attribute<'static>>, size: i64| a.clone().or_else(|| Some(Attribute::of_int(size as i128, Type::int(64))));
        if let Some(st) = b.ssa.op(o).get::<llvm::StoreOp>() {
            let Some((w, _)) = lane_of(b.ssa, st.value) else { return };
            let size = i64::from(w / 8);
            let sub = self.sub(w);
            for q in 0..ic {
                for t in 0..sub as usize {
                    let v = self.operand(b, st.value, q, t, sub, parts, uni, at);
                    let Some(addr) = self.part_addr(b, o, st.addr, size, q as i64, t as i64, vargs, uni, at) else { return };
                    b.op(&llvm::StoreOp { value: v, addr, alignment: align(&st.alignment, size), ..Default::default() }, at);
                }
            }
            return;
        }
        let res = b.ssa.op(o).result(0);
        if let Some(c) = b.ssa.op(o).get::<llvm::ConstantOp>() {
            let n = b.value(&c, at);
            uni.insert(res, n);
            return;
        }
        let ty_id = b.ssa.value(res).ty_id();
        let ty = mlircontext::IntoStatic::into_static(b.ssa.value(res).ty().clone());
        let (w, _) = lane_of(b.ssa, res).unwrap_or((1, false));
        if let Some(ld) = b.ssa.op(o).get::<llvm::LoadOp>() {
            let size = i64::from(w / 8);
            let (sub, l) = (self.sub(w), self.sub_lanes(w));
            let vt = vector_ty(&ty, l);
            let mut out = Vec::with_capacity(ic * sub as usize);
            if let Some(&k) = self.pairs.get(&o) {
                // 成对的交错访问：第 q 套第 t 个子向量覆盖的 2L 个元素从组起点（本道地址退 k 个元素）连续读两个整向量，
                // 取第 k、k + 2、…、k + 2(L-1) 个
                let step = self.advance.get(&o).copied().unwrap_or(2 * size);
                for q in 0..ic as i64 {
                    let Some(a0) = self.part_addr(b, o, ld.addr, size, q, 0, vargs, uni, at) else { return };
                    for t in 0..sub as i64 {
                        let start = byte_gep(b, a0, t * l as i64 * step - k as i64 * size, at);
                        let hi = byte_gep(b, start, l as i64 * size, at);
                        let h_res = b.ssa.interners().legacy_ty(&vt);
                        let v0 = b.value(&llvm::LoadOp { addr: start, res: h_res, alignment: align(&ld.alignment, size), ..Default::default() }, at);
                        let h_res = b.ssa.interners().legacy_ty(&vt);
                        let v1 = b.value(&llvm::LoadOp { addr: hi, res: h_res, alignment: align(&ld.alignment, size), ..Default::default() }, at);
                        let mask = Attribute::DenseArray { ty: Type::int(32), values: (0..l).map(|j| (k + 2 * j) as i64).collect() };
                        out.push(b.value(&llvm::ShuffleVectorOp { v1: v0, v2: v1, mask, res: b.ssa.interners().legacy_ty(&vt), ..Default::default() }, at));
                    }
                }
                parts.insert(res, out);
                return;
            }
            if let Some(&(rel, span)) = self.bytes.get(&o) {
                // 结构体字段组：第 q 套第 t 个子向量的 L 道从组起点（本道地址退 rel 字节）起整块读 total 字节（16 字节一块，最后一块
                // 与前一块重叠、止于末尾），本字段第 j 道第 i 个字节在第 j·S + rel + i 字节；逐块 shufflevector 挑出，取前 L·b 字节再 bitcast
                let step = self.advance.get(&o).copied().unwrap_or(size);
                let li = l as i64;
                let total = (li - 1) * step + span;
                let nch = (total + 15) / 16;
                let byte_t = Type::int(8);
                let b16 = vector_ty(&byte_t, 16);
                let nb = (li * size) as u64;
                for q in 0..ic as i64 {
                    let Some(a0) = self.part_addr(b, o, ld.addr, size, q, 0, vargs, uni, at) else { return };
                    for t in 0..sub as i64 {
                        let gs = byte_gep(b, a0, t * li * step - rel, at);
                        let chunks: Vec<ValueId> = (0..nch)
                            .map(|c| {
                                let off = if c == nch - 1 { total - 16 } else { c * 16 };
                                let addr = byte_gep(b, gs, off, at);
                                b.value(&llvm::LoadOp { addr, res: b.ssa.interners().legacy_ty(&b16), alignment: align(&ld.alignment, 1), ..Default::default() }, at)
                            })
                            .collect();
                        // 本字段各字节的来源（块号, 块内下标）
                        let src: Vec<(usize, i64)> = (0..li)
                            .flat_map(|j| (0..size).map(move |i| j * step + rel + i))
                            .map(|x| {
                                let c = chunk_of(x, total);
                                let base = if c as i64 == nch - 1 { total - 16 } else { c as i64 * 16 };
                                (c, x - base)
                            })
                            .collect();
                        let mut used: Vec<usize> = src.iter().map(|&(c, _)| c).collect();
                        used.sort_unstable();
                        used.dedup();
                        let mk = |vals: Vec<i64>| Attribute::DenseArray { ty: Type::int(32), values: vals.into() };
                        // 第一次：前两块（只有一块时两边同一块）
                        let (c0, c1) = (used[0], *used.get(1).unwrap_or(&used[0]));
                        let first: Vec<i64> = (0..16usize).map(|p| match src.get(p) {
                            Some(&(c, x)) if c == c0 => x,
                            Some(&(c, x)) if c == c1 => 16 + x,
                            // 不关心的道写 -1（不定）：写死成 0 时选指令把它当真要求，认不出整道搬运 / 插入，只能走 tbl
                            _ => -1,
                        }).collect();
                        let h_res = b.ssa.interners().legacy_ty(&b16);
                        let mut cur = b.value(&llvm::ShuffleVectorOp { v1: chunks[c0], v2: chunks[c1], mask: mk(first), res: h_res, ..Default::default() }, at);
                        for &c in used.iter().skip(2) {
                            let m: Vec<i64> = (0..16usize).map(|p| match src.get(p) {
                                Some(&(cc, x)) if cc == c => 16 + x,
                                _ if p < src.len() => p as i64,
                                _ => -1,
                            }).collect();
                            cur = b.value(&llvm::ShuffleVectorOp { v1: cur, v2: chunks[c], mask: mk(m), res: b.ssa.interners().legacy_ty(&b16), ..Default::default() }, at);
                        }
                        let bytes = if nb == 16 {
                            cur
                        } else {
                            let bt = vector_ty(&byte_t, nb);
                            b.value(&llvm::ShuffleVectorOp { v1: cur, v2: cur, mask: mk((0..nb as i64).collect()), res: b.ssa.interners().legacy_ty(&bt), ..Default::default() }, at)
                        };
                        out.push(b.value(&llvm::BitcastOp { arg: bytes, res: b.ssa.interners().legacy_ty(&vt), ..Default::default() }, at));
                    }
                }
                parts.insert(res, out);
                return;
            }
            if self.gathers.contains(&o) {
                // 第 q 套第 t 个子向量的第 j 道是第 q·VF + t·L + j 圈：逐道读标量、按道放进去
                let step = self.advance.get(&o).copied().unwrap_or(size);
                for q in 0..ic as i64 {
                    let Some(a0) = self.part_addr(b, o, ld.addr, size, q, 0, vargs, uni, at) else { return };
                    for t in 0..sub as i64 {
                        let h_res = b.ssa.interners().legacy_ty(&vt);
                        let mut v = b.value(&llvm::PoisonOp { res: h_res, ..Default::default() }, at);
                        for j in 0..l as i64 {
                            let addr = byte_gep(b, a0, (t * l as i64 + j) * step, at);
                            let x = b.value(&llvm::LoadOp { addr, res: ty_id, alignment: align(&ld.alignment, size), ..Default::default() }, at);
                            let pos = int_const(b, &Type::int(64), j, at);
                            v = b.value(&llvm::InsertElementOp { vector: v, value: x, position: pos, res: b.ssa.interners().legacy_ty(&vt), ..Default::default() }, at);
                        }
                        out.push(v);
                    }
                }
                parts.insert(res, out);
                return;
            }
            for q in 0..ic as i64 {
                for t in 0..sub as i64 {
                    let Some(addr) = self.part_addr(b, o, ld.addr, size, q, t, vargs, uni, at) else { return };
                    // 原来的读没写对齐时按元素的自然对齐写明（不写就是整向量的对齐，凭空多声称了对齐）
                    out.push(b.value(&llvm::LoadOp { addr, res: b.ssa.interners().legacy_ty(&vt), alignment: align(&ld.alignment, size), ..Default::default() }, at));
                }
            }
            parts.insert(res, out);
            return;
        }
        let operands = b.ssa.op(o).operands().to_vec();
        // 只交错：原样抄一份，换操作数
        if self.vf == 1 {
            let mut out = Vec::with_capacity(ic);
            for q in 0..ic {
                let xs: Vec<ValueId> = operands.iter().map(|&x| self.operand(b, x, q, 0, 1, parts, uni, at)).collect();
                let copy = b.ssa.op_mut(o).clone_op(&mut mlirformat::Mapping::new());
                b.ssa.op_mut(copy).insert(at);
                for (k, &x) in xs.iter().enumerate() {
                    b.ssa.op_mut(copy).set_operand(k, x);
                }
                out.push(b.ssa.op(copy).result(0));
            }
            parts.insert(res, out);
            return;
        }
        let wi = operands.first().and_then(|&x| lane_of(b.ssa, x)).map_or(w, |(x, _)| x);
        // f32 → f64：每个源子向量（4 道）取低半 / 高半（2 道）各自 fpext；f64 → f32：结果的每个子向量由相邻两个源子向量
        // 各 fptrunc（2 道）再拼成 4 道
        if b.ssa.op(o).is::<llvm::FPExtOp>() || b.ssa.op(o).is::<llvm::FPTruncOp>() {
            let ext = b.ssa.op(o).is::<llvm::FPExtOp>();
            let (narrow, wide) = (wi.min(w), wi.max(w));
            let (sn, ln) = (self.sub(narrow), self.sub_lanes(narrow));
            let (sw, lw) = (self.sub(wide), self.sub_lanes(wide));
            let nt = mlircontext::IntoStatic::into_static(b.ssa.value(if ext { operands[0] } else { res }).ty().clone());
            let mut out = Vec::new();
            for q in 0..ic {
                if ext {
                    for t in 0..sn as usize {
                        let x = self.operand(b, operands[0], q, t, sn, parts, uni, at);
                        for h in 0..ln / lw {
                            let mask = Attribute::DenseArray { ty: Type::int(32), values: (0..lw).map(|k| (h * lw + k) as i64).collect() };
                            let h_res = b.ssa.interners().legacy_ty(&vector_ty(&nt, lw));
                            let part = b.value(&llvm::ShuffleVectorOp { v1: x, v2: x, mask, res: h_res, ..Default::default() }, at);
                            out.push(self.widen.widen(b.ssa, o, &[part], vector_ty(&ty, lw), at).expect("分类时查过表"));
                        }
                    }
                } else {
                    let per = (ln / lw) as usize;
                    for t in 0..sn as usize {
                        let halves: Vec<ValueId> = (0..per)
                            .map(|h| {
                                let x = self.operand(b, operands[0], q, t * per + h, sw, parts, uni, at);
                                self.widen.widen(b.ssa, o, &[x], vector_ty(&nt, lw), at).expect("分类时查过表")
                            })
                            .collect();
                        let mut acc = halves[0];
                        let mut n = lw;
                        for &x in &halves[1..] {
                            let mask = Attribute::DenseArray { ty: Type::int(32), values: (0..n + lw).map(|k| k as i64).collect() };
                            // 两边等长才拼得成：每次拼一个 lw 道的块（per = 2 时只拼一次）
                            if n != lw {
                                break;
                            }
                            acc = b.value(&llvm::ShuffleVectorOp { v1: acc, v2: x, mask, res: b.ssa.interners().legacy_ty(&vector_ty(&nt, n + lw)), ..Default::default() }, at);
                            n += lw;
                        }
                        out.push(acc);
                    }
                }
            }
            parts.insert(res, out);
            return;
        }
        // 变宽（整数扩展、窄整数转宽浮点）：每个源子向量逐级取半扩展到结果的整数宽，浮点再同宽转换
        let widening = wi < w && !b.ssa.op(o).is::<llvm::ICmpOp>() && !b.ssa.op(o).is::<llvm::FCmpOp>() && !b.ssa.op(o).is::<llvm::SelectOp>();
        if widening {
            let signed = b.ssa.op(o).is::<llvm::SExtOp>() || b.ssa.op(o).is::<llvm::SIToFPOp>();
            let float = lane_of(b.ssa, res).is_some_and(|(_, f)| f);
            let (si, li) = (self.sub(wi), self.sub_lanes(wi));
            let lo = self.sub_lanes(w);
            let mut out = Vec::new();
            for q in 0..ic {
                for t in 0..si as usize {
                    let x = self.operand(b, operands[0], q, t, si, parts, uni, at);
                    for e in self.extend(b, x, li, wi, w, signed, at) {
                        out.push(if float {
                            // 同宽的整数转浮点：照原来那条 op 建，操作数换成扩展好的整数向量
                            self.widen.widen(b.ssa, o, &[e], vector_ty(&ty, lo), at).expect("分类时查过表")
                        } else {
                            e
                        });
                    }
                }
            }
            parts.insert(res, out);
            return;
        }
        // 同宽的逐元素 op（比较的结果、select 的条件跟着操作数的子向量数）
        let lane_w = if b.ssa.op(o).is::<llvm::ICmpOp>() || b.ssa.op(o).is::<llvm::FCmpOp>() { wi } else { w };
        let (sub, l) = (self.sub(lane_w), self.sub_lanes(lane_w));
        let rt = vector_ty(&ty, l);
        let mut out = Vec::with_capacity(ic * sub as usize);
        for q in 0..ic {
            for t in 0..sub as usize {
                let xs: Vec<ValueId> = operands.iter().map(|&x| self.operand(b, x, q, t, sub, parts, uni, at)).collect();
                out.push(self.widen.widen(b.ssa, o, &xs, rt.clone(), at).expect("分类时查过表"));
            }
        }
        parts.insert(res, out);
    }
}

/// `o` 是两边都从不超过一半宽的整数同样零 / 符号扩展来的乘法，目标有对应的加宽乘（[`VecOp::MulWide`]）：
/// 道宽两倍的向量乘法没有时也能做（`u32 as u64 * u8 as u64` 这类；扩展照常逐级取半，乘法由选指令合成 umull）。
/// 两边都要各道不同（调用方查）：循环不变的一边会铺成宽道的向量，选指令合成不了
fn mul_wide<T: IselTarget>(ssa: &SsaCfg<'_>, o: OpId) -> bool {
    let Some(m) = ssa.op(o).get::<llvm::MulOp>() else { return false };
    let Some(w) = wv(ssa, ssa.op(o).result(0)) else { return false };
    let ext = |v: ValueId| -> Option<(bool, u32)> {
        let d = ssa.value(v).defining_op()?;
        let x = ssa.op(d);
        let (signed, arg) = if let Some(z) = x.get::<llvm::ZExtOp>() {
            (false, z.arg)
        } else {
            (true, x.get::<llvm::SExtOp>()?.arg)
        };
        Some((signed, wv(ssa, arg)?))
    };
    let (Some((sa, wa)), Some((sb, wb))) = (ext(m.lhs), ext(m.rhs)) else { return false };
    sa == sb && wa.max(wb) * 2 <= w && T::vector_op(VecOp::MulWide { signed: sa }, w / 2, false)
}

/// 循环里 `sext(a: n 位) * zext(b: m 位)`（结果 w 位，n ≤ w/2、m < w/2；op_sext_zext 的 `i16 as i64 * u8 as i64`）：
/// zext 那边改成 `sext(zext(b → w/2 位))`——零扩展到 w/2 位后最高位是 0，再符号扩展与直接零扩展相同——两边都成了从不超过一半宽的
/// 符号扩展，按有符号加宽乘向量化（[`mul_wide`]，选指令 smull）。不向量化时 instcombine 把 `sext(zext x)` 折回 `zext x`
fn mixed_mul_to_signed<T: IselTarget>(cx: PassCx<'_>, ssa: &mut SsaCfg<'_>, cfg: &Cfg, l: &Loop) {
    let ops: Vec<OpId> = l.body.iter().flat_map(|&b| ssa.block(cfg.blocks[b]).ops().collect::<Vec<_>>()).collect();
    for o in ops {
        let Some(m) = ssa.op(o).get::<llvm::MulOp>() else { continue };
        let Some(w) = wv(ssa, ssa.op(o).result(0)) else { continue };
        if w < 16 || !T::vector_op(VecOp::MulWide { signed: true }, w / 2, false) {
            continue;
        }
        let sext_w = |v: ValueId| ssa.value(v).defining::<llvm::SExtOp>().and_then(|x| wv(ssa, x.arg));
        let zext_of = |v: ValueId| ssa.value(v).defining::<llvm::ZExtOp>().and_then(|x| Some((x.arg, wv(ssa, x.arg)?)));
        for (k, (s, z)) in [(1usize, (m.lhs, m.rhs)), (0, (m.rhs, m.lhs))] {
            let (Some(n), Some((b, mw))) = (sext_w(s), zext_of(z)) else { continue };
            if n * 2 > w || mw * 2 >= w {
                continue;
            }
            let half = Type::int(w / 2);
            let full = Type::int(w);
            let mut bld = Build::new(ssa, cx.dialects());
            let at = At::Before(o);
            let z2 = bld.value(&llvm::ZExtOp { arg: b, res: bld.ssa.interners().legacy_ty(&half), ..Default::default() }, at);
            let s2 = bld.value(&llvm::SExtOp { arg: z2, res: bld.ssa.interners().legacy_ty(&full), ..Default::default() }, at);
            ssa.op_mut(o).set_operand(k, s2);
            break;
        }
    }
}

/// 循环里 `zext(a: m 位) * zext(b: m' 位)`（结果 w 位）、乘积装得进 n = 2·max(m, m') 位且 n < w：乘法改在 n 位上做再零扩展
/// （同 LLVM 循环向量化的最小位宽分析）——两边从不超过 n/2 位零扩展来，按道宽 n/2 的加宽乘向量化（umull .8h），乘积再加宽加进
/// 累加器（uaddw）。op_bounds 的 `d[i] as u64 * d[i + 3] as u64`：原来两边各扩成 u32 再 umlal 到 u64，每 16 字节 20 条
fn narrow_mul<T: IselTarget>(cx: PassCx<'_>, ssa: &mut SsaCfg<'_>, cfg: &Cfg, l: &Loop) {
    let ops: Vec<OpId> = l.body.iter().flat_map(|&b| ssa.block(cfg.blocks[b]).ops().collect::<Vec<_>>()).collect();
    for o in ops {
        let Some(m) = ssa.op(o).get::<llvm::MulOp>() else { continue };
        let Some(w) = wv(ssa, ssa.op(o).result(0)) else { continue };
        let zext_of = |v: ValueId| ssa.value(v).defining::<llvm::ZExtOp>().and_then(|x| Some((x.arg, wv(ssa, x.arg)?)));
        let (Some((a, wa)), Some((b, wb))) = (zext_of(m.lhs), zext_of(m.rhs)) else { continue };
        let n = (2 * wa.max(wb)).next_power_of_two().max(16);
        if n >= w || !T::vector_op(VecOp::MulWide { signed: false }, n / 2, false) {
            continue;
        }
        let nt = Type::int(n);
        let mut bld = Build::new(ssa, cx.dialects());
        let at = At::Before(o);
        let za = bld.value(&llvm::ZExtOp { arg: a, res: bld.ssa.interners().legacy_ty(&nt), ..Default::default() }, at);
        let zb = bld.value(&llvm::ZExtOp { arg: b, res: bld.ssa.interners().legacy_ty(&nt), ..Default::default() }, at);
        let p = bld.value(&llvm::MulOp { lhs: za, rhs: zb, res: bld.ssa.interners().legacy_ty(&nt), ..Default::default() }, at);
        let res = ssa.op(o).result(0);
        let ty = ssa.value(res).ty_id();
        let wide = Build::new(ssa, cx.dialects()).value(&llvm::ZExtOp { arg: p, res: ty, ..Default::default() }, at);
        ssa.value_mut(res).replace_all_uses(wide);
        ssa.op_mut(o).erase();
    }
}

/// `op` 在循环 `blocks` 里
fn in_loop_op(ssa: &SsaCfg<'_>, r: RegionId, blocks: &[BlockId], op: OpId) -> bool {
    block_in(ssa, op, r).is_some_and(|b| blocks.contains(&b))
}

/// 循环里不用另查就允许的 op：普通读（非 volatile / 原子）、分支；其余要是纯运算（见 [`Plan::analyze`]）
fn allowed(ssa: &SsaCfg<'_>, o: OpId) -> bool {
    let op = ssa.op(o);
    if let Some(ld) = op.get::<llvm::LoadOp>() {
        return !ld.volatile_ && ld.ordering.is_none();
    }
    if let Some(st) = op.get::<llvm::StoreOp>() {
        return !st.volatile_ && st.ordering.is_none();
    }
    op.is::<llvm::BrOp>() || op.is::<llvm::CondBrOp>()
}

/// `o` 是可交换可结合的整数归约运算时：（种类，两个操作数），由 op 自己说（[`crate::behaviors::Widen::reduction`]）
fn red_kind(widen: &WidenTable, ssa: &SsaCfg<'_>, o: OpId) -> Option<(ReduceKind, ValueId, ValueId)> {
    match widen.reduction(ssa, o)? {
        (Reduction::Int(k), x, y) => Some((k, x, y)),
        (Reduction::Ordered, ..) => None,
    }
}

/// 回边值 `n` 是从累加器 `a` 起、同一种归约运算串起来的链（`((a ⊕ x) ⊕ y) ⊕ z`，每环只有下一环用）：
/// （种类，链上另一边的各项，用到累加器的链底 op）
fn red_chain(widen: &WidenTable, ssa: &SsaCfg<'_>, a: ValueId, n: ValueId) -> Option<(ReduceKind, Vec<ValueId>, OpId)> {
    let top = ssa.value(n).defining_op()?;
    let (kind, _, _) = red_kind(widen, ssa, top)?;
    let mut items = Vec::new();
    let mut cur = top;
    for _ in 0..8 {
        let (k, x, y) = red_kind(widen, ssa, cur)?;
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
            ssa.value(v).defining_op().filter(|&d| ssa.value(v).uses().len() == 1 && red_kind(widen, ssa, d).is_some_and(|(k2, ..)| k2 == kind))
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
    let res_id = b.ssa.value(acc).ty_id();
    let res = mlircontext::IntoStatic::into_static(b.ssa.value(acc).ty().clone());
    match kind {
        ReduceKind::Add => b.value(&llvm::AddOp { lhs: acc, rhs: x, res: res_id, ..Default::default() }, at),
        ReduceKind::Mul => b.value(&llvm::MulOp { lhs: acc, rhs: x, res: res_id, ..Default::default() }, at),
        ReduceKind::And => b.value(&llvm::AndOp { lhs: acc, rhs: x, res: res_id, ..Default::default() }, at),
        ReduceKind::Or => b.value(&llvm::OrOp { lhs: acc, rhs: x, res: res_id, ..Default::default() }, at),
        ReduceKind::Xor => b.value(&llvm::XOrOp { lhs: acc, rhs: x, res: res_id, ..Default::default() }, at),
        ReduceKind::SMax => b.value(&llvm::SMaxOp { a: acc, b: x, res: res_id, ..Default::default() }, at),
        ReduceKind::SMin => b.value(&llvm::SMinOp { a: acc, b: x, res: res_id, ..Default::default() }, at),
        ReduceKind::UMax => b.value(&llvm::UMaxOp { a: acc, b: x, res: res_id, ..Default::default() }, at),
        ReduceKind::UMin => b.value(&llvm::UMinOp { a: acc, b: x, res: res_id, ..Default::default() }, at),
    }
}

/// 向量 `v` 横向归约成 `ty` 型标量
fn reduce(b: &mut Build<'_, '_>, kind: ReduceKind, v: ValueId, res: Type<'static>, at: At) -> ValueId {
    // 只交错时累加器本来就是标量
    if crate::alias::fixed_vector(b.ssa.value(v).ty()).is_none() {
        return v;
    }
    match kind {
        ReduceKind::Add => b.value(&llvm::VectorReduceAddOp { in_: v, res: b.ssa.interners().legacy_ty(&res), ..Default::default() }, at),
        ReduceKind::Mul => b.value(&llvm::VectorReduceMulOp { in_: v, res: b.ssa.interners().legacy_ty(&res), ..Default::default() }, at),
        ReduceKind::And => b.value(&llvm::VectorReduceAndOp { in_: v, res: b.ssa.interners().legacy_ty(&res), ..Default::default() }, at),
        ReduceKind::Or => b.value(&llvm::VectorReduceOrOp { in_: v, res: b.ssa.interners().legacy_ty(&res), ..Default::default() }, at),
        ReduceKind::Xor => b.value(&llvm::VectorReduceXorOp { in_: v, res: b.ssa.interners().legacy_ty(&res), ..Default::default() }, at),
        ReduceKind::SMax => b.value(&llvm::VectorReduceSMaxOp { in_: v, res: b.ssa.interners().legacy_ty(&res), ..Default::default() }, at),
        ReduceKind::SMin => b.value(&llvm::VectorReduceSMinOp { in_: v, res: b.ssa.interners().legacy_ty(&res), ..Default::default() }, at),
        ReduceKind::UMax => b.value(&llvm::VectorReduceUMaxOp { in_: v, res: b.ssa.interners().legacy_ty(&res), ..Default::default() }, at),
        ReduceKind::UMin => b.value(&llvm::VectorReduceUMinOp { in_: v, res: b.ssa.interners().legacy_ty(&res), ..Default::default() }, at),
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
pub(super) fn vector_ty(t: &Type<'_>, vf: u64) -> Type<'static> {
    if vf == 1 {
        return mlircontext::IntoStatic::into_static(t.clone());
    }
    mlirformat::Cursor::fixed_type(&alloc::format!("vector<{vf}x{t}>"))
}

/// `ty` 型整数常量（按无符号的位给）
fn int_const(b: &mut Build<'_, '_>, ty: &Type<'static>, v: i64, at: At) -> ValueId {
    b.value(&llvm::ConstantOp { value: Attribute::of_int(v as i128, ty.clone()), res: b.ssa.interners().legacy_ty(&ty), ..Default::default() }, at)
}

/// 标量 `s` 铺满 `vt` 的各道（insertelement 进第 0 道再 shufflevector 全取第 0 道）
pub(super) fn splat(b: &mut Build<'_, '_>, s: ValueId, vt: &Type<'static>, at: At) -> ValueId {
    if crate::alias::fixed_vector(vt).is_none() {
        return s;
    }
    let h_res = b.ssa.interners().legacy_ty(&vt);
    let p = b.value(&llvm::PoisonOp { res: h_res, ..Default::default() }, at);
    let zero = int_const(b, &Type::int(64), 0, at);
    let h_res = b.ssa.interners().legacy_ty(&vt);
    let v = b.value(&llvm::InsertElementOp { vector: p, value: s, position: zero, res: h_res, ..Default::default() }, at);
    let n = lanes_of(vt);
    let mask = Attribute::DenseArray { ty: Type::int(32), values: (0..n).map(|_| 0).collect() };
    b.value(&llvm::ShuffleVectorOp { v1: v, v2: v, mask, res: b.ssa.interners().legacy_ty(&vt), ..Default::default() }, at)
}

/// 各道都是 `c`（`w` 位）的 `vt` 向量：全 0 用 llvm.mlir.zero，否则铺满
fn splat_const(b: &mut Build<'_, '_>, ty: &Type<'static>, vt: &Type<'static>, c: u64, w: u32, at: At) -> ValueId {
    if c == 0 && crate::alias::fixed_vector(vt).is_some() {
        return b.value(&llvm::ZeroOp { res: b.ssa.interners().legacy_ty(&vt), ..Default::default() }, at);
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
/// 整块读 `total` 字节（16 字节一块、最后一块止于末尾与前一块重叠）时第 `x` 个字节在哪一块
fn chunk_of(x: i64, total: i64) -> usize {
    let n = (total + 15) / 16;
    // 前 n - 1 块是 [c·16, c·16 + 16)；其余的归最后一块 [total - 16, total)（total ≤ n·16，所以 (n - 1)·16 ≥ total - 16）
    if x < (n - 1) * 16 { (x / 16) as usize } else { (n - 1) as usize }
}

fn byte_gep(b: &mut Build<'_, '_>, p: ValueId, d: i64, at: At) -> ValueId {
    if d == 0 {
        return p;
    }
    let res = b.ssa.interners().legacy_ty(&b.ty(p));
    b.value(
        &llvm::GEPOp {
            base: p,
            raw_constant_indices: Attribute::dense_array(32, &[d]),
            elem_type: Attribute::Type(Type::int(8)),
            res,
            ..Default::default()
        },
        at,
    )
}

#[cfg(test)]
mod tests {
    use mlircontext::Context;
    use mlirformat::{dialect, Dialects};

    use super::*;
    use crate::PassManager;

    fn run(src: &str) -> String {
        run_with(src, LoopVectorize::aarch64())
    }

    fn run_with(src: &str, pass: LoopVectorize) -> String {
        let mut ds = Dialects::new();
        ds.add(dialect!(Builtin));
        ds.add(dialect!(Llvm));
        let mut ctx = Context::new();
        ds.declare_traits(&mut ctx);
        let mut ssa = ds.parse(&ctx, src, &crate::test_exec()).unwrap();
        PassManager::new().add(pass).run(PassCx::new(&ctx, &ds), &mut ssa, &crate::test_exec()).unwrap();
        ds.print(&ctx, &ssa, false, &crate::test_exec())
    }

    /// 切片迭代器上的 u64 求和（`for w in words(d) { s = s.wrapping_add(w) }` 读合并后的样子）：
    /// VF = 2、IC = 4，向量循环每圈读 4 × vector<2xi64>，收尾 vector.reduce.add，原循环留作余数循环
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
        assert_eq!(got.matches("llvm.load").count(), 5, "4 个整向量读 + 余数循环的标量读：{got}");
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
        // 向量循环 4 套 × 2 道 = 8 次逐道 fadd，加余数循环 1 次
        assert_eq!(got.matches("llvm.fadd").count(), 9, "{got}");
    }

    /// 除以常量（没有 VecOp 的纯运算）：不试 [`Mode::Lanes`] 时（x86）只交错，向量循环里 udiv 抄 4 份，加余数循环 1 份；
    /// AArch64 默认（LANEDIV 已转默认，19b09d3a8）按道做标量除法、累加走 <2 x i64>：udiv 8 份 + 余数循环 1 份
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
        let mut pass = LoopVectorize::aarch64();
        pass.exp.lanediv = false;
        let got = run_with(src, pass);
        assert!(!got.contains("vector"), "{got}");
        assert_eq!(got.matches("llvm.udiv").count(), 5, "{got}");
        let got = run(src);
        assert_eq!(got.matches("llvm.udiv").count(), 9, "{got}");
        assert!(got.contains("vector<2xi64>") && got.contains("vector.reduce.add"), "{got}");
    }

    /// [`Mode::Lanes`]（AArch64）：`s += x / 7 - x % 3` 按道做标量除法（8 份 + 余数循环 1 份），减法与累加走 <2 x i64>
    #[test]
    fn sdiv_lanes_vector_accumulate() {
        let src = r#"llvm.func @f(%p: !llvm.ptr, %e: !llvm.ptr) -> i64 {
  %c0 = llvm.mlir.constant(0 : i64) : i64
  %c3 = llvm.mlir.constant(3 : i64) : i64
  %c7 = llvm.mlir.constant(7 : i64) : i64
  llvm.br ^bb1(%p, %c0 : !llvm.ptr, i64)
^bb1(%q: !llvm.ptr, %s: i64):
  %done = llvm.icmp "eq" %q, %e : !llvm.ptr
  llvm.cond_br %done, ^bb3, ^bb2
^bb2:
  %x = llvm.load %q {alignment = 1 : i64} : !llvm.ptr -> i64
  %y = llvm.sdiv %x, %c7 : i64
  %z = llvm.srem %x, %c3 : i64
  %d = llvm.sub %y, %z : i64
  %s2 = llvm.add %s, %d : i64
  %q2 = llvm.getelementptr %q[8] : (!llvm.ptr) -> !llvm.ptr, i8
  llvm.br ^bb1(%q2, %s2 : !llvm.ptr, i64)
^bb3:
  llvm.return %s : i64
}
"#;
        let mut pass = LoopVectorize::aarch64();
        pass.exp.lanediv = true;
        let got = run_with(src, pass);
        assert_eq!(got.matches("llvm.sdiv").count(), 9, "{got}");
        assert_eq!(got.matches("llvm.srem").count(), 9, "{got}");
        // 标量读 8 份 + 余数循环 1 份，没有向量读
        assert_eq!(got.matches("llvm.load").count(), 9, "{got}");
        assert_eq!(got.lines().filter(|l| l.contains("llvm.sub") && l.contains("vector<2xi64>")).count(), 4, "{got}");
        assert!(got.contains("vector.reduce.add"), "{got}");
    }

    /// 开关 MLIRUNO_EXP_VLOOPCNT：按剩余字节数往下数的环（`n ≥ 8`、每圈 n − 8，指针另走）——向量循环里出口的归纳变量换成
    /// 向量圈数计数器（次数检查里 lshr 算出 n，回边 `icmp ne c − 1, 0`），收尾按 n 推回剩余字节数；关着时照旧
    #[test]
    fn vloopcnt_counts_down_to_zero() {
        let src = r#"llvm.func @f(%p: !llvm.ptr, %len: i64) -> i64 {
  %c0 = llvm.mlir.constant(0 : i64) : i64
  %c8 = llvm.mlir.constant(8 : i64) : i64
  %cm8 = llvm.mlir.constant(-8 : i64) : i64
  llvm.br ^bb1(%p, %len, %c0 : !llvm.ptr, i64, i64)
^bb1(%q: !llvm.ptr, %n: i64, %s: i64):
  %go = llvm.icmp "uge" %n, %c8 : i64
  llvm.cond_br %go, ^bb2, ^bb3
^bb2:
  %x = llvm.load %q {alignment = 8 : i64} : !llvm.ptr -> i64
  %s2 = llvm.add %s, %x : i64
  %n2 = llvm.add %n, %cm8 : i64
  %q2 = llvm.getelementptr %q[8] : (!llvm.ptr) -> !llvm.ptr, i8
  llvm.br ^bb1(%q2, %n2, %s2 : !llvm.ptr, i64, i64)
^bb3:
  llvm.return %s : i64
}
"#;
        let off = run_with(src, LoopVectorize::aarch64());
        let mut pass = LoopVectorize::aarch64();
        pass.exp.vloopcnt = true;
        let on = run_with(src, pass);
        assert!(off.contains("vector<2xi64>") && on.contains("vector<2xi64>"), "{off}\n{on}");
        assert!(!off.contains("llvm.lshr"), "{off}");
        assert!(on.contains("llvm.lshr") && on.contains("llvm.shl"), "{on}");
        assert!(on.contains("llvm.icmp \"ne\""), "{on}");
    }

    /// VLOOPCNT 不能用在出口的归纳变量还当地址下标的环上（`p[i]`、`i < n`）：part_addr 用它重算 base[i]，换成计数器就读错地址
    /// （第十二轮 op_stride_load / op_bounds 校验值不一致）——照旧按原归纳变量判出口，不出计数器的 lshr
    #[test]
    fn vloopcnt_skips_index_iv() {
        let src = r#"llvm.func @f(%p: !llvm.ptr, %n: i64) -> i64 {
  %c0 = llvm.mlir.constant(0 : i64) : i64
  %c1 = llvm.mlir.constant(1 : i64) : i64
  llvm.br ^bb1(%c0, %c0 : i64, i64)
^bb1(%i: i64, %s: i64):
  %go = llvm.icmp "ult" %i, %n : i64
  llvm.cond_br %go, ^bb2, ^bb3
^bb2:
  %a = llvm.getelementptr %p[%i] : (!llvm.ptr, i64) -> !llvm.ptr, i64
  %x = llvm.load %a {alignment = 8 : i64} : !llvm.ptr -> i64
  %s2 = llvm.add %s, %x : i64
  %i2 = llvm.add %i, %c1 : i64
  llvm.br ^bb1(%i2, %s2 : i64, i64)
^bb3:
  llvm.return %s : i64
}
"#;
        let mut pass = LoopVectorize::aarch64();
        pass.exp.vloopcnt = true;
        let on = run_with(src, pass);
        assert!(on.contains("vector<2xi64>"), "{on}");
        assert!(!on.contains("llvm.lshr"), "{on}");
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

    /// 步长读（每圈前进 3 字节、读 1 字节，stride_load 的样子）：逐道拼 16 道再逐级扩展比原循环还慢（估算见
    /// `gather_pays`），不向量化，只交错，每份地址各加 3 字节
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

    /// 逐元素映射（没有归约、只有写）：两个 noalias 参数，别名层证明读写不重叠，整向量读写
    #[test]
    fn map_noalias() {
        let src = r#"llvm.func @f(%p: !llvm.ptr {llvm.noalias}, %e: !llvm.ptr, %o: !llvm.ptr {llvm.noalias}) {
  %c3 = llvm.mlir.constant(3 : i32) : i32
  llvm.br ^bb1(%p, %o : !llvm.ptr, !llvm.ptr)
^bb1(%q: !llvm.ptr, %w: !llvm.ptr):
  %done = llvm.icmp "eq" %q, %e : !llvm.ptr
  llvm.cond_br %done, ^bb3, ^bb2
^bb2:
  %x = llvm.load %q {alignment = 4 : i64} : !llvm.ptr -> i32
  %y = llvm.mul %x, %c3 : i32
  llvm.store %y, %w {alignment = 4 : i64} : i32, !llvm.ptr
  %q2 = llvm.getelementptr %q[4] : (!llvm.ptr) -> !llvm.ptr, i8
  %w2 = llvm.getelementptr %w[4] : (!llvm.ptr) -> !llvm.ptr, i8
  llvm.br ^bb1(%q2, %w2 : !llvm.ptr, !llvm.ptr)
^bb3:
  llvm.return
}
"#;
        let got = run(src);
        assert!(got.contains(": vector<4xi32>, !llvm.ptr"), "整向量写：{got}");
    }

    /// 逐元素映射、两个指针不带 noalias：别名层证不出，次数检查里加运行时检查（区间不重叠才进向量循环）
    #[test]
    fn map_runtime_check() {
        let src = r#"llvm.func @f(%p: !llvm.ptr, %e: !llvm.ptr, %o: !llvm.ptr) {
  %c3 = llvm.mlir.constant(3 : i32) : i32
  llvm.br ^bb1(%p, %o : !llvm.ptr, !llvm.ptr)
^bb1(%q: !llvm.ptr, %w: !llvm.ptr):
  %done = llvm.icmp "eq" %q, %e : !llvm.ptr
  llvm.cond_br %done, ^bb3, ^bb2
^bb2:
  %x = llvm.load %q {alignment = 4 : i64} : !llvm.ptr -> i32
  %y = llvm.mul %x, %c3 : i32
  llvm.store %y, %w {alignment = 4 : i64} : i32, !llvm.ptr
  %q2 = llvm.getelementptr %q[4] : (!llvm.ptr) -> !llvm.ptr, i8
  %w2 = llvm.getelementptr %w[4] : (!llvm.ptr) -> !llvm.ptr, i8
  llvm.br ^bb1(%q2, %w2 : !llvm.ptr, !llvm.ptr)
^bb3:
  llvm.return
}
"#;
        let got = run(src);
        assert!(got.contains(": vector<4xi32>, !llvm.ptr") && got.contains("llvm.udiv"), "{got}");
    }

    /// 结构体数组的 u64 字段（每圈前进 16 字节、读 8 字节）：逐道拼成 vector<2xi64> 只省得了一条加法、又多两条放道，
    /// 估算不划算（gather_pays）→ 只交错：4 个标量累加器，每份地址各加 16 字节
    #[test]
    fn strided_gather() {
        let src = r#"llvm.func @f(%p: !llvm.ptr, %e: !llvm.ptr) -> i64 {
  %c0 = llvm.mlir.constant(0 : i64) : i64
  llvm.br ^bb1(%p, %c0 : !llvm.ptr, i64)
^bb1(%q: !llvm.ptr, %s: i64):
  %done = llvm.icmp "eq" %q, %e : !llvm.ptr
  llvm.cond_br %done, ^bb3, ^bb2
^bb2:
  %f = llvm.getelementptr %q[8] : (!llvm.ptr) -> !llvm.ptr, i8
  %x = llvm.load %f {alignment = 8 : i64} : !llvm.ptr -> i64
  %s2 = llvm.add %s, %x : i64
  %q2 = llvm.getelementptr %q[16] : (!llvm.ptr) -> !llvm.ptr, i8
  llvm.br ^bb1(%q2, %s2 : !llvm.ptr, i64)
^bb3:
  llvm.return %s : i64
}
"#;
        let got = run(src);
        assert!(!got.contains("vector<"), "{got}");
        assert_eq!(got.matches("llvm.load").count(), 5, "4 份交错 + 余数循环：{got}");
    }

    /// 结构体数组的 u32 与 u8 字段（每圈前进 12 字节，struct_aos 去掉乘法的样子）：逐道拼 / 整块读的向量版都估算不划算
    /// （gather_pays）→ 只交错：4 份标量（每份读 u32、u8 各一次），加余数循环。实测（统筹 bench，2026-12-16）：曾改成逐道拼
    /// 再向量化（1e7f838c2，已撤），op_struct_aos 从 1.06× 慢到 1.70×，只交错才是对的
    #[test]
    fn strided_gather_mixed_width() {
        let src = r#"llvm.func @f(%p: !llvm.ptr, %e: !llvm.ptr) -> i64 {
  %c0 = llvm.mlir.constant(0 : i64) : i64
  llvm.br ^bb1(%p, %c0 : !llvm.ptr, i64)
^bb1(%q: !llvm.ptr, %s: i64):
  %done = llvm.icmp "eq" %q, %e : !llvm.ptr
  llvm.cond_br %done, ^bb3, ^bb2
^bb2:
  %x = llvm.load %q {alignment = 4 : i64} : !llvm.ptr -> i32
  %f = llvm.getelementptr %q[10] : (!llvm.ptr) -> !llvm.ptr, i8
  %w = llvm.load %f {alignment = 1 : i64} : !llvm.ptr -> i8
  %xe = llvm.zext %x : i32 to i64
  %we = llvm.zext %w : i8 to i64
  %t = llvm.add %xe, %we : i64
  %s2 = llvm.add %s, %t : i64
  %q2 = llvm.getelementptr %q[12] : (!llvm.ptr) -> !llvm.ptr, i8
  llvm.br ^bb1(%q2, %s2 : !llvm.ptr, i64)
^bb3:
  llvm.return %s : i64
}
"#;
        let got = run(src);
        assert!(!got.contains("vector<"), "{got}");
        assert_eq!(got.matches("llvm.load").count(), 10, "4 份交错各读两次 + 余数循环两次：{got}");
    }

    /// struct_aos：`s += p.x as u64 * p.w as u64`（x: u32、w: u8，每圈 12 字节）：步长读逐道拼的向量版估算不划算（gather_pays）
    /// → 只交错：4 份标量乘加，加余数循环。实测（统筹 bench，2026-12-16）：逐道拼再按加宽乘向量化（1e7f838c2，已撤）让
    /// op_struct_aos 从 1.06× 慢到 1.70×
    #[test]
    fn mul_wide_struct_fields() {
        let src = r#"llvm.func @f(%p: !llvm.ptr, %e: !llvm.ptr) -> i64 {
  %c0 = llvm.mlir.constant(0 : i64) : i64
  llvm.br ^bb1(%p, %c0 : !llvm.ptr, i64)
^bb1(%q: !llvm.ptr, %s: i64):
  %done = llvm.icmp "eq" %q, %e : !llvm.ptr
  llvm.cond_br %done, ^bb3, ^bb2
^bb2:
  %x = llvm.load %q {alignment = 4 : i64} : !llvm.ptr -> i32
  %f = llvm.getelementptr %q[10] : (!llvm.ptr) -> !llvm.ptr, i8
  %w = llvm.load %f {alignment = 1 : i64} : !llvm.ptr -> i8
  %xe = llvm.zext %x : i32 to i64
  %we = llvm.zext %w : i8 to i64
  %m = llvm.mul %xe, %we : i64
  %s2 = llvm.add %s, %m : i64
  %q2 = llvm.getelementptr %q[12] : (!llvm.ptr) -> !llvm.ptr, i8
  llvm.br ^bb1(%q2, %s2 : !llvm.ptr, i64)
^bb3:
  llvm.return %s : i64
}
"#;
        let got = run(src);
        assert!(!got.contains("vector<"), "{got}");
        assert_eq!(got.matches("llvm.mul").count(), 5, "4 份交错 + 余数循环：{got}");
    }

    /// `for i in 0..n { s += i }`（basic.rs 的 sum_to）：归约项是归纳变量本身——按道建步长向量
    /// splat(i) + <0, 1, 2, 3>（第二套 + <4, 5, 6, 7>，依此类推 4 套），VF = 4；不能把原循环头的块参数铺满（它不支配向量循环，EntryLivein）
    #[test]
    fn iv_as_term_widened() {
        let src = r#"llvm.func @f(%n: i32) -> i32 {
  %c1 = llvm.mlir.constant(1 : i32) : i32
  %c0 = llvm.mlir.constant(0 : i32) : i32
  llvm.br ^bb1(%c0, %c0 : i32, i32)
^bb1(%s: i32, %i: i32):
  %more = llvm.icmp "ugt" %n, %i : i32
  llvm.cond_br %more, ^bb2, ^bb3
^bb2:
  %s2 = llvm.add %s, %i : i32
  %i2 = llvm.add %i, %c1 : i32
  llvm.br ^bb1(%s2, %i2 : i32, i32)
^bb3:
  llvm.return %s : i32
}
"#;
        let got = run(src);
        assert!(got.contains("dense<[0, 1, 2, 3]>") && got.contains("dense<[4, 5, 6, 7]>") && got.contains("llvm.intr.vector.reduce.add"), "{got}");
    }

    /// 次数是常量 16、整个展开不大（sha1 填 words[16] 的循环）：留给 llvm-loop-unroll 整个展开，不向量化
    #[test]
    fn small_constant_trip_left_to_unroll() {
        let src = r#"llvm.func @f(%p: !llvm.ptr) -> i32 {
  %c0 = llvm.mlir.constant(0 : i64) : i64
  %c1 = llvm.mlir.constant(1 : i64) : i64
  %c16 = llvm.mlir.constant(16 : i64) : i64
  %z = llvm.mlir.constant(0 : i32) : i32
  llvm.br ^bb1(%c0, %z : i64, i32)
^bb1(%i: i64, %s: i32):
  %more = llvm.icmp "ult" %i, %c16 : i64
  llvm.cond_br %more, ^bb2, ^bb3
^bb2:
  %a = llvm.getelementptr %p[%i] : (!llvm.ptr, i64) -> !llvm.ptr, i32
  %x = llvm.load %a : !llvm.ptr -> i32
  %s2 = llvm.add %s, %x : i32
  %i2 = llvm.add %i, %c1 : i64
  llvm.br ^bb1(%i2, %s2 : i64, i32)
^bb3:
  llvm.return %s : i32
}
"#;
        let got = run(src);
        assert!(!got.contains("vector<"), "{got}");
    }

    /// u8 读、u64 累加（sum_u8）：VF 按最窄的 u8 定为 16，一次读 vector<16xi8>，逐级取半扩展成 8 个 <2xi64> 累加
    #[test]
    fn sum_u8_split() {
        let src = r#"llvm.func @f(%p: !llvm.ptr, %e: !llvm.ptr) -> i64 {
  %c0 = llvm.mlir.constant(0 : i64) : i64
  llvm.br ^bb1(%p, %c0 : !llvm.ptr, i64)
^bb1(%q: !llvm.ptr, %s: i64):
  %done = llvm.icmp "eq" %q, %e : !llvm.ptr
  llvm.cond_br %done, ^bb3, ^bb2
^bb2:
  %x = llvm.load %q : !llvm.ptr -> i8
  %w = llvm.zext %x : i8 to i64
  %s2 = llvm.add %s, %w : i64
  %q2 = llvm.getelementptr %q[1] : (!llvm.ptr) -> !llvm.ptr, i8
  llvm.br ^bb1(%q2, %s2 : !llvm.ptr, i64)
^bb3:
  llvm.return %s : i64
}
"#;
        let got = run(src);
        assert!(got.contains("-> vector<16xi8>") && got.contains("vector<8xi8> to vector<8xi16>") && got.contains("llvm.intr.vector.reduce.add"), "{got}");
        // 16 道 → 8 个 <2xi64>：三级共 2 + 4 + 8 = 14 次扩展，交错 2 套
        assert_eq!(got.matches("llvm.zext").count(), 2 * 14 + 1, "{got}");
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

    /// `for (x, y) in a.iter().zip(b) { *y = *x as f64 }`：每个 <4xf32> 取半各 fpext 成 <2xf64>
    #[test]
    fn fpext_widened() {
        let src = r#"llvm.func @f(%p: !llvm.ptr {llvm.noalias}, %e: !llvm.ptr, %o: !llvm.ptr {llvm.noalias}) {
  llvm.br ^bb1(%p, %o : !llvm.ptr, !llvm.ptr)
^bb1(%q: !llvm.ptr, %w: !llvm.ptr):
  %done = llvm.icmp "eq" %q, %e : !llvm.ptr
  llvm.cond_br %done, ^bb3, ^bb2
^bb2:
  %x = llvm.load %q {alignment = 4 : i64} : !llvm.ptr -> f32
  %y = llvm.fpext %x : f32 to f64
  llvm.store %y, %w {alignment = 8 : i64} : f64, !llvm.ptr
  %q2 = llvm.getelementptr %q[4] : (!llvm.ptr) -> !llvm.ptr, i8
  %w2 = llvm.getelementptr %w[8] : (!llvm.ptr) -> !llvm.ptr, i8
  llvm.br ^bb1(%q2, %w2 : !llvm.ptr, !llvm.ptr)
^bb3:
  llvm.return
}
"#;
        let got = run(src);
        assert!(got.contains("vector<2xf32> to vector<2xf64>") && got.contains("-> vector<4xf32>"), "{got}");
    }

    /// `*y = *x as f32`（f64 → f32）：两个 <2xf64> 各 fptrunc 成 <2xf32>，再拼成 <4xf32> 写。
    /// 两个 64 位向量拼 128 位由选指令选成 zip1 v.2d（5b f9cde83ab）
    #[test]
    fn fptrunc_narrowed() {
        let src = r#"llvm.func @f(%p: !llvm.ptr {llvm.noalias}, %e: !llvm.ptr, %o: !llvm.ptr {llvm.noalias}) {
  llvm.br ^bb1(%p, %o : !llvm.ptr, !llvm.ptr)
^bb1(%q: !llvm.ptr, %w: !llvm.ptr):
  %done = llvm.icmp "eq" %q, %e : !llvm.ptr
  llvm.cond_br %done, ^bb3, ^bb2
^bb2:
  %x = llvm.load %q {alignment = 8 : i64} : !llvm.ptr -> f64
  %y = llvm.fptrunc %x : f64 to f32
  llvm.store %y, %w {alignment = 4 : i64} : f32, !llvm.ptr
  %q2 = llvm.getelementptr %q[8] : (!llvm.ptr) -> !llvm.ptr, i8
  %w2 = llvm.getelementptr %w[4] : (!llvm.ptr) -> !llvm.ptr, i8
  llvm.br ^bb1(%q2, %w2 : !llvm.ptr, !llvm.ptr)
^bb3:
  llvm.return
}
"#;
        let got = run(src);
        assert!(got.contains("vector<2xf64> to vector<2xf32>") && got.contains(": vector<4xf32>, !llvm.ptr"), "{got}");
    }

    /// `for c in d.chunks_exact(2) { s += c[0] as i8 as i64 + c[1] as i64 }`：两个字节读步长 2、组内偏移 0 / 1，成对的交错访问——
    /// 每个子向量连续读两个 <16xi8>，shufflevector 取偶道 / 奇道（不逐道拼）
    #[test]
    fn interleaved_pair() {
        let src = r#"llvm.func @f(%p: !llvm.ptr, %e: !llvm.ptr) -> i64 {
  %c0 = llvm.mlir.constant(0 : i64) : i64
  llvm.br ^bb1(%p, %c0 : !llvm.ptr, i64)
^bb1(%q: !llvm.ptr, %s: i64):
  %done = llvm.icmp "eq" %q, %e : !llvm.ptr
  llvm.cond_br %done, ^bb3, ^bb2
^bb2:
  %a = llvm.load %q {alignment = 1 : i64} : !llvm.ptr -> i8
  %q1 = llvm.getelementptr %q[1] : (!llvm.ptr) -> !llvm.ptr, i8
  %b = llvm.load %q1 {alignment = 1 : i64} : !llvm.ptr -> i8
  %sa = llvm.sext %a : i8 to i64
  %zb = llvm.zext %b : i8 to i64
  %m = llvm.add %sa, %zb : i64
  %s2 = llvm.add %s, %m : i64
  %q2 = llvm.getelementptr %q[2] : (!llvm.ptr) -> !llvm.ptr, i8
  llvm.br ^bb1(%q2, %s2 : !llvm.ptr, i64)
^bb3:
  llvm.return %s : i64
}
"#;
        let got = run(src);
        assert!(got.contains("llvm.intr.vector.reduce.add"), "{got}");
        assert!(got.contains("[0, 2, 4, 6, 8, 10, 12, 14, 16, 18, 20, 22, 24, 26, 28, 30]") && got.contains("[1, 3, 5, 7"), "偶道 / 奇道：{got}");
        assert!(got.matches("llvm.insertelement").count() < 4, "不逐道拼（至多累加器初值）：{got}");
    }

    /// op_sext_zext 的 `c[0] as i8 as i64 + i16::from_le_bytes(c) as i64 * c[1] as i64`：一边符号扩展、一边零扩展，zext 改写成 sext(zext → i32) 后按有符号加宽乘向量化
    /// op_bounds：`d[i] as u64 * d[i + 3] as u64` 的乘积装得进 16 位：乘法在 i16 道上做（umull .8h），乘积再零扩展加进 i64 累加器
    #[test]
    fn narrow_byte_product() {
        let src = r#"llvm.func @f(%p: !llvm.ptr, %e: !llvm.ptr) -> i64 {
  %c0 = llvm.mlir.constant(0 : i64) : i64
  llvm.br ^bb1(%p, %c0 : !llvm.ptr, i64)
^bb1(%q: !llvm.ptr, %s: i64):
  %done = llvm.icmp "eq" %q, %e : !llvm.ptr
  llvm.cond_br %done, ^bb3, ^bb2
^bb2:
  %a = llvm.load %q {alignment = 1 : i64} : !llvm.ptr -> i8
  %q3 = llvm.getelementptr %q[3] : (!llvm.ptr) -> !llvm.ptr, i8
  %b = llvm.load %q3 {alignment = 1 : i64} : !llvm.ptr -> i8
  %za = llvm.zext %a : i8 to i64
  %zb = llvm.zext %b : i8 to i64
  %m = llvm.mul %za, %zb : i64
  %s2 = llvm.add %s, %m : i64
  %q1 = llvm.getelementptr %q[1] : (!llvm.ptr) -> !llvm.ptr, i8
  llvm.br ^bb1(%q1, %s2 : !llvm.ptr, i64)
^bb3:
  llvm.return %s : i64
}
"#;
        let got = run(src);
        assert!(got.contains("llvm.intr.vector.reduce.add"), "{got}");
        assert!(got.lines().any(|l| l.contains("llvm.mul") && l.contains("xi16>")), "乘法在 i16 道上：{got}");
        assert!(!got.lines().any(|l| l.contains("llvm.mul") && l.contains("xi64>")), "{got}");
    }

    #[test]
    fn mixed_ext_mul_widened() {
        let src = r#"llvm.func @f(%p: !llvm.ptr, %e: !llvm.ptr) -> i64 {
  %c0 = llvm.mlir.constant(0 : i64) : i64
  llvm.br ^bb1(%p, %c0 : !llvm.ptr, i64)
^bb1(%q: !llvm.ptr, %s: i64):
  %done = llvm.icmp "eq" %q, %e : !llvm.ptr
  llvm.cond_br %done, ^bb3, ^bb2
^bb2:
  %a = llvm.load %q {alignment = 1 : i64} : !llvm.ptr -> i16
  %q1 = llvm.getelementptr %q[1] : (!llvm.ptr) -> !llvm.ptr, i8
  %b = llvm.load %q1 {alignment = 1 : i64} : !llvm.ptr -> i8
  %sa = llvm.sext %a : i16 to i64
  %zb = llvm.zext %b : i8 to i64
  %m = llvm.mul %sa, %zb : i64
  %c = llvm.load %q {alignment = 1 : i64} : !llvm.ptr -> i8
  %sc = llvm.sext %c : i8 to i64
  %t = llvm.add %s, %sc : i64
  %s2 = llvm.add %t, %m : i64
  %q2 = llvm.getelementptr %q[2] : (!llvm.ptr) -> !llvm.ptr, i8
  llvm.br ^bb1(%q2, %s2 : !llvm.ptr, i64)
^bb3:
  llvm.return %s : i64
}
"#;
        let got = run(src);
        assert!(got.contains("llvm.intr.vector.reduce.add") && got.lines().any(|l| l.contains("llvm.mul") && l.contains("vector<2xi64>")), "{got}");
    }
}
