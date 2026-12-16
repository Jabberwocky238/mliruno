//! `LoopRotate`：把"头里判断"的循环转成"先判断一次、再在回边上判断"（LLVM `LoopRotatePass`；mliruno 专有，`llvm-loop-rotate`）。
//!
//! ```text
//! P: br H(init)                         P: <H 的 op（参数换成 init）>; cond_br c0, B(..), X(..)
//! H(a): <op>; cond_br c, B(..), X(..)   B(..): ...
//! B: ...                          ⇒     L: <H 的 op（参数换成 next）>; cond_br c1, B(..), X(..)
//! L: br H(next)                         X(..): ...
//! ```
//!
//! - 条件：一条回边 `L → H`，`L` 以只跳 `H` 的 `llvm.br` 结束（还没转过）；从循环外只有 `P` 进头，`P` 以只跳 `H` 的 `llvm.br` 结束；
//!   `H` 以 `llvm.cond_br` 结束，一个后继 `B` 在循环里、一个 `X` 在外，`B`、`X` 都只有 `H` 一个前驱；`H` 里的 op 不超过 `max-header`
//!   个、没有 `alloca` 与 `noduplicate` / `convergent` 调用。
//! - `H` 里定义、在 `H` 外用到的值改由 `B`（用处被 `B` 支配时）或 `X`（被 `X` 支配时）的块参数接；都不是就不转。
//! - 每轮少一次跳转；入口的判断多数时候是常量，之后的 instcombine 折掉。
//! - 出口块挪到回边块紧后面：回边上只要一条跳回循环的条件跳转，出口顺序落下。

use alloc::vec::Vec;

use mlircontext::{ApInt, BlockId, OpId, RegionId, Traits, ValueId};
use mlirformat::ConstQuery;
use mlirformat::dialects::llvm;
use mlirformat::{At, Exec, Mapping, SsaCfg, Use};

use super::loops::{block_in, edge_operands, loops, Cfg, Loop};
use crate::passes::manager::{isolated_children, run_each};
use super::super::super::conversions::Build;
use crate::{BranchTable, Pass, PassCx, PassError};

/// 循环转成先判断一次、回边上判断
pub struct LoopRotate {
    max_header: usize,
    branches: BranchTable,
    /// 只做 [`exit_uses_via_next`]、不转循环（放在 instcombine 之后：它会把 gep(gep p[8])[-8] 折回 p）
    exit_only: bool,
    /// 试验开关（建 pass 时读一次）
    exp: RotateExp,
}

/// [`LoopRotate`] 的试验开关
#[derive(Debug, Clone, Copy)]
struct RotateExp {
    /// MLIRUNO_EXP_ROTEXIT：出口块另有前驱时先拆出口边
    rotexit: bool,
    /// MLIRUNO_EXP_PTRIV：下标 → 指针归纳变量
    ptriv: bool,
    /// MLIRUNO_EXP_LSR
    lsr: bool,
    /// MLIRUNO_EXP_CMPNEXT：等号比较改比加过步长的值（[`cmp_via_next`]）
    cmpnext: bool,
    /// MLIRUNO_EXP_ARGOFF：差一个常量偏移的指针块参数合并（[`offset_args`]）
    argoff: bool,
    /// MLIRUNO_EXP_SWITCH1：只剩一个分支的 switch 换成 icmp + cond_br（[`single_case_switch`]）
    switch1: bool,
    /// MLIRUNO_EXP_LOADCARRY：上一圈读过的元素沿回边带过来（[`carry_loads`]）
    loadcarry: bool,
    /// MLIRUNO_EXP_ROTMULTI：多条回边先合成一个回边块再转（[`LoopRotate::merge_latches`]）
    rotmulti: bool,
}

impl Default for LoopRotate {
    fn default() -> Self {
        Self::with_flags(&[])
    }
}

impl LoopRotate {
    /// 同 [`LoopRotate::new`]，另外打开 `flags` 里列出的试验开关（`MLIRUNO_EXP_*` 的名字，与环境变量取并）
    pub fn with_flags(flags: &[&str]) -> Self {
        let on = |n: &str| std::env::var_os(n).is_some() || flags.contains(&n);
        let exp = RotateExp { rotexit: on("MLIRUNO_EXP_ROTEXIT"), ptriv: on("MLIRUNO_EXP_PTRIV"), lsr: on("MLIRUNO_EXP_LSR"), cmpnext: on("MLIRUNO_EXP_CMPNEXT"), argoff: on("MLIRUNO_EXP_ARGOFF"), switch1: on("MLIRUNO_EXP_SWITCH1"), loadcarry: on("MLIRUNO_EXP_LOADCARRY"), rotmulti: on("MLIRUNO_EXP_ROTMULTI") };
        Self { max_header: 16, branches: BranchTable::upstream(), exit_only: false, exp }
    }
}

impl LoopRotate {
    /// 头里最多 16 个 op
    pub fn new() -> Self {
        Self::default()
    }

    /// 只把循环外对归纳变量旧值的用处改用新值（[`exit_uses_via_next`]），不转循环：放在最后一次 instcombine 之后
    pub fn exit_uses_only(mut self) -> Self {
        self.exit_only = true;
        self
    }

    /// 头里最多几个 op（复制两份）
    pub fn max_header(mut self, n: usize) -> Self {
        self.max_header = n;
        self
    }
}

impl Pass for LoopRotate {
    fn name(&self) -> &str {
        if self.exit_only { "llvm-loop-exit-iv" } else { "llvm-loop-rotate" }
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, op: OpId, exec: &dyn Exec) -> Result<(), PassError> {
        let ctx = cx.ctx();
        if !ctx.has_trait(ssa.op(op).data(), Traits::IS_ISOLATED_FROM_ABOVE) || ssa.op(op).is::<mlirformat::dialects::builtin::ModuleOp>() {
            let children = isolated_children(ctx, ssa, op);
            return run_each(self, cx, ssa, children, exec);
        }
        for r in ssa.op(op).regions().to_vec() {
            if self.exit_only {
                exit_uses_via_next(cx, ssa, r);
                // 验证中：开关 MLIRUNO_EXP_PTRIV（下标 → 指针归纳变量；在向下数之前，之后 i 可能只剩退出判断）
                if self.exp.ptriv {
                    ptr_iv(cx, ssa, r);
                    drop_lockstep(cx, ssa, r);
                    count_down_eq(cx, ssa, r);
                }
                // 验证中：开关 MLIRUNO_EXP_LSR
                if self.exp.lsr {
                    count_down_rem(cx, ssa, r);
                }
                // 验证中：开关 MLIRUNO_EXP_LOADCARRY
                if self.exp.loadcarry {
                    carry_loads(cx, ssa, r);
                }
                // 验证中：开关 MLIRUNO_EXP_SWITCH1
                if self.exp.switch1 {
                    single_case_switch(cx, ssa, r);
                }
                // 验证中：开关 MLIRUNO_EXP_CMPNEXT
                if self.exp.cmpnext {
                    cmp_via_next(cx, ssa, r);
                }
                // 验证中：开关 MLIRUNO_EXP_ARGOFF
                if self.exp.argoff {
                    offset_args(cx, ssa, r, &self.branches);
                }
                continue;
            }
            for _ in 0..256 {
                if !self.rotate_one(cx, ssa, r) {
                    break;
                }
            }
        }
        Ok(())
    }
}

/// 循环外对归纳变量旧值的用处改用新值（LLVM LSR 的一小块）：循环头的块参数 p，回边传回 q = gep p[C] 或 add p, C（C 常量）；
/// 循环外、被 q 所在块支配的 p 的用处换成 q - C（gep q[-C] / add q, -C）。p 在 q 之后就没人用了，寄存器分配能把 q 与 p 放进
/// 同一个寄存器，读 p 再加步长合成后变址（`ldr x, [p], #8`），回边上也不再拷贝。serde_json 的 SWAR：找到转义字符的出口用 p 算位置
fn exit_uses_via_next(cx: PassCx<'_>, ssa: &mut SsaCfg<'_>, r: RegionId) {
    let Some(cfg) = Cfg::new(ssa, r) else { return };
    let mut fixes: Vec<(OpId, usize, ValueId, ValueId)> = Vec::new();
    for l in loops(&cfg) {
        let [latch] = l.latches[..] else { continue };
        let hb = cfg.blocks[l.header];
        let lb = cfg.blocks[latch];
        let Some(t) = ssa.block(lb).last_op() else { continue };
        let next: Option<Vec<ValueId>> = if let Some(br) = ssa.op(t).get::<llvm::BrOp>() {
            (br.dest == hb).then_some(br.dest_operands)
        } else if let Some(cb) = ssa.op(t).get::<llvm::CondBrOp>() {
            if cb.true_dest == hb && cb.false_dest != hb {
                Some(cb.true_dest_operands)
            } else if cb.false_dest == hb && cb.true_dest != hb {
                Some(cb.false_dest_operands)
            } else {
                None
            }
        } else {
            None
        };
        let Some(next) = next else { continue };
        let args = ssa.block(hb).args().to_vec();
        if next.len() != args.len() {
            continue;
        }
        for (&p, &q) in args.iter().zip(&next) {
            // q = gep p[C]（只有常量下标）或 add p, C
            // gep 只认一个常量下标（结构体字段那种多下标的逐个取反不对）；add 只认 64 位（常量按 i64 取负）
            let one_index = |g: &llvm::GEPOp| matches!(&g.raw_constant_indices, mlircontext::Attribute::DenseArray { values, .. } if values.len() == 1);
            let step_gep = ssa.value(q).defining::<llvm::GEPOp>().filter(|g| g.base == p && g.dynamic_indices.is_empty() && one_index(g));
            let step_add = ssa
                .value(q)
                .defining::<llvm::AddOp>()
                .filter(|a| a.lhs == p && ssa.const_u64(a.rhs).is_some() && ssa.value(q).ty().scalar_int_width() == Some(64));
            if step_gep.is_none() && step_add.is_none() {
                continue;
            }
            let Some(qb) = ssa.value(q).defining_op().and_then(|d| ssa.op(d).parent_block()).and_then(|b| cfg.index(b)) else { continue };
            for u in ssa.value(p).uses() {
                let Some(ub) = ssa.op(u.op).parent_block().and_then(|b| cfg.index(b)) else { continue };
                if !l.contains(ub) && cfg.dominates(qb, ub) {
                    fixes.push((u.op, u.index as usize, p, q));
                }
            }
        }
    }
    for (user, i, p, q) in fixes {
        let at = At::Before(user);
        let mut b = Build::new(ssa, cx.dialects());
        let prev = if let Some(g) = b.ssa.value(q).defining::<llvm::GEPOp>() {
            let mlircontext::Attribute::DenseArray { ty, values } = &g.raw_constant_indices else { continue };
            let neg: Option<Vec<i64>> = values.iter().map(|&k| k.checked_neg()).collect();
            let Some(neg) = neg else { continue };
            // 负偏移：去掉 nuw，只留 inbounds
            let flags = g.no_wrap_flags.as_ref().and_then(mlircontext::Attribute::as_i64);
            let no_wrap_flags = flags.map(|f| f & 3).filter(|&f| f != 0).map(|f| mlircontext::Attribute::of_int(f as i128, mlircontext::Type::int(32)));
            let ng = llvm::GEPOp {
                base: q,
                dynamic_indices: Vec::new(),
                raw_constant_indices: mlircontext::Attribute::DenseArray { ty: ty.clone(), values: neg.into_boxed_slice() },
                no_wrap_flags,
                ..g.clone()
            };
            b.value(&ng, at)
        } else {
            let a = b.ssa.value(q).defining::<llvm::AddOp>().expect("前面查过");
            let Some(c) = b.ssa.const_u64(a.rhs) else { continue };
            let ty_id = b.ssa.value(q).ty_id();
            let ty = mlircontext::IntoStatic::into_static(b.ssa.value(q).ty().clone());
            let nc = b.value(&llvm::ConstantOp { value: mlircontext::Attribute::of_int((-(c as i64)) as i128, ty.clone()), res: ty_id, ..Default::default() }, at);
            b.value(&llvm::AddOp { lhs: q, rhs: nc, res: ty_id, ..Default::default() }, at)
        };
        if ssa.op(user).operands().get(i) == Some(&p) {
            ssa.op_mut(user).set_operand(i, prev);
        }
    }
}

/// 验证中（MLIRUNO_EXP_CMPNEXT）：等号比较改比加过常量的值：`q = add p, K` 与 `icmp eq/ne p, C`，p 只给这两处用、q 的块
/// 支配比较的块（同一块时 q 挪到比较之前）时，改成 `icmp eq/ne q, C + K`（模 2ʷ 下等价）。p 在 q 之后就死了，q 与 p 能占同一个寄存器，回边上不再拷贝，
/// 减 1 与比较合成 subs（同 LLVM LSR 让出口比较用 IV.next）。hashbrown reserve_rehash 的计数器：`sub x5, x3, #1; cmp x3, #1;
/// b.eq; mov x3, x5` → `subs; b.eq`
fn cmp_via_next(cx: PassCx<'_>, ssa: &mut SsaCfg<'_>, r: RegionId) {
    let Some(cfg) = Cfg::new(ssa, r) else { return };
    let mut todo: Vec<(OpId, OpId, u64)> = Vec::new();
    for &b in ssa.region(r).blocks() {
        for o in ssa.block(b).ops() {
            let Some(ic) = ssa.op(o).get::<llvm::ICmpOp>() else { continue };
            if !matches!(ic.predicate, llvm::ICmpPredicate::Eq | llvm::ICmpPredicate::Ne) {
                continue;
            }
            let (p, c) = match (ssa.const_u64(ic.lhs), ssa.const_u64(ic.rhs)) {
                (None, Some(c)) => (ic.lhs, c),
                (Some(c), None) => (ic.rhs, c),
                _ => continue,
            };
            let Some(w) = ssa.value(p).ty().scalar_int_width() else { continue };
            let uses = ssa.value(p).uses();
            if uses.len() != 2 {
                continue;
            }
            let Some(other) = uses.iter().map(|u| u.op).find(|&u| u != o) else { continue };
            let Some(ob) = ssa.op(other).parent_block() else { continue };
            let same = ob == b;
            if !same && !matches!((cfg.index(ob), cfg.index(b)), (Some(x), Some(y)) if cfg.dominates(x, y)) {
                continue;
            }
            let k = if let Some(a) = ssa.op(other).get::<llvm::AddOp>() {
                match (a.lhs == p, a.rhs == p) {
                    (true, false) => ssa.const_u64(a.rhs),
                    (false, true) => ssa.const_u64(a.lhs),
                    _ => None,
                }
            } else if let Some(sb) = ssa.op(other).get::<llvm::SubOp>() {
                if sb.lhs == p && sb.rhs != p { ssa.const_u64(sb.rhs).map(|k| k.wrapping_neg()) } else { None }
            } else {
                None
            };
            let Some(k) = k else { continue };
            // 常量要支配比较（挪 q 到比较之前时）
            let k_ok = !same || ssa.op(other).operands().iter().all(|&v| v == p || ssa.value(v).defining_op().and_then(|d| ssa.op(d).parent_block()).is_some_and(|db| db != b) || ssa.value(v).defining_op().is_some_and(|d| ssa.op(d).parent_block() == Some(b) && before(ssa, d, o)));
            if !k_ok {
                continue;
            }
            todo.push((o, other, ApInt::low_bits(c.wrapping_add(k), w)));
        }
    }
    for (ic_op, step, nc) in todo {
        let Some(ic) = ssa.op(ic_op).get::<llvm::ICmpOp>() else { continue };
        let q = ssa.op(step).result(0);
        let ty_id = ssa.value(q).ty_id();
        let ty = mlircontext::IntoStatic::into_static(ssa.value(q).ty().clone());
        let w = ty.scalar_int_width().unwrap_or(64);
        let lit = if w >= 64 { nc as i64 } else { ((nc << (64 - w)) as i64) >> (64 - w) };
        if ssa.op(step).parent_block() == ssa.op(ic_op).parent_block() && !before(ssa, step, ic_op) {
            ssa.op_mut(step).detach();
            ssa.op_mut(step).insert(At::Before(ic_op));
        }
        let mut b = Build::new(ssa, cx.dialects());
        let cv = b.value(&llvm::ConstantOp { value: mlircontext::Attribute::of_int(lit as i128, ty.clone()), res: ty_id, ..Default::default() }, At::Before(ic_op));
        let h_res = mlircontext::Ty::I1;
        let nic = b.value(&llvm::ICmpOp { lhs: q, rhs: cv, predicate: ic.predicate, res: h_res, ..Default::default() }, At::Before(ic_op));
        let old = ssa.op(ic_op).result(0);
        ssa.value_mut(old).replace_all_uses(nic);
        ssa.op_mut(ic_op).erase();
    }
}

/// 验证中（MLIRUNO_EXP_LOADCARRY）：环头里读 `B[i + c - 1]` 与 `B[i + c]`（头每圈都执行、回边块被它支配）（同一个环外的基址、同样的单个动态
/// 下标的 gep、同类型），i 每圈加 1、环里没有可能写内存的 op 时，这一圈的 `B[i + c - 1]` 就是上一圈读到的 `B[i + c]`：头上加
/// 一个块参数，回边传这一圈读到的 `B[i + c]`，前置块里读第一圈的 `B[i0 + c - 1]`，删掉环里那次读（同 LLVM 转环后 GVN 的
/// 跨回边读转发）。core::slice::sort 的 drift::create_run 找升序段：`!is_less(&v[i], &v[i - 1])` 每圈两次读 → 一次
fn carry_loads(cx: PassCx<'_>, ssa: &mut SsaCfg<'_>, r: RegionId) {
    let Some(cfg) = Cfg::new(ssa, r) else { return };
    let mut todo = Vec::new();
    for l in loops(&cfg) {
        let [latch] = l.latches[..] else { continue };
        let hb = cfg.blocks[l.header];
        let Some(lt) = ssa.block(cfg.blocks[latch]).last_op() else { continue };
        let Some((next, _)) = latch_split(ssa, lt, hb) else { continue };
        let args = ssa.block(hb).args().to_vec();
        if next.len() != args.len() {
            continue;
        }
        let Some(pre) = l.entering(&cfg) else { continue };
        let Some(pt) = ssa.block(cfg.blocks[pre]).last_op() else { continue };
        let Some(pbr) = ssa.op(pt).get::<llvm::BrOp>() else { continue };
        if pbr.dest != hb || pbr.dest_operands.len() != args.len() {
            continue;
        }
        let ops: Vec<OpId> = ssa.block(hb).ops().collect();
        // 环里（各块）不写内存
        let writes = l.body.iter().any(|&bi| ssa.block(cfg.blocks[bi]).ops().any(|o| !crate::alias::clobbers(cx.ctx(), cx.dialects(), ssa, o).is_empty()));
        if writes {
            continue;
        }
        let in_loop = |b: BlockId| cfg.index(b).is_some_and(|i| l.contains(i));
        let outside = |v: ValueId| match ssa.value(v).def() {
            mlirformat::Def::Result(d, _) => block_in(ssa, d, r).is_none_or(|b| !in_loop(b)),
            mlirformat::Def::Arg(b, _) => !in_loop(b),
            mlirformat::Def::Forward => false,
        };
        // 每圈加 1 的头参数
        let step1 = |k: usize| ssa.value(next[k]).defining::<llvm::AddOp>().is_some_and(|a| a.lhs == args[k] && ssa.const_u64(a.rhs) == Some(1));
        // 读：（op，基址，gep 的元素类型，下标相对头参数 k 的常量偏移）
        let mut reads: Vec<(OpId, ValueId, llvm::GEPOp, usize, i64)> = Vec::new();
        for &o in &ops {
            let Some(ld) = ssa.op(o).get::<llvm::LoadOp>() else { continue };
            if ld.volatile_ || ld.ordering.is_some() {
                continue;
            }
            let Some(g) = ssa.value(ld.addr).defining::<llvm::GEPOp>() else { continue };
            let [idx] = g.dynamic_indices[..] else { continue };
            let one = matches!(&g.raw_constant_indices, mlircontext::Attribute::DenseArray { values, .. } if values.len() == 1);
            if !one || !outside(g.base) {
                continue;
            }
            let (k, c) = if let Some(k) = args.iter().position(|&a| a == idx) {
                (k, 0)
            } else if let Some(a) = ssa.value(idx).defining::<llvm::AddOp>()
                && let Some(k) = args.iter().position(|&x| x == a.lhs)
                && let Some(c) = ssa.const_u64(a.rhs)
            {
                (k, c as i64)
            } else {
                continue;
            };
            if step1(k) {
                reads.push((o, g.base, g, k, c));
            }
        }
        'pair: for (i, (o1, b1, g1, k1, c1)) in reads.iter().enumerate() {
            for (o2, b2, g2, k2, c2) in &reads[..] {
                if o1 == o2 || b1 != b2 || k1 != k2 || c2.checked_sub(*c1) != Some(1) || g1.elem_type != g2.elem_type || g1.raw_constant_indices != g2.raw_constant_indices {
                    continue;
                }
                let (Some(l1), Some(l2)) = (ssa.op(*o1).get::<llvm::LoadOp>(), ssa.op(*o2).get::<llvm::LoadOp>()) else { continue };
                if l1.res != l2.res {
                    continue;
                }
                todo.push((pt, lt, hb, *o1, *o2, *k1, *c1, g1.clone(), pbr.dest_operands[*k1]));
                let _ = i;
                break 'pair;
            }
        }
    }
    for (pt, lt, hb, o1, o2, _k, c1, g, i0) in todo {
        let Some(l1) = ssa.op(o1).get::<llvm::LoadOp>() else { continue };
        let ity_id = ssa.value(i0).ty_id();
        let ity = mlircontext::IntoStatic::into_static(ssa.value(i0).ty().clone());
        let at = At::Before(pt);
        let mut b = Build::new(ssa, cx.dialects());
        let idx0 = if c1 == 0 {
            i0
        } else {
            let k = b.value(&llvm::ConstantOp { value: mlircontext::Attribute::of_int(c1 as i128, ity.clone()), res: ity_id, ..Default::default() }, at);
            b.value(&llvm::AddOp { lhs: i0, rhs: k, res: ity_id, ..Default::default() }, at)
        };
        let a0 = b.value(&llvm::GEPOp { dynamic_indices: alloc::vec![idx0], ..g }, at);
        let v0 = b.value(&llvm::LoadOp { addr: a0, ..l1.clone() }, at);
        let carried = ssa.op(o2).result(0);
        let arg_ty = ssa.interners().legacy_type(l1.res).clone();
        let h_ty = ssa.interners().legacy_ty(&arg_ty);
        let arg = ssa.block_mut(hb).add_arg(h_ty, None);
        // 前置块的 br、回边的 cond_br 各多送一个
        if let Some(mut br) = ssa.op(pt).get::<llvm::BrOp>() {
            br.dest_operands.push(v0);
            let mut b = Build::new(ssa, cx.dialects());
            b.op(&br, At::Before(pt));
            ssa.op_mut(pt).erase();
        }
        if let Some(mut cb) = ssa.op(lt).get::<llvm::CondBrOp>() {
            if cb.true_dest == hb { cb.true_dest_operands.push(carried) } else { cb.false_dest_operands.push(carried) }
            let mut b = Build::new(ssa, cx.dialects());
            b.op(&cb, At::Before(lt));
            ssa.op_mut(lt).erase();
        }
        let old = ssa.op(o1).result(0);
        ssa.value_mut(old).replace_all_uses(arg);
        ssa.op_mut(o1).erase();
    }
}

/// 验证中（MLIRUNO_EXP_SWITCH1）：只有一个分支的 `llvm.switch` 换成 `icmp eq` + `cond_br`。simplify-cfg 对分支值取决于本块
/// 块参数的留着不换（给前驱的 switch 线程化用），这里已是最后一次 CFG 化简之后：留到选指令的 switch 把 i32 值符号扩展到
/// 64 位再比（`sub w8, w8, #1; sxtw x0, w8; cmp x0, #0; b.eq`），换成比较后合成 `subs; b.eq`。miniz_oxide find_match 的
/// `probes_left -= 1; if probes_left == 0`。只换分支值是本块里加减常量算出来的
fn single_case_switch(cx: PassCx<'_>, ssa: &mut SsaCfg<'_>, r: RegionId) {
    let blocks = ssa.region(r).blocks().to_vec();
    for b in blocks {
        let Some(t) = ssa.block(b).last_op() else { continue };
        let Some(sw) = ssa.op(t).get::<llvm::SwitchOp>() else { continue };
        let [dest] = sw.case_destinations[..] else { continue };
        // 只换"本块里刚加减过常量的值"（计数器减 1 后马上比较，能合成 subs）：别的（大状态机的分派）换成带实参的 cond_br
        // 只会在边上多拷贝（inflate decompress +31）
        let counter = ssa.value(sw.value).defining_op().is_some_and(|d| {
            ssa.op(d).parent_block() == Some(b)
                && (ssa.op(d).get::<llvm::AddOp>().is_some_and(|a| ssa.const_u64(a.rhs).is_some())
                    || ssa.op(d).get::<llvm::SubOp>().is_some_and(|a| ssa.const_u64(a.rhs).is_some()))
        });
        if !counter {
            continue;
        }
        let Some(values) = super::super::super::conversions::case_values(&sw.case_values) else { continue };
        let [k] = values[..] else { continue };
        let ty_id = ssa.value(sw.value).ty_id();
        let ty = mlircontext::IntoStatic::into_static(ssa.value(sw.value).ty().clone());
        let Some(w) = ty.scalar_int_width() else { continue };
        let k = if w >= 64 { k } else { (k << (64 - w)) >> (64 - w) };
        // switch 的权重：缺省在前；cond_br：真边（分支）在前
        let weights = sw.branch_weights.as_ref().and_then(|a| a.ints()).filter(|w: &Vec<i64>| w.len() == 2);
        let branch_weights = weights.and_then(|w| mlircontext::NamedAttr::of("branch_weights", mlircontext::Attribute::dense_i32(&[w[1], w[0]])).value);
        let at = At::Before(t);
        let mut bld = Build::new(ssa, cx.dialects());
        let kv = bld.value(&llvm::ConstantOp { value: mlircontext::Attribute::of_int(k as i128, ty.clone()), res: ty_id, ..Default::default() }, at);
        let c = bld.value(&llvm::ICmpOp { lhs: sw.value, rhs: kv, predicate: llvm::ICmpPredicate::Eq, res: mlircontext::Ty::I1, ..Default::default() }, at);
        bld.op(
            &llvm::CondBrOp {
                condition: c,
                branch_weights,
                true_dest: dest,
                true_dest_operands: sw.case_operands.clone(),
                false_dest: sw.default_destination,
                false_dest_operands: sw.default_operands.clone(),
                ..Default::default()
            },
            at,
        );
        ssa.op_mut(t).erase();
    }
}

/// 沿常量偏移的 `getelementptr` 追到根：（根，字节偏移）
fn ptr_root(ssa: &SsaCfg<'_>, mut v: ValueId) -> (ValueId, i64) {
    let mut off = 0i64;
    for _ in 0..8 {
        let Some(g) = ssa.value(v).defining::<llvm::GEPOp>() else { break };
        let Some(d) = crate::alias::gep_offset(ssa, &g, &crate::alias::LlvmLayout::<crate::alias::P64>::new()) else { break };
        let Some(o) = off.checked_add(d) else { break };
        off = o;
        v = g.base;
    }
    (v, off)
}

/// 验证中（MLIRUNO_EXP_ARGOFF）：块 B 的两个指针块参数 a、b，每条入边上传进来的都满足 a = b + d（d 同一个常量，按常量偏移的
/// gep 追到同一个根比偏移）时，B 里的 a 换成 `gep b[d]`、a 从 B 与各前驱的终结符上去掉。core::slice::sort 的 partition：
/// 出口块同时接 gap（= lst − 8）与 lst，循环里旧的 lst 因此活过回边判断、每圈多一次加法与一次拷贝；循环头上同样的形状
/// （gap 总落后 lst 一个元素）也一并合掉
fn offset_args(cx: PassCx<'_>, ssa: &mut SsaCfg<'_>, r: RegionId, branches: &BranchTable) {
    for _ in 0..32 {
        let mut job = None;
        'b: for &b in ssa.region(r).blocks().iter().skip(1) {
            let args = ssa.block(b).args().to_vec();
            if args.len() < 2 {
                continue;
            }
            let mut preds: Vec<BlockId> = Vec::new();
            for u in ssa.block(b).preds() {
                let Some(pb) = ssa.op(u.op).parent_block() else { continue 'b };
                if !preds.contains(&pb) {
                    preds.push(pb);
                }
            }
            let mut ins: Vec<Vec<ValueId>> = Vec::new();
            for &pb in &preds {
                let Some((_, _, v)) = edge_operands(ssa, branches, pb, b) else { continue 'b };
                if v.len() != args.len() {
                    continue 'b;
                }
                ins.push(v);
            }
            if ins.is_empty() {
                continue;
            }
            let is_ptr = |v: ValueId| crate::alias::is_llvm_ptr(ssa.value(v).ty());
            for i in 0..args.len() {
                if !is_ptr(args[i]) {
                    continue;
                }
                for j in 0..args.len() {
                    if i == j || !is_ptr(args[j]) {
                        continue;
                    }
                    let mut d: Option<i64> = None;
                    let ok = ins.iter().all(|e| {
                        let ((ri, oi), (rj, oj)) = (ptr_root(ssa, e[i]), ptr_root(ssa, e[j]));
                        let Some(dd) = oi.checked_sub(oj) else { return false };
                        ri == rj && *d.get_or_insert(dd) == dd
                    });
                    if let (true, Some(d)) = (ok, d)
                        && i32::try_from(d).is_ok()
                    {
                        job = Some((b, i, j, d, preds.clone()));
                        break 'b;
                    }
                }
            }
        }
        let Some((b, i, j, d, preds)) = job else { return };
        let (xi, xj) = (ssa.block(b).args()[i], ssa.block(b).args()[j]);
        let repl = if d == 0 {
            xj
        } else {
            let at = ssa.block(b).first_op().map_or(At::End(b), At::Before);
            let res_id = ssa.value(xj).ty_id();
            let res = mlircontext::IntoStatic::into_static(ssa.value(xj).ty().clone());
            let mut bld = Build::new(ssa, cx.dialects());
            bld.value(
                &llvm::GEPOp {
                    base: xj,
                    raw_constant_indices: mlircontext::Attribute::dense_array(32, &[d]),
                    elem_type: mlircontext::Attribute::Type(mlircontext::Type::int(8)),
                    res: res_id,
                    ..Default::default()
                },
                at,
            )
        };
        ssa.value_mut(xi).replace_all_uses(repl);
        for pb in preds {
            let Some((term, k, mut v)) = edge_operands(ssa, branches, pb, b) else { continue };
            v.remove(i);
            if let Some(h) = branches.get(ssa.op(term).data().name()) {
                h.set_operands(ssa, term, k, v);
            }
        }
        ssa.block_mut(b).erase_arg(i);
    }
}

/// 同一块里 `a` 在 `b` 之前
fn before(ssa: &SsaCfg<'_>, a: OpId, b: OpId) -> bool {
    let Some(blk) = ssa.op(a).parent_block() else { return false };
    for o in ssa.block(blk).ops() {
        if o == a {
            return true;
        }
        if o == b {
            return false;
        }
    }
    false
}

/// 下标归纳变量换成指针归纳变量（LLVM LSR 的主体）：头参数 i 回边上传 i + 1，循环里 `gep base[i]` 或 `gep base[i + inv]`
/// （base、inv 在循环外定义，单个动态下标）时，给头添一个指针参数 p：前置块里 p₀ = gep base[i₀ (+ inv)]，回边上 p' = gep p[1]，
/// 原 gep 的用处换成 p。同一 (base, inv, 元素类型) 的 gep 共用一个 p。之后读写的地址就是头参数本身，选指令能合成后变址
/// （ldr / str [p], #stride），i 若只剩退出判断再交给向下数。新 gep 不带 inbounds / nuw（回边上最后一圈可能越过末尾一个元素之外）
fn ptr_iv(cx: PassCx<'_>, ssa: &mut SsaCfg<'_>, r: RegionId) {
    let Some(cfg) = Cfg::new(ssa, r) else { return };
    // 每个循环：（前置块终结符，回边块终结符，头，i 的入口值，各组（gep 模板，inv，要换的 gep 们））。只在 i 除了自增之外的用处
    // 全部能换成指针时做（之后 i 只剩退出判断，交给向下数）——换一部分、i 还留着别的用处时只是多一个归纳变量（aarch64 的
    // [base, i, lsl #k] 寻址本来就不要额外指令）
    type Group = (llvm::GEPOp, Option<ValueId>, Vec<OpId>);
    let mut todo: Vec<(OpId, OpId, BlockId, ValueId, Vec<Group>)> = Vec::new();
    for l in loops(&cfg) {
        let [latch] = l.latches[..] else { continue };
        let (hb, lb) = (cfg.blocks[l.header], cfg.blocks[latch]);
        let Some(lt) = ssa.block(lb).last_op() else { continue };
        let next: Vec<ValueId> = if let Some(br) = ssa.op(lt).get::<llvm::BrOp>() {
            if br.dest != hb { continue }
            br.dest_operands
        } else if let Some(cb) = ssa.op(lt).get::<llvm::CondBrOp>() {
            if cb.true_dest == hb && cb.false_dest != hb { cb.true_dest_operands } else if cb.false_dest == hb && cb.true_dest != hb { cb.false_dest_operands } else { continue }
        } else {
            continue;
        };
        let Some(pre) = l.entering(&cfg) else { continue };
        let pb = cfg.blocks[pre];
        let Some(pt) = ssa.block(pb).last_op() else { continue };
        let Some(pbr) = ssa.op(pt).get::<llvm::BrOp>() else { continue };
        let args = ssa.block(hb).args().to_vec();
        if pbr.dest != hb || pbr.dest_operands.len() != args.len() || next.len() != args.len() {
            continue;
        }
        let outside = |v: ValueId| match ssa.value(v).def() {
            mlirformat::Def::Result(d, _) => block_in(ssa, d, r).and_then(|b| cfg.index(b)).is_some_and(|b| !l.contains(b)),
            mlirformat::Def::Arg(b, _) => cfg.index(b).is_none_or(|b| !l.contains(b)),
            mlirformat::Def::Forward => false,
        };
        let in_loop = |o: OpId| block_in(ssa, o, r).and_then(|b| cfg.index(b)).is_some_and(|b| l.contains(b));
        // v 的用处全是能换的 gep（单个动态下标 v、基址在循环外）时给出它们；only_geps：只看 gep 用处（v 是 i 本身时，
        // 它的加法用处由外面分别处理）
        let geps_of = |v: ValueId, only_geps: bool| -> Option<Vec<(OpId, llvm::GEPOp)>> {
            let mut out = Vec::new();
            for u in ssa.value(v).uses() {
                if only_geps && !ssa.op(u.op).is::<llvm::GEPOp>() {
                    continue;
                }
                let g = ssa.op(u.op).get::<llvm::GEPOp>()?;
                let single = matches!(&g.raw_constant_indices, mlircontext::Attribute::DenseArray { values, .. } if values.len() == 1);
                if !in_loop(u.op) || g.dynamic_indices != [v] || !outside(g.base) || !single {
                    return None;
                }
                out.push((u.op, g));
            }
            Some(out)
        };
        let mut found = None;
        for (k, &i) in args.iter().enumerate() {
            if ssa.value(i).ty().scalar_int_width() != Some(64) {
                continue;
            }
            let q = next[k];
            let Some(a) = ssa.value(q).defining::<llvm::AddOp>() else { continue };
            if a.lhs != i || ssa.const_u64(a.rhs) != Some(1) {
                continue;
            }
            let Some(q_op) = ssa.value(q).defining_op() else { continue };
            // 只在之后能把 i 消掉时换：退出判断是 `i + 1 == n` / `!= n`（n 在循环外，向下数的等号形状）。换了指针而 i 还得留着时
            // 只是多一个归纳变量（miniz / serde_json 的循环各大几条）
            let exit_eq = ssa.op(lt).get::<llvm::CondBrOp>().is_some_and(|cb| {
                let exit_true = cb.true_dest != hb;
                ssa.value(cb.condition).defining::<llvm::ICmpOp>().is_some_and(|ic| {
                    ((ic.predicate == llvm::ICmpPredicate::Eq && exit_true) || (ic.predicate == llvm::ICmpPredicate::Ne && !exit_true))
                        && ((ic.lhs == q && outside(ic.rhs)) || (ic.rhs == q && outside(ic.lhs)))
                })
            });
            if !exit_eq {
                continue;
            }
            let mut groups: Vec<Group> = Vec::new();
            let mut ok = true;
            for u in ssa.value(i).uses() {
                if u.op == q_op {
                    continue;
                }
                let x = ssa.op(u.op);
                let (v, inv) = if x.is::<llvm::GEPOp>() {
                    (i, None)
                } else if let Some(ad) = x.get::<llvm::AddOp>() {
                    let other = if ad.lhs == i { ad.rhs } else { ad.lhs };
                    if !in_loop(u.op) || !outside(other) {
                        ok = false;
                        break;
                    }
                    (x.result(0), Some(other))
                } else {
                    ok = false;
                    break;
                };
                let Some(gs) = geps_of(v, inv.is_none()) else {
                    ok = false;
                    break;
                };
                for (go, g) in gs {
                    match groups.iter_mut().find(|(t, ginv, _)| t.base == g.base && t.elem_type == g.elem_type && *ginv == inv) {
                        Some(grp) => {
                            if !grp.2.contains(&go) {
                                grp.2.push(go)
                            }
                        }
                        None => groups.push((g, inv, alloc::vec![go])),
                    }
                }
            }
            if ok && !groups.is_empty() {
                found = Some((pbr.dest_operands[k], groups));
                break;
            }
        }
        if let Some((i0, groups)) = found {
            todo.push((pt, lt, hb, i0, groups));
        }
    }
    for (mut pt, mut lt, hb, i0, groups) in todo {
      for (t, inv, geps) in groups {
        let mut b = Build::new(ssa, cx.dialects());
        let at = At::Before(pt);
        let idx0 = match inv {
            Some(inv) => {
                let ty = b.ssa.value(i0).ty_id();
                b.value(&llvm::AddOp { lhs: i0, rhs: inv, res: ty, ..Default::default() }, at)
            }
            None => i0,
        };
        let p0 = b.value(&llvm::GEPOp { dynamic_indices: alloc::vec![idx0], no_wrap_flags: None, ..t.clone() }, at);
        let pty = ssa.value(p0).ty_id();
        let p = ssa.block_mut(hb).add_arg(pty, None);
        // 前置块：br 多送 p₀
        let Some(mut br) = ssa.op(pt).get::<llvm::BrOp>() else { continue };
        br.dest_operands.push(p0);
        let mut b = Build::new(ssa, cx.dialects());
        let npt = b.op(&br, At::Before(pt));
        ssa.op_mut(pt).erase();
        pt = npt;
        // 回边：p' = gep p[1]，回边终结符多送 p'
        let mut b = Build::new(ssa, cx.dialects());
        let i64t = mlircontext::Type::int(64);
        let h_res = b.ssa.interners().legacy_ty(&i64t);
        let one = b.value(&llvm::ConstantOp { value: mlircontext::Attribute::of_int(1, i64t.clone()), res: h_res, ..Default::default() }, At::Before(lt));
        let pn = b.value(&llvm::GEPOp { base: p, dynamic_indices: alloc::vec![one], no_wrap_flags: None, ..t.clone() }, At::Before(lt));
        let nlt = if let Some(mut br) = ssa.op(lt).get::<llvm::BrOp>() {
            br.dest_operands.push(pn);
            let mut b = Build::new(ssa, cx.dialects());
            b.op(&br, At::Before(lt))
        } else if let Some(mut cb) = ssa.op(lt).get::<llvm::CondBrOp>() {
            if cb.true_dest == hb { cb.true_dest_operands.push(pn) } else { cb.false_dest_operands.push(pn) }
            let mut b = Build::new(ssa, cx.dialects());
            b.op(&cb, At::Before(lt))
        } else {
            continue;
        };
        ssa.op_mut(lt).erase();
        lt = nlt;
        for g in geps {
            let gr = ssa.op(g).result(0);
            ssa.value_mut(gr).replace_all_uses(p);
            let idx = ssa.op(g).operands().get(1).copied();
            ssa.op_mut(g).erase();
            // 下标 i + inv 没人用了就删（留着它 i 就多一个用处，之后的向下数认不出）
            if let Some(ix) = idx
                && inv.is_some()
                && !ssa.value(ix).has_uses()
                && let Some(d) = ssa.value(ix).defining_op()
                && ssa.op(d).is::<llvm::AddOp>()
            {
                ssa.op_mut(d).erase();
            }
        }
      }
    }
}

/// 回边块以 `cond_br` 结束、一边回头一边出去时：（回边终结符，回边那一侧的实参，出口那一侧是真边吗）
fn latch_split(ssa: &SsaCfg<'_>, lt: OpId, hb: BlockId) -> Option<(Vec<ValueId>, bool)> {
    let cb = ssa.op(lt).get::<llvm::CondBrOp>()?;
    if cb.true_dest == hb && cb.false_dest != hb {
        Some((cb.true_dest_operands, false))
    } else if cb.false_dest == hb && cb.true_dest != hb {
        Some((cb.false_dest_operands, true))
    } else {
        None
    }
}

/// 把块参数 k 从头上去掉：前置块的 br、回边的 cond_br 都少送这一个（调用方保证参数已没有别的用处）
fn drop_header_arg(cx: PassCx<'_>, ssa: &mut SsaCfg<'_>, pt: OpId, lt: OpId, hb: BlockId, k: usize) {
    if let Some(mut br) = ssa.op(pt).get::<llvm::BrOp>() {
        br.dest_operands.remove(k);
        let mut b = Build::new(ssa, cx.dialects());
        b.op(&br, At::Before(pt));
        ssa.op_mut(pt).erase();
    }
    if let Some(mut cb) = ssa.op(lt).get::<llvm::CondBrOp>() {
        if cb.true_dest == hb { cb.true_dest_operands.remove(k); } else { cb.false_dest_operands.remove(k); }
        let mut b = Build::new(ssa, cx.dialects());
        b.op(&cb, At::Before(lt));
        ssa.op_mut(lt).erase();
    }
}

/// 同步计数器合并（LSR / IndVars 的一小块）：头参数 b 与 i 都每圈 +1（回边上 b' = b + 1、i' = i + 1），b 只给 b' 用、b' 只出现在
/// 回边终结符上（回边与出口两侧）、退出判断是 `i' == n` 时，出口那侧的 b' 换成前置块里算的 b₀ + (n − i₀)，b 与 b' 删掉。kern::sort 的 collect：
/// Vec 的长度每圈 +1，只在出口写回
fn drop_lockstep(cx: PassCx<'_>, ssa: &mut SsaCfg<'_>, r: RegionId) {
    loop {
        let Some(cfg) = Cfg::new(ssa, r) else { return };
        let mut job = None;
        'l: for l in loops(&cfg) {
            let [latch] = l.latches[..] else { continue };
            let (hb, lb) = (cfg.blocks[l.header], cfg.blocks[latch]);
            let Some(lt) = ssa.block(lb).last_op() else { continue };
            let Some((next, _)) = latch_split(ssa, lt, hb) else { continue };
            let Some(pre) = l.entering(&cfg) else { continue };
            let Some(pt) = ssa.block(cfg.blocks[pre]).last_op() else { continue };
            let Some(pbr) = ssa.op(pt).get::<llvm::BrOp>() else { continue };
            let args = ssa.block(hb).args().to_vec();
            if pbr.dest != hb || pbr.dest_operands.len() != args.len() || next.len() != args.len() {
                continue;
            }
            let step1 = |k: usize| {
                ssa.value(next[k]).defining::<llvm::AddOp>().is_some_and(|a| a.lhs == args[k] && ssa.const_u64(a.rhs) == Some(1))
                    && ssa.value(args[k]).ty().scalar_int_width() == Some(64)
            };
            let ivs: Vec<usize> = (0..args.len()).filter(|&k| step1(k)).collect();
            for &kb in &ivs {
                let (b, bn) = (args[kb], next[kb]);
                // b 只给 b' 用；b' 只在回边终结符上
                if ssa.value(b).uses().len() != 1 || !ssa.value(bn).uses().iter().all(|u| u.op == lt) {
                    continue;
                }
                // 退出判断是 `i' == n`（真边出去）或 `i' != n`（假边出去）、i 也每圈 +1、n 在循环外：趟数 = n − i₀，
                // b 的终值 = b₀ + (n − i₀)，在前置块里算好，和 i' 怎么变（之后向下数会改它）无关
                let Some(cb) = ssa.op(lt).get::<llvm::CondBrOp>() else { continue };
                let Some(ic) = ssa.value(cb.condition).defining::<llvm::ICmpOp>() else { continue };
                let exit_true = cb.true_dest != hb;
                if !((ic.predicate == llvm::ICmpPredicate::Eq && exit_true) || (ic.predicate == llvm::ICmpPredicate::Ne && !exit_true)) {
                    continue;
                }
                let in_l = |v: ValueId| match ssa.value(v).def() {
                    mlirformat::Def::Result(d, _) => block_in(ssa, d, r).and_then(|x| cfg.index(x)).is_some_and(|x| l.contains(x)),
                    mlirformat::Def::Arg(x, _) => cfg.index(x).is_some_and(|x| l.contains(x)),
                    mlirformat::Def::Forward => true,
                };
                let Some(&ki) = ivs.iter().find(|&&k| k != kb && ((ic.lhs == next[k] && !in_l(ic.rhs)) || (ic.rhs == next[k] && !in_l(ic.lhs)))) else { continue };
                let n = if ic.lhs == next[ki] { ic.rhs } else { ic.lhs };
                job = Some((pt, lt, hb, kb, pbr.dest_operands[kb], pbr.dest_operands[ki], bn, n));
                break 'l;
            }
        }
        let Some((pt, lt, hb, kb, b0, i0, bn, n)) = job else { return };
        let ty = ssa.value(b0).ty_id();
        let mut b = Build::new(ssa, cx.dialects());
        let trips = b.value(&llvm::SubOp { lhs: n, rhs: i0, res: ty, ..Default::default() }, At::Before(pt));
        let e = b.value(&llvm::AddOp { lhs: b0, rhs: trips, res: ty, ..Default::default() }, At::Before(pt));
        // 出口那侧的 b' 换成 e（回边那侧随参数一起去掉）
        let Some(mut cb) = ssa.op(lt).get::<llvm::CondBrOp>() else { return };
        if cb.true_dest == hb { cb.false_dest_operands.iter_mut().for_each(|v| if *v == bn { *v = e }) } else { cb.true_dest_operands.iter_mut().for_each(|v| if *v == bn { *v = e }) }
        let mut b = Build::new(ssa, cx.dialects());
        let nlt = b.op(&cb, At::Before(lt));
        ssa.op_mut(lt).erase();
        drop_header_arg(cx, ssa, pt, nlt, hb, kb);
        if let Some(bo) = ssa.value(bn).defining_op() {
            ssa.op_mut(bo).erase();
        }
        ssa.block_mut(hb).erase_arg(kb);
    }
}

/// 向下数的等号形状：头参数 i、回边上 q = i + 1、`q == n` 时出去（n 在循环外）、i 只给 q 用、q 只给判断与回边实参用时，改成
/// c₀ = n − i₀、q = c − 1、`q == 0` 时出去。模 2⁶⁴ 下 i + 1 == n ⟺ (n − i) − 1 == 0，不需要守卫。减 1 挪到判断紧前（合成 subs）
fn count_down_eq(cx: PassCx<'_>, ssa: &mut SsaCfg<'_>, r: RegionId) {
    let Some(cfg) = Cfg::new(ssa, r) else { return };
    let mut todo: Vec<(OpId, usize, ValueId, ValueId, OpId, OpId, bool)> = Vec::new();
    for l in loops(&cfg) {
        let [latch] = l.latches[..] else { continue };
        let (hb, lb) = (cfg.blocks[l.header], cfg.blocks[latch]);
        let Some(lt) = ssa.block(lb).last_op() else { continue };
        let Some((next, exit_true)) = latch_split(ssa, lt, hb) else { continue };
        let Some(cb) = ssa.op(lt).get::<llvm::CondBrOp>() else { continue };
        let Some(ic) = ssa.value(cb.condition).defining::<llvm::ICmpOp>() else { continue };
        let Some(ic_op) = ssa.value(cb.condition).defining_op() else { continue };
        let pred_ok = (ic.predicate == llvm::ICmpPredicate::Eq && exit_true) || (ic.predicate == llvm::ICmpPredicate::Ne && !exit_true);
        if !pred_ok || ssa.value(cb.condition).uses().len() != 1 {
            continue;
        }
        let outside = |v: ValueId| match ssa.value(v).def() {
            mlirformat::Def::Result(d, _) => block_in(ssa, d, r).and_then(|b| cfg.index(b)).is_some_and(|b| !l.contains(b)),
            mlirformat::Def::Arg(b, _) => cfg.index(b).is_none_or(|b| !l.contains(b)),
            mlirformat::Def::Forward => false,
        };
        let (q, n) = if outside(ic.rhs) { (ic.lhs, ic.rhs) } else if outside(ic.lhs) { (ic.rhs, ic.lhs) } else { continue };
        if ssa.value(q).ty().scalar_int_width() != Some(64) {
            continue;
        }
        let Some(k) = next.iter().position(|&v| v == q) else { continue };
        let args = ssa.block(hb).args().to_vec();
        let i = args[k];
        let Some(add) = ssa.value(q).defining::<llvm::AddOp>() else { continue };
        let Some(add_op) = ssa.value(q).defining_op() else { continue };
        if add.lhs != i || ssa.const_u64(add.rhs) != Some(1) || ssa.value(i).uses().len() != 1 {
            continue;
        }
        // q 只给判断与回边终结符用
        if !ssa.value(q).uses().iter().all(|u| u.op == ic_op || u.op == lt) {
            continue;
        }
        let Some(pre) = l.entering(&cfg) else { continue };
        let Some(pt) = ssa.block(cfg.blocks[pre]).last_op() else { continue };
        let Some(pbr) = ssa.op(pt).get::<llvm::BrOp>() else { continue };
        if pbr.dest != hb || pbr.dest_operands.len() != args.len() {
            continue;
        }
        todo.push((pt, k, n, pbr.dest_operands[k], add_op, ic_op, exit_true));
    }
    for (pt, k, n, i0, add_op, ic_op, exit_true) in todo {
        let ty_id = ssa.value(n).ty_id();
        let ty = mlircontext::IntoStatic::into_static(ssa.value(n).ty().clone());
        let mut b = Build::new(ssa, cx.dialects());
        let c0 = b.value(&llvm::SubOp { lhs: n, rhs: i0, res: ty_id, ..Default::default() }, At::Before(pt));
        let Some(mut br) = ssa.op(pt).get::<llvm::BrOp>() else { continue };
        br.dest_operands[k] = c0;
        let mut b = Build::new(ssa, cx.dialects());
        b.op(&br, At::Before(pt));
        ssa.op_mut(pt).erase();
        let cst = |b: &mut Build<'_, '_>, v: i64, at: At| b.value(&llvm::ConstantOp { value: mlircontext::Attribute::of_int(v as i128, ty.clone()), res: ty_id, ..Default::default() }, at);
        let q = ssa.op(add_op).result(0);
        // 出口边传出去的 q：出来时原来是 n（改写后 q 是新计数 0），换成 n
        if let Some(lt) = ssa.value(ssa.op(ic_op).result(0)).uses().first().map(|u| u.op)
            && let Some(mut cb) = ssa.op(lt).get::<llvm::CondBrOp>()
        {
            let out = if exit_true { &mut cb.true_dest_operands } else { &mut cb.false_dest_operands };
            if out.contains(&q) {
                out.iter_mut().for_each(|v| if *v == q { *v = n });
                let mut b = Build::new(ssa, cx.dialects());
                b.op(&cb, At::Before(lt));
                ssa.op_mut(lt).erase();
            }
        }
        let Some(add) = ssa.op(add_op).get::<llvm::AddOp>() else { continue };
        let pos = ssa.op(add_op).operands().iter().position(|&v| v == add.rhs).unwrap_or(1);
        let mut b = Build::new(ssa, cx.dialects());
        let m1 = cst(&mut b, -1, At::Before(add_op));
        ssa.op_mut(add_op).set_operand(pos, m1);
        let Some(ic) = ssa.op(ic_op).get::<llvm::ICmpOp>() else { continue };
        let mut b = Build::new(ssa, cx.dialects());
        let z = cst(&mut b, 0, At::Before(ic_op));
        let h_res = mlircontext::Ty::I1;
        let nc = b.value(&llvm::ICmpOp { lhs: q, rhs: z, predicate: ic.predicate, res: h_res, ..Default::default() }, At::Before(ic_op));
        let old = ssa.op(ic_op).result(0);
        let users: Vec<(OpId, usize)> = ssa.value(old).uses().iter().map(|u| (u.op, u.index as usize)).collect();
        for (o, i) in users {
            ssa.op_mut(o).set_operand(i, nc);
        }
        ssa.op_mut(ic_op).erase();
        if let Some(nc_op) = ssa.value(nc).defining_op() {
            ssa.op_mut(add_op).detach();
            ssa.op_mut(add_op).insert(At::Before(nc_op));
        }
    }
}

/// 剩余量计数改成数趟数到 0（LLVM LSR 的一小块）：头参数 r 从 r₀ 起、回边上 q = r − K、判 `q >=u K` 继续（K 是 2 的幂），
/// 进循环时 r₀ ≥ K（前置块上方真边进来的 `r₀ >=u K`）。循环跑 r₀ / K 趟，出来时 q = r₀ & (K − 1)。r 只给 q 用、q 只给判断、
/// 回边实参与循环外用时：头参数改成趟数 c₀ = r₀ >> log₂K、q = c − 1、判 `q != 0`，循环外 q 的用处换成前置块里算的
/// r₀ & (K − 1)。每圈 `sub; cmp #K; b.hs` 变成 `subs; b.ne`（向量化循环的 div32_const / fconv 等，同 LLVM）
fn count_down_rem(cx: PassCx<'_>, ssa: &mut SsaCfg<'_>, r: RegionId) {
    let Some(cfg) = Cfg::new(ssa, r) else { return };
    // （前置块终结符，头参数号，r₀，K，q，退出比较，循环外 q 的用处）
    let mut todo: Vec<(OpId, usize, ValueId, u64, OpId, OpId, Vec<(OpId, usize)>)> = Vec::new();
    for l in loops(&cfg) {
        let [latch] = l.latches[..] else { continue };
        let (hb, lb) = (cfg.blocks[l.header], cfg.blocks[latch]);
        let Some(t) = ssa.block(lb).last_op() else { continue };
        let Some(cb) = ssa.op(t).get::<llvm::CondBrOp>() else { continue };
        if cb.true_dest != hb || cb.false_dest == hb || ssa.value(cb.condition).uses().len() != 1 {
            continue;
        }
        let Some(ic) = ssa.value(cb.condition).defining::<llvm::ICmpOp>() else { continue };
        let Some(ic_op) = ssa.value(cb.condition).defining_op() else { continue };
        if ic.predicate != llvm::ICmpPredicate::Uge || ssa.value(ic.lhs).ty().scalar_int_width() != Some(64) {
            continue;
        }
        let (q, Some(k)) = (ic.lhs, ssa.const_u64(ic.rhs)) else { continue };
        if !k.is_power_of_two() || k < 2 {
            continue;
        }
        let Some(kk) = cb.true_dest_operands.iter().position(|&v| v == q) else { continue };
        let args = ssa.block(hb).args().to_vec();
        if cb.true_dest_operands.len() != args.len() || cb.true_dest_operands.iter().filter(|&&v| v == q).count() != 1 {
            continue;
        }
        let p = args[kk];
        let Some(add) = ssa.value(q).defining::<llvm::AddOp>() else { continue };
        let Some(add_op) = ssa.value(q).defining_op() else { continue };
        if add.lhs != p || ssa.const_u64(add.rhs) != Some(k.wrapping_neg()) || ssa.value(p).uses().len() != 1 {
            continue;
        }
        // q 的用处：退出判断、回边实参，其余都在循环外
        let in_loop = |o: OpId| block_in(ssa, o, r).and_then(|b| cfg.index(b)).is_some_and(|b| l.contains(b));
        let mut outside = Vec::new();
        let mut ok = true;
        for u in ssa.value(q).uses() {
            if u.op == ic_op || u.op == t {
                continue;
            }
            if in_loop(u.op) {
                ok = false;
                break;
            }
            outside.push((u.op, u.index as usize));
        }
        if !ok {
            continue;
        }
        // 前置块只 br 进头；往上经只转交的块到真边进来的 `r₀ >=u K`
        let Some(pre) = l.entering(&cfg) else { continue };
        let pb = cfg.blocks[pre];
        let Some(pt) = ssa.block(pb).last_op() else { continue };
        let Some(pbr) = ssa.op(pt).get::<llvm::BrOp>() else { continue };
        if pbr.dest != hb || pbr.dest_operands.len() != args.len() {
            continue;
        }
        let r0 = pbr.dest_operands[kk];
        let (mut cur, mut sv, mut guarded) = (pb, r0, false);
        for _ in 0..4 {
            let [u] = ssa.block(cur).preds() else { break };
            let g = u.op;
            let Some(gb) = ssa.op(g).parent_block() else { break };
            if let mlirformat::Def::Arg(b, i) = ssa.value(sv).def()
                && b == cur
            {
                let Some((_, _, ops)) = edge_operands(ssa, &BranchTable::upstream(), gb, cur) else { break };
                let Some(&v) = ops.get(i as usize) else { break };
                sv = v;
            }
            if let Some(gc) = ssa.op(g).get::<llvm::CondBrOp>() {
                if gc.true_dest == cur && gc.false_dest != cur
                    && let Some(c) = ssa.value(gc.condition).defining::<llvm::ICmpOp>()
                {
                    guarded = (c.predicate == llvm::ICmpPredicate::Uge && c.lhs == sv && ssa.const_u64(c.rhs) == Some(k))
                        || (c.predicate == llvm::ICmpPredicate::Ugt && c.lhs == sv && ssa.const_u64(c.rhs) == Some(k - 1));
                }
                break;
            }
            if !ssa.op(g).is::<llvm::BrOp>() {
                break;
            }
            cur = gb;
        }
        if guarded {
            todo.push((pt, kk, r0, k, add_op, ic_op, outside));
        }
    }
    for (pt, kk, r0, k, add_op, ic_op, outside) in todo {
        let ty_id = ssa.value(r0).ty_id();
        let ty = mlircontext::IntoStatic::into_static(ssa.value(r0).ty().clone());
        let cst = |b: &mut Build<'_, '_>, v: i64, at: At| b.value(&llvm::ConstantOp { value: mlircontext::Attribute::of_int(v as i128, ty.clone()), res: ty_id, ..Default::default() }, at);
        let at = At::Before(pt);
        let mut b = Build::new(ssa, cx.dialects());
        let sh = cst(&mut b, i64::from(k.trailing_zeros()), at);
        let c0 = b.value(&llvm::LShrOp { lhs: r0, rhs: sh, res: ty_id, ..Default::default() }, at);
        let mk = cst(&mut b, (k - 1) as i64, at);
        let rem = b.value(&llvm::AndOp { lhs: r0, rhs: mk, res: ty_id, ..Default::default() }, at);
        let Some(mut br) = ssa.op(pt).get::<llvm::BrOp>() else { continue };
        br.dest_operands[kk] = c0;
        let mut b = Build::new(ssa, cx.dialects());
        b.op(&br, at);
        ssa.op_mut(pt).erase();
        for (o, i) in outside {
            ssa.op_mut(o).set_operand(i, rem);
        }
        // q = c − 1；判 q != 0，减 1 挪到判断紧前
        let q = ssa.op(add_op).result(0);
        // 出口边（回边终结符的假边）传出去的 q 也是循环外的用处：出来时 q 已是新计数（0），换成余数
        let Some(lt) = ssa.value(ssa.op(ic_op).result(0)).uses().first().map(|u| u.op) else { continue };
        if let Some(mut cb) = ssa.op(lt).get::<llvm::CondBrOp>()
            && cb.false_dest_operands.contains(&q)
        {
            cb.false_dest_operands.iter_mut().for_each(|v| if *v == q { *v = rem });
            let mut b = Build::new(ssa, cx.dialects());
            b.op(&cb, At::Before(lt));
            ssa.op_mut(lt).erase();
        }
        let Some(add) = ssa.op(add_op).get::<llvm::AddOp>() else { continue };
        let pos = ssa.op(add_op).operands().iter().position(|&v| v == add.rhs).unwrap_or(1);
        let mut b = Build::new(ssa, cx.dialects());
        let m1 = cst(&mut b, -1, At::Before(add_op));
        ssa.op_mut(add_op).set_operand(pos, m1);
        let mut b = Build::new(ssa, cx.dialects());
        let z = cst(&mut b, 0, At::Before(ic_op));
        let h_res = mlircontext::Ty::I1;
        let nc = b.value(&llvm::ICmpOp { lhs: q, rhs: z, predicate: llvm::ICmpPredicate::Ne, res: h_res, ..Default::default() }, At::Before(ic_op));
        let old = ssa.op(ic_op).result(0);
        let users: Vec<(OpId, usize)> = ssa.value(old).uses().iter().map(|u| (u.op, u.index as usize)).collect();
        for (o, i) in users {
            ssa.op_mut(o).set_operand(i, nc);
        }
        ssa.op_mut(ic_op).erase();
        if let Some(nc_op) = ssa.value(nc).defining_op() {
            ssa.op_mut(add_op).detach();
            ssa.op_mut(add_op).insert(At::Before(nc_op));
        }
    }
}

/// 一个值改由哪个块的参数接
#[derive(Clone, Copy, PartialEq, Eq)]
enum Via {
    Body,
    Exit,
}

impl LoopRotate {
    fn rotate_one(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'_>, r: RegionId) -> bool {
        let Some(cfg) = Cfg::new(ssa, r) else { return false };
        for l in loops(&cfg) {
            if self.try_rotate(cx, ssa, r, &cfg, &l) {
                return true;
            }
        }
        false
    }

    /// 多条回边（每条都是对头的唯一一个去向）合成一个只有 `br H(参数)` 的回边块 M，各回边改跳 M、实参不变（同 LLVM
    /// LoopSimplify 的单回边形式）；下一轮按单回边转。只在转得动的形状上做：从外只有一个只跳 H 的 `llvm.br` 进头，
    /// 头以一边在循环里、一边在外的 `llvm.cond_br` 结束，循环里那边只有头一个前驱。serde_json 转义扫描（找到转义字符写完
    /// 接着扫的两条回边 + 正常的一条）原来没转：每字节头里判断一次、回边再跳一次
    fn merge_latches(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'_>, r: RegionId, cfg: &Cfg, l: &Loop) -> bool {
        if l.latches.len() < 2 || l.latches.contains(&l.header) {
            return false;
        }
        let Some(entering) = l.entering(cfg) else { return false };
        let hb = cfg.blocks[l.header];
        let pb = cfg.blocks[entering];
        if !ssa.block(pb).last_op().and_then(|t| ssa.op(t).get::<llvm::BrOp>()).is_some_and(|br| br.dest == hb) {
            return false;
        }
        let Some(cond) = ssa.block(hb).last_op().and_then(|t| ssa.op(t).get::<llvm::CondBrOp>()) else { return false };
        let inl = |b: BlockId| cfg.index(b).is_some_and(|i| l.contains(i));
        let body = match (inl(cond.true_dest), inl(cond.false_dest)) {
            (true, false) => cond.true_dest,
            (false, true) => cond.false_dest,
            _ => return false,
        };
        if cfg.index(body).is_none_or(|bi| cfg.preds[bi] != [l.header]) {
            return false;
        }
        let mut edges = Vec::new();
        for &lt in &l.latches {
            let Some((t, i, _)) = edge_operands(ssa, &self.branches, cfg.blocks[lt], hb) else { return false };
            edges.push((t, i));
        }
        let tys: Vec<_> = ssa.block(hb).args().iter().map(|&a| ssa.value(a).ty_id()).collect();
        let nb = ssa.region_mut(r).add_block();
        let args: Vec<ValueId> = tys.into_iter().map(|t| ssa.block_mut(nb).add_arg(t, None)).collect();
        Build::new(ssa, cx.dialects()).op(&llvm::BrOp { dest: hb, dest_operands: args, ..Default::default() }, At::End(nb));
        for (t, i) in edges {
            ssa.op_mut(t).set_successor(i, nb);
        }
        // 放在区域里最后一个回边块后面
        let order = ssa.region(r).blocks().to_vec();
        if let Some(p) = l.latches.iter().filter_map(|&lt| order.iter().position(|&b| b == cfg.blocks[lt])).max() {
            ssa.block_mut(nb).move_to(r, p + 1);
        }
        true
    }

    fn try_rotate(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'_>, r: RegionId, cfg: &Cfg, l: &Loop) -> bool {
        let [latch] = l.latches[..] else { return self.exp.rotmulti && self.merge_latches(cx, ssa, r, cfg, l) };
        if latch == l.header {
            return false;
        }
        let Some(entering) = l.entering(cfg) else { return false };
        let (hb, lb, pb) = (cfg.blocks[l.header], cfg.blocks[latch], cfg.blocks[entering]);
        // P、L 都以只跳 H 的 llvm.br 结束
        let only_br_to = |b: BlockId| ssa.block(b).last_op().and_then(|t| ssa.op(t).get::<llvm::BrOp>()).filter(|br| br.dest == hb);
        // L 以只有一边回 H 的 llvm.cond_br 结束（循环体末尾判断出口，serde_json 的 SWAR：找到转义字符就出）：其余条件都满足时
        // 先把这条回边拆出一个只有 `br H(..)` 的块，下一轮它就是普通的回边块
        let split = ssa.block(lb).last_op().filter(|&t| {
            ssa.op(t).get::<llvm::CondBrOp>().is_some_and(|c| (c.true_dest == hb) != (c.false_dest == hb))
        });
        let lbr = match (only_br_to(lb), split) {
            (Some(b), _) => b,
            (None, Some(_)) => {
                let Some((_, _, ops)) = edge_operands(ssa, &self.branches, lb, hb) else { return false };
                llvm::BrOp { dest: hb, dest_operands: ops, ..Default::default() }
            }
            _ => return false,
        };
        let Some(pbr) = only_br_to(pb) else { return false };
        if cfg.preds[l.header].len() != 2 {
            return false;
        }
        let Some(hterm) = ssa.block(hb).last_op() else { return false };
        let Some(cond) = ssa.op(hterm).get::<llvm::CondBrOp>() else { return false };
        let (t_in, f_in) = (cfg.index(cond.true_dest).is_some_and(|b| l.contains(b)), cfg.index(cond.false_dest).is_some_and(|b| l.contains(b)));
        if t_in == f_in {
            return false;
        }
        let (body, exit) = if t_in { (cond.true_dest, cond.false_dest) } else { (cond.false_dest, cond.true_dest) };
        let (Some(bi), Some(xi)) = (cfg.index(body), cfg.index(exit)) else { return false };
        if body == exit || cfg.preds[bi] != [l.header] {
            return false;
        }
        // 出口块还有别的前驱（循环体里另有出口跳到同一处：sort drift::create_run 的 `while i < len && v[i] < v[i-1]`）：
        // 其余条件都满足时先把 H → X 这条边拆出一个只有 `br X(..)` 的块（同 LLVM 转之前拆出口边），下一轮它就是只有 H
        // 一个前驱的出口。试验中：开关 MLIRUNO_EXP_ROTEXIT
        let split_exit = cfg.preds[xi] != [l.header];
        if split_exit && !self.exp.rotexit {
            return false;
        }
        // 头里的 op：不多、能复制
        let hops: Vec<OpId> = ssa.block(hb).ops().filter(|&o| o != hterm).collect();
        if hops.len() > self.max_header {
            return false;
        }
        for &o in &hops {
            for x in ssa.op(o).preorder() {
                if ssa.op(x).is::<llvm::AllocaOp>() || ssa.op(x).get::<llvm::CallOp>().is_some_and(|c| c.noduplicate || c.convergent) {
                    return false;
                }
            }
        }
        if split_exit {
            let slot = ssa.op(hterm).successors().iter().position(|&x| x == exit).expect("H 跳 X");
            let h = self.branches.get(ssa.op(hterm).data().name()).expect("llvm.cond_br is a branch");
            let Some(ops) = h.operands(ssa, hterm, slot) else { return false };
            let nb = ssa.region_mut(r).add_block();
            Build::new(ssa, cx.dialects()).op(&llvm::BrOp { dest: exit, dest_operands: ops, ..Default::default() }, At::End(nb));
            h.set_operands(ssa, hterm, slot, Vec::new());
            ssa.op_mut(hterm).set_successor(slot, nb);
            return true;
        }
        // H 里定义、在 H 外用到的值
        let mut defs: Vec<ValueId> = ssa.block(hb).args().to_vec();
        for &o in &hops {
            defs.extend_from_slice(ssa.op(o).results());
        }
        // （值，改由 B 接的用处，改由 X 接的用处）
        let mut plan: Vec<(ValueId, Vec<Use>, Vec<Use>)> = Vec::new();
        for &v in &defs {
            let (mut ub_uses, mut ux_uses) = (Vec::new(), Vec::new());
            for u in ssa.value(v).uses() {
                let Some(ub) = block_in(ssa, u.op, r).and_then(|x| cfg.index(x)) else { return false };
                if ub == l.header {
                    continue;
                }
                if cfg.dominates(bi, ub) {
                    ub_uses.push(*u);
                } else if cfg.dominates(xi, ub) {
                    ux_uses.push(*u);
                } else {
                    return false;
                }
            }
            if !ub_uses.is_empty() || !ux_uses.is_empty() {
                plan.push((v, ub_uses, ux_uses));
            }
        }
        let args = ssa.block(hb).args().to_vec();
        let init = pbr.dest_operands.clone();
        if init.len() != args.len() || lbr.dest_operands.len() != args.len() {
            return false;
        }
        if only_br_to(lb).is_none() {
            let Some(t) = split else { return false };
            let nb = ssa.region_mut(r).add_block();
            Build::new(ssa, cx.dialects()).op(&lbr, At::End(nb));
            let i = ssa.op(t).successors().iter().position(|&s| s == hb).expect("一边回 H");
            let h = self.branches.get(ssa.op(t).data().name()).expect("llvm.cond_br is a branch");
            h.set_operands(ssa, t, i, Vec::new());
            ssa.op_mut(t).set_successor(i, nb);
            return true;
        }
        // 1. 改由 B / X 的参数接
        let mut extra: Vec<(Via, ValueId)> = Vec::new();
        for (v, ub_uses, ux_uses) in plan {
            for (w, uses) in [(Via::Body, ub_uses), (Via::Exit, ux_uses)] {
                if uses.is_empty() {
                    continue;
                }
                let ty = ssa.value(v).ty_id();
                let a = ssa.block_mut(if w == Via::Body { body } else { exit }).add_arg(ty, None);
                extra.push((w, v));
                for u in uses {
                    ssa.op_mut(u.op).set_operand(u.index as usize, a);
                }
            }
        }
        // 2. 在 P、L 各复制一份 H（参数换成各自传来的值；回边上的值可能刚换成了 B 的参数，重新取）
        let next = edge_operands(ssa, &self.branches, lb, hb).map_or_else(|| lbr.dest_operands.clone(), |(_, _, v)| v);
        for (blk, vals) in [(pb, init), (lb, next)] {
            let old = ssa.block(blk).last_op().expect("ends in llvm.br");
            let mut map = Mapping::new();
            for (&a, &v) in args.iter().zip(&vals) {
                map.map_value(a, v);
            }
            for &o in &hops {
                let c = ssa.op_mut(o).clone_op(&mut map);
                ssa.op_mut(c).insert(At::Before(old));
            }
            let t = ssa.op_mut(hterm).clone_op(&mut map);
            ssa.op_mut(t).insert(At::Before(old));
            ssa.op_mut(old).erase();
            // 追加传给 B / X 的新参数
            let h = self.branches.get(ssa.op(t).data().name()).expect("llvm.cond_br is a branch");
            let succs = ssa.op(t).successors().to_vec();
            for (i, s) in succs.into_iter().enumerate() {
                let w = if s == body { Via::Body } else { Via::Exit };
                let more: Vec<ValueId> = extra.iter().filter(|(x, _)| *x == w).map(|&(_, v)| map.value(v)).collect();
                if more.is_empty() {
                    continue;
                }
                let mut ops = h.operands(ssa, t, i).unwrap_or_default();
                ops.extend(more);
                h.set_operands(ssa, t, i, ops);
            }
        }
        // 3. 原来的头没有前驱了
        ssa.erase_blocks(&[hb]);
        // 4. 布局：出口块紧跟回边块（同 LLVM 旋转后的布局）——选指令对回边的 cond_br 只出一条跳回循环的条件跳转、
        //    出口顺序落下；不然出口在别处时是条件跳转 + 无条件跳转两条，旋转白做
        let rest: Vec<BlockId> = ssa.region(r).blocks().iter().copied().filter(|&b| b != exit).collect();
        if let Some(p) = rest.iter().position(|&b| b == lb) {
            ssa.block_mut(exit).move_to(r, p + 1);
        }
        true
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
        ds.declare_traits(&mut ctx);
        let mut ssa = ds.parse(&ctx, src, &crate::test_exec()).unwrap();
        PassManager::new().add(LoopRotate::new()).add(InstCombine::new()).run(PassCx::new(&ctx, &ds), &mut ssa, &crate::test_exec()).unwrap();
        ds.print(&ctx, &ssa, false, &crate::test_exec())
    }

    #[test]
    fn count_down_remainder() {
        // 验证中的开关 MLIRUNO_EXP_LSR 由测试自己打开（去开关时改回 new）
        let src = r#"llvm.func @g(i64) -> i64
llvm.func @f(%r0: i64) -> i64 {
  %k = llvm.mlir.constant(64 : i64) : i64
  %m = llvm.mlir.constant(-64 : i64) : i64
  %z = llvm.mlir.constant(0 : i64) : i64
  %gc = llvm.icmp "uge" %r0, %k : i64
  llvm.cond_br %gc, ^bb1, ^bb3(%r0, %z : i64, i64)
^bb1:
  llvm.br ^bb2(%r0, %z : i64, i64)
^bb2(%r: i64, %s: i64):
  %x = llvm.call @g(%s) : (i64) -> i64
  %q = llvm.add %r, %m : i64
  %c = llvm.icmp "uge" %q, %k : i64
  llvm.cond_br %c, ^bb2(%q, %x : i64, i64), ^bb3(%q, %x : i64, i64)
^bb3(%rem: i64, %acc: i64):
  %o = llvm.add %rem, %acc : i64
  llvm.return %o : i64
}
"#;
        let mut ds = Dialects::new();
        ds.add(dialect!(Builtin));
        ds.add(dialect!(Llvm));
        let mut ctx = Context::new();
        ds.declare_traits(&mut ctx);
        let mut ssa = ds.parse(&ctx, src, &crate::test_exec()).unwrap();
        PassManager::new().add(LoopRotate::with_flags(&["MLIRUNO_EXP_LSR"]).exit_uses_only()).run(PassCx::new(&ctx, &ds), &mut ssa, &crate::test_exec()).unwrap();
        let got = ds.print(&ctx, &ssa, false, &crate::test_exec());
        assert!(got.contains("llvm.lshr %arg0") && got.contains("llvm.and %arg0") && got.contains(r#"llvm.icmp "ne""#), "{got}");
    }

    /// sort 的 collect 形状：src[i]、dst[i + len₀] 换成指针归纳变量，与 i 同步的长度计数删掉（终值 len₀ + n），
    /// i 改成向下数（判 == 0）
    #[test]
    fn pointer_iv_lsr() {
        // 验证中的开关 MLIRUNO_EXP_PTRIV 由测试自己打开（去开关时改回 new）
        let src = r#"llvm.func @f(%src: !llvm.ptr, %dst: !llvm.ptr, %len0: i64, %n: i64) -> i64 {
  %z = llvm.mlir.constant(0 : i64) : i64
  %one = llvm.mlir.constant(1 : i64) : i64
  llvm.br ^bb1(%z, %len0 : i64, i64)
^bb1(%i: i64, %len: i64):
  %j = llvm.add %i, %len0 : i64
  %ps = llvm.getelementptr inbounds|nuw %src[%i] : (!llvm.ptr, i64) -> !llvm.ptr, i64
  %x = llvm.load %ps : !llvm.ptr -> i64
  %pd = llvm.getelementptr inbounds|nuw %dst[%j] : (!llvm.ptr, i64) -> !llvm.ptr, i64
  llvm.store %x, %pd : i64, !llvm.ptr
  %len2 = llvm.add %len, %one : i64
  %i2 = llvm.add %i, %one : i64
  %e = llvm.icmp "eq" %i2, %n : i64
  llvm.cond_br %e, ^bb2(%len2 : i64), ^bb1(%i2, %len2 : i64, i64)
^bb2(%r: i64):
  llvm.return %r : i64
}
"#;
        let mut ds = Dialects::new();
        ds.add(dialect!(Builtin));
        ds.add(dialect!(Llvm));
        let mut ctx = Context::new();
        ds.declare_traits(&mut ctx);
        let mut ssa = ds.parse(&ctx, src, &crate::test_exec()).unwrap();
        PassManager::new().add(LoopRotate::with_flags(&["MLIRUNO_EXP_PTRIV"]).exit_uses_only()).run(PassCx::new(&ctx, &ds), &mut ssa, &crate::test_exec()).unwrap();
        let got = ds.print(&ctx, &ssa, false, &crate::test_exec());
        // 头参数：向下数的 c 与两个指针（长度计数没了）
        let hdr = got.lines().find(|l| l.trim_start().starts_with("^bb1(")).unwrap_or("");
        assert_eq!(hdr.matches("!llvm.ptr").count(), 2, "{got}");
        assert_eq!(hdr.matches(": i64").count(), 1, "{got}");
        assert!(!got.contains("%src[%") || got.contains("[1]"), "{got}");
    }

    #[test]
    fn exit_use_via_next() {
        let src = r#"llvm.func @g(i64) -> i1
llvm.func @h(!llvm.ptr)
llvm.func @f(%p0: !llvm.ptr) {
  llvm.br ^bb1(%p0 : !llvm.ptr)
^bb1(%p: !llvm.ptr):
  %q = llvm.getelementptr inbounds|nuw %p[8] : (!llvm.ptr) -> !llvm.ptr, i8
  %x = llvm.load %p : !llvm.ptr -> i64
  %c = llvm.call @g(%x) : (i64) -> i1
  llvm.cond_br %c, ^bb2, ^bb1(%q : !llvm.ptr)
^bb2:
  llvm.call @h(%p) : (!llvm.ptr) -> ()
  llvm.return
}
"#;
        let mut ds = Dialects::new();
        ds.add(dialect!(Builtin));
        ds.add(dialect!(Llvm));
        let mut ctx = Context::new();
        ds.declare_traits(&mut ctx);
        let mut ssa = ds.parse(&ctx, src, &crate::test_exec()).unwrap();
        PassManager::new().add(LoopRotate::new().exit_uses_only()).run(PassCx::new(&ctx, &ds), &mut ssa, &crate::test_exec()).unwrap();
        let got = ds.print(&ctx, &ssa, false, &crate::test_exec());
        assert!(got.contains("[-8]"), "出口用 q - 8：{got}");
        assert!(!got.contains("inbounds|nuw %3[-8]") && !got.lines().any(|l| l.contains("[-8]") && l.contains("nuw")), "负偏移不带 nuw：{got}");
    }

    /// 两条回边（MLIRUNO_EXP_ROTMULTI）：先合成一个回边块，再转：头里的判断复制到入口与回边上
    #[test]
    fn rotate_multi_latch() {
        let src = r#"llvm.func @g(i64) -> i64
llvm.func @f(%n: i64) -> i64 {
  %c0 = llvm.mlir.constant(0 : i64) : i64
  %c1 = llvm.mlir.constant(1 : i64) : i64
  llvm.br ^bb1(%c0 : i64)
^bb1(%i: i64):
  %c = llvm.icmp "ult" %i, %n : i64
  llvm.cond_br %c, ^bb2, ^bb3
^bb2:
  %x = llvm.call @g(%i) : (i64) -> i64
  %i2 = llvm.add %i, %c1 : i64
  %z = llvm.icmp "eq" %x, %c0 : i64
  llvm.cond_br %z, ^bb1(%i2 : i64), ^bb4
^bb3:
  llvm.return %i : i64
^bb4:
  %y = llvm.call @g(%x) : (i64) -> i64
  llvm.br ^bb1(%y : i64)
}
"#;
        let mut ds = Dialects::new();
        ds.add(dialect!(Builtin));
        ds.add(dialect!(Llvm));
        let mut ctx = Context::new();
        ds.declare_traits(&mut ctx);
        let mut ssa = ds.parse(&ctx, src, &crate::test_exec()).unwrap();
        PassManager::new().add(LoopRotate::with_flags(&["MLIRUNO_EXP_ROTMULTI"])).add(InstCombine::new()).run(PassCx::new(&ctx, &ds), &mut ssa, &crate::test_exec()).unwrap();
        let got = ds.print(&ctx, &ssa, false, &crate::test_exec());
        // 转过：头里的 `i <u n` 挪到合成的回边块上（循环体的调用之后），入口那份 `0 <u n` 被 instcombine 折成 `n != 0`
        let ult_after_call = |t: &str| t.find("llvm.icmp \"ult\"").zip(t.find("llvm.call @g")).is_some_and(|(u, c)| u > c);
        assert!(ult_after_call(&got), "头里的判断挪到合成的回边块上：{got}");
        // 不开开关不转：判断还在头里（调用之前）
        let off = run(src);
        assert!(!ult_after_call(&off), "{off}");
    }

    #[test]
    fn rotate_cond_br_latch() {
        let src = r#"llvm.func @g(i64) -> i64
llvm.func @f(%n: i64) -> i64 {
  %c0 = llvm.mlir.constant(0 : i64) : i64
  %c8 = llvm.mlir.constant(8 : i64) : i64
  llvm.br ^bb1(%n : i64)
^bb1(%r: i64):
  %c = llvm.icmp "uge" %r, %c8 : i64
  llvm.cond_br %c, ^bb2, ^bb3
^bb2:
  %x = llvm.call @g(%r) : (i64) -> i64
  %r2 = llvm.sub %r, %c8 : i64
  %z = llvm.icmp "eq" %x, %c0 : i64
  llvm.cond_br %z, ^bb1(%r2 : i64), ^bb4
^bb3:
  llvm.return %r : i64
^bb4:
  llvm.return %x : i64
}
"#;
        let got = run(src);
        assert_eq!(got.matches("llvm.icmp \"uge\"").count(), 2, "头里的判断复制到入口与回边上：{got}");
        let body = &got[got.find("llvm.call").expect("循环体")..];
        assert!(body.contains("llvm.icmp \"uge\""), "回边上判断：{got}");
    }

    #[test]
    fn rotate() {
        let src = r#"llvm.func @f(%m: i64) -> i64 {
  %c0 = llvm.mlir.constant(0 : i64) : i64
  %c1 = llvm.mlir.constant(1 : i64) : i64
  %c10 = llvm.mlir.constant(10 : i64) : i64
  llvm.br ^bb1(%c0, %c0 : i64, i64)
^bb1(%i: i64, %s: i64):
  %c = llvm.icmp "ult" %i, %c10 : i64
  llvm.cond_br %c, ^bb2, ^bb3
^bb2:
  %t = llvm.mul %i, %m : i64
  %s2 = llvm.add %s, %t : i64
  %n = llvm.add %i, %c1 : i64
  llvm.br ^bb1(%n, %s2 : i64, i64)
^bb3:
  llvm.return %s : i64
}
"#;
        let want = r#"llvm.func @f(%arg0: i64) -> i64 {
  %0 = llvm.mlir.constant(0 : i64) : i64
  %1 = llvm.mlir.constant(1 : i64) : i64
  %2 = llvm.mlir.constant(10 : i64) : i64
  llvm.br ^bb1(%0, %0 : i64, i64)
^bb1(%3: i64, %4: i64):  // 2 preds: ^bb0, ^bb1
  %5 = llvm.mul %3, %arg0 : i64
  %6 = llvm.add %4, %5 : i64
  %7 = llvm.add %3, %1 : i64
  %8 = llvm.icmp "ult" %7, %2 : i64
  llvm.cond_br %8, ^bb1(%7, %6 : i64, i64), ^bb2
^bb2:  // pred: ^bb1
  llvm.return %6 : i64
}
"#;
        let got = run(src);
        assert_eq!(got, want, "{got}");
    }
}
