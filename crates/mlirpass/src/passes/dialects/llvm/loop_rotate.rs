//! `LoopRotate`：把"头里判断"的循环转成"先判断一次、再在回边上判断"（LLVM `LoopRotatePass`；mliruno 专有，`llvm-loop-rotate`）。
//!
//! ```text
//! P: br H(init)                         P: <H 的 op（参数换成 init）>; cond_br c0, B(..), X(..)
//! H(a): <op>; cond_br c, B(..), X(..)   B(..): ...
//! B: ...                          ⇒     L: <H 的 op（参数换成 next）>; cond_br c1, B(..), X(..)
//! L: br H(next)                         X(..): ...
//! ```
//!
//! - 条件：一条回边 `L → H`，`L` 以只跳 `H` 的 `llvm.br` 结束（还没转过）；从循环外只有 `P` 进头，`P` 以只跳 `H` 的 `llvm.br` 结束
//!   （两处以一边跳 `H` 的 `llvm.cond_br` 结束的，先把那条边拆出一个块）；
//!   `H` 以 `llvm.cond_br` 结束，一个后继 `B` 在循环里、一个 `X` 在外，`B`、`X` 都只有 `H` 一个前驱；`H` 里的 op 不超过 `max-header`
//!   个、没有 `alloca` 与 `noduplicate` / `convergent` 调用。
//! - `H` 里定义、在 `H` 外用到的值改由 `B`（用处被 `B` 支配时）或 `X`（被 `X` 支配时）的块参数接；都不是就不转。
//! - 每轮少一次跳转；入口的判断多数时候是常量，之后的 instcombine 折掉。
//! - 出口块挪到回边块紧后面：回边上只要一条跳回循环的条件跳转，出口顺序落下。

use crate::consts::CtxBuild;
use alloc::vec::Vec;

use functable::Executor;
use mlircontext::{BlockId, Context, IdSet, OpId, RegionId, Traits, ValueId, AttrData, Ty};
use mlirformat::ApInt;
use mlirformat::ConstQuery;
use mlirformat::dialects::llvm;
use mlircontext::{At, Mapping, StaticSingleAssignment, Use};

use crate::analysis::{block_in, edge_operands, loops, offset_from, ptr_offset, Cfg, Loop};
use crate::layout::is_llvm_ptr;
use crate::passes::manager::{isolated_children, run_each};
use crate::passes::conversions::Build;
use crate::{BranchTable, Pass, PassCx, PassError};

/// 循环转成先判断一次、回边上判断
pub struct LoopRotate {
    max_header: usize,
    branches: BranchTable,
    /// 只做 [`exit_uses_via_next`]、不转循环（放在 instcombine 之后：它会把 gep(gep p[8])[-8] 折回 p）
    exit_only: bool,
}

impl Default for LoopRotate {
    fn default() -> Self {
        Self { max_header: 16, branches: BranchTable::upstream(), exit_only: false }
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

impl<E: Executor + Sync> Pass<E> for LoopRotate {
    fn name(&self) -> &str {
        if self.exit_only { "llvm-loop-exit-iv" } else { "llvm-loop-rotate" }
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
            if self.exit_only {
                drop_unused_args(cx, ssa, r);
                exit_uses_via_next(cx, ssa, r);
                // 下标 → 指针归纳变量（在向下数之前，之后 i 可能只剩退出判断）
                ptr_iv(cx, ssa, r);
                drop_lockstep(cx, ssa, r);
                count_down_eq(cx, ssa, r);
                // 剩余量计数数到 0
                count_down_rem(cx, ssa, r);
                // 等号退出改比加过步长的值
                cmp_via_next(cx, ssa, r);
                continue;
            }
            // 转过的循环（按现在的头）不再转：有两个出口的循环转一次后又是同样的形状
            let mut rotated = IdSet::default();
            for _ in 0..256 {
                if !self.rotate_one(cx, ssa, r, &mut rotated) {
                    break;
                }
            }
        }
        Ok(())
    }
}

/// 循环外对归纳变量旧值的用处改用新值（LLVM LSR 的一小块）：循环头的块参数 p，回边传回 q = p + C（C 常量字节数 / 64 位加法）；
/// 出循环后用到的 v = p + K（K 可以是 0）换成 q + (K - C)。p 在 q 之后就没人用了，寄存器分配能把 q 与 p 放进同一个寄存器，
/// 读 p 再加步长合成后变址（`ldr x, [p], #8`），回边上也不再拷贝。serde_json 的 SWAR：找到转义字符的出口用 p 算位置。
///
/// 两种用处：循环外、被 q 所在块支配的 op，就地在它前面算；回边终结符出口那一侧的实参，拆出一个出口块来算
/// （sort 分区循环的 gap 指针 `p + 8` 只在出口用，原来每圈都算）
fn exit_uses_via_next(cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, r: RegionId) {
    let Some(cfg) = Cfg::new(ssa, r) else { return };
    // 循环外的用处：（使用者，第几个操作数，v，q，K - C）；出口边：（循环头，回边块的序号，回边终结符，出口那侧第几个实参，v，q，K - C）
    let mut outside: Vec<(OpId, usize, ValueId, ValueId, i64)> = Vec::new();
    let mut edges: Vec<(BlockId, usize, OpId, Vec<(usize, ValueId, ValueId, i64)>)> = Vec::new();
    for l in loops(&cfg) {
        let [latch] = l.latches[..] else { continue };
        let (hb, lb) = (cfg.blocks[l.header], cfg.blocks[latch]);
        let Some(t) = ssa.block(lb).last_op() else { continue };
        // 出口那侧的实参在终结符操作数里从第几个起、有几个（出口在循环外时）
        let (next, exit) = if let Some(br) = ssa.op(t).get::<llvm::BrOp>() {
            (br.dest_operands, 0..0)
        } else if let Some((next, exit_true)) = latch_split(ssa, t, hb) {
            let cb = ssa.op(t).get::<llvm::CondBrOp>().expect("latch_split 认过");
            let (x, from, n) = if exit_true { (cb.true_dest, 1, cb.true_dest_operands.len()) } else { (cb.false_dest, 1 + next.len(), cb.false_dest_operands.len()) };
            let out = cfg.index(x).is_some_and(|x| !l.contains(x));
            (next, if out { from..from + n } else { 0..0 })
        } else {
            continue;
        };
        let args = ssa.block(hb).args();
        if next.len() != args.len() {
            continue;
        }
        let mut edge = Vec::new();
        for (&p, &q) in args.iter().zip(&next) {
            let Some(c) = const_step(cx.ctx(), ssa, q, p).filter(|&c| c != 0) else { continue };
            let Some(qb) = ssa.value(q).defining_op().and_then(|d| ssa.op(d).parent_block()).and_then(|b| cfg.index(b)) else { continue };
            // p 自己，与 p 加常量、循环里只当读写地址用（选指令时并进寻址）的值
            let derived = ssa.value(p).uses().iter().filter_map(|u| ssa.op(u.op).results().first().copied()).filter(|&v| v != q);
            for v in core::iter::once(p).chain(derived) {
                let Some(d) = const_step(cx.ctx(), ssa, v, p).and_then(|k| k.checked_sub(c)).filter(|&d| i32::try_from(d).is_ok()) else { continue };
                let uses = ssa.value(v).uses();
                let (mut out, mut on_edge, mut needed) = (Vec::new(), Vec::new(), false);
                for u in uses {
                    let i = u.index as usize;
                    match ssa.op(u.op).parent_block().and_then(|b| cfg.index(b)) {
                        Some(ub) if !l.contains(ub) => {
                            if cfg.dominates(qb, ub) {
                                out.push((u.op, i, v, q, d));
                            }
                        }
                        _ if u.op == t && exit.contains(&i) => on_edge.push((i - exit.start, v, q, d)),
                        _ => {
                            let op = ssa.op(u.op);
                            needed |= !(op.is::<llvm::LoadOp>() || op.get::<llvm::StoreOp>().is_some_and(|s| s.value != v));
                        }
                    }
                }
                if v == p || !needed {
                    outside.append(&mut out);
                    edge.append(&mut on_edge);
                }
            }
        }
        if !edge.is_empty() {
            edges.push((hb, latch, t, edge));
        }
    }
    let mut stale: Vec<ValueId> = Vec::new();
    for (user, i, v, q, d) in outside {
        if ssa.op(user).operands().get(i) == Some(&v) {
            let x = plus(cx, ssa, q, d, At::Before(user));
            ssa.op_mut(user).set_operand(i, x);
            stale.push(v);
        }
    }
    // 从后往前插出口块：前面的块序号不变，不必逐个查位置
    edges.sort_unstable_by_key(|e| core::cmp::Reverse(e.1));
    for (hb, latch, t, edge) in edges {
        let Some(mut cb) = ssa.op(t).get::<llvm::CondBrOp>() else { continue };
        let split = ssa.region_mut(r).insert_block(latch + 1);
        let (dest, operands) = if cb.true_dest == hb { (&mut cb.false_dest, &mut cb.false_dest_operands) } else { (&mut cb.true_dest, &mut cb.true_dest_operands) };
        let (dest, mut operands) = (core::mem::replace(dest, split), core::mem::take(operands));
        // 同一个值在这条边上只算一次
        let mut made: Option<(ValueId, ValueId)> = None;
        for (i, v, q, d) in edge {
            let x = match made {
                Some((w, x)) if w == v => x,
                _ => plus(cx, ssa, q, d, At::End(split)),
            };
            made = Some((v, x));
            operands[i] = x;
            stale.push(v);
        }
        let mut b = Build::new(ssa, cx.dialects());
        b.op(&llvm::BrOp { dest, dest_operands: operands, ..Default::default() }, At::End(split));
        b.op(&cb, At::Before(t));
        ssa.op_mut(t).erase();
    }
    erase_unused(ssa, stale);
}

/// `v` = `p` + 常量时的常量：指针按字节，整数只认 64 位
fn const_step(ctx: &Context, ssa: &StaticSingleAssignment<'_>, v: ValueId, p: ValueId) -> Option<i64> {
    if is_llvm_ptr(ctx, ssa.value(p).ty()) {
        ptr_offset(ssa, v, p)
    } else {
        offset_from(ssa, v, p).filter(|_| ctx.scalar_int_width(ssa.value(p).ty()) == Some(64)).map(|c| c as i64)
    }
}

/// 在 `at` 处算 `q` + `d`（指针按字节）
fn plus(cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, q: ValueId, d: i64, at: At) -> ValueId {
    if d == 0 {
        return q;
    }
    let (ctx, res) = (cx.ctx(), ssa.value(q).ty());
    let ptr = is_llvm_ptr(ctx, res);
    let mut b = Build::new(ssa, cx.dialects());
    if ptr {
        return b.value(&llvm::GEPOp { base: q, raw_constant_indices: ctx.dense_array(32, &[d]), elem_type: ctx.attr(AttrData::Type(Ty::I8)), res, ..Default::default() }, at);
    }
    let rhs = b.value(&llvm::ConstantOp { value: ctx.attr(AttrData::int(d as i128, Some(res))), res, ..Default::default() }, at);
    b.value(&llvm::AddOp { lhs: q, rhs, res, ..Default::default() }, at)
}

/// 没人用了的地址 / 加法删掉
fn erase_unused(ssa: &mut StaticSingleAssignment<'_>, mut vs: Vec<ValueId>) {
    vs.sort_unstable();
    vs.dedup();
    for v in vs {
        if let Some(o) = ssa.value(v).defining_op().filter(|&o| ssa.op(o).is::<llvm::GEPOp>() || ssa.op(o).is::<llvm::AddOp>())
            && !ssa.value(v).has_uses()
        {
            ssa.op_mut(o).erase();
        }
    }
}

/// 头上没人用的块参数去掉（归纳变量合并之后剩下的）：不去掉的话每圈仍要算出它的下一个值
fn drop_unused_args(cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, r: RegionId) {
    let Some(cfg) = Cfg::new(ssa, r) else { return };
    for l in loops(&cfg) {
        let ([latch], Some(pre)) = (&l.latches[..], l.entering(&cfg)) else { continue };
        let hb = cfg.blocks[l.header];
        for k in (0..ssa.block(hb).args().len()).rev() {
            if ssa.value(ssa.block(hb).args()[k]).has_uses() {
                continue;
            }
            let ends = [pre, *latch].map(|b| ssa.block(cfg.blocks[b]).last_op());
            let [Some(pt), Some(lt)] = ends else { break };
            let next = latch_split(ssa, lt, hb).map(|(n, _)| n).or_else(|| ssa.op(lt).get::<llvm::BrOp>().map(|b| b.dest_operands));
            let (Some(next), true) = (next, ssa.op(pt).is::<llvm::BrOp>()) else { break };
            drop_header_arg(cx, ssa, pt, lt, hb, k);
            ssa.block_mut(hb).erase_arg(k);
            erase_unused(ssa, alloc::vec![next[k]]);
        }
    }
}

/// 等号比较改比加过常量的值：`q = add p, K` 与 `icmp eq/ne p, C`，p 只给这两处用、q 的块
/// 支配比较的块（同一块时 q 挪到比较之前）时，改成 `icmp eq/ne q, C + K`（模 2ʷ 下等价）。p 在 q 之后就死了，q 与 p 能占同一个寄存器，回边上不再拷贝，
/// 减 1 与比较合成 subs（同 LLVM LSR 让出口比较用 IV.next）。hashbrown reserve_rehash 的计数器：`sub x5, x3, #1; cmp x3, #1;
/// b.eq; mov x3, x5` → `subs; b.eq`
fn cmp_via_next(cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, r: RegionId) {
    let ctx = cx.ctx();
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
            let Some(w) = ctx.scalar_int_width(ssa.value(p).ty()) else { continue };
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
        let q = ssa.op(step).results()[0];
        let ty_id = ssa.value(q).ty();
        let ty = ssa.value(q).ty().clone();
        let w = ctx.scalar_int_width(ty).unwrap_or(64);
        let lit = if w >= 64 { nc as i64 } else { ((nc << (64 - w)) as i64) >> (64 - w) };
        if ssa.op(step).parent_block() == ssa.op(ic_op).parent_block() && !before(ssa, step, ic_op) {
            ssa.op_mut(step).detach();
            ssa.op_mut(step).insert(At::Before(ic_op));
        }
        let mut b = Build::new(ssa, cx.dialects());
        let cv = b.value(&llvm::ConstantOp { value: ctx.attr(AttrData::int(lit as i128, Some(ty.clone()))), res: ty_id, ..Default::default() }, At::Before(ic_op));
        let h_res = mlircontext::Ty::I1;
        let nic = b.value(&llvm::ICmpOp { lhs: q, rhs: cv, predicate: ic.predicate, res: h_res, ..Default::default() }, At::Before(ic_op));
        let old = ssa.op(ic_op).results()[0];
        ssa.value_mut(old).replace_all_uses(nic);
        ssa.op_mut(ic_op).erase();
    }
}

/// 同一块里 `a` 在 `b` 之前
fn before(ssa: &StaticSingleAssignment<'_>, a: OpId, b: OpId) -> bool {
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
fn ptr_iv(cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, r: RegionId) {
    let ctx = cx.ctx();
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
            mlircontext::Def::Result(d, _) => block_in(ssa, d, r).and_then(|b| cfg.index(b)).is_some_and(|b| !l.contains(b)),
            mlircontext::Def::Arg(b, _) => cfg.index(b).is_none_or(|b| !l.contains(b)),
            mlircontext::Def::Forward(_) => false,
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
                let single = matches!(ctx.attr_data(g.raw_constant_indices), AttrData::DenseArray { values, .. } if values.len() == 1);
                if !in_loop(u.op) || g.dynamic_indices != [v] || !outside(g.base) || !single {
                    return None;
                }
                out.push((u.op, g));
            }
            Some(out)
        };
        let mut found = None;
        for (k, &i) in args.iter().enumerate() {
            if ctx.scalar_int_width(ssa.value(i).ty()) != Some(64) {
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
                    (x.results()[0], Some(other))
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
                let ty = b.ssa.value(i0).ty();
                b.value(&llvm::AddOp { lhs: i0, rhs: inv, res: ty, ..Default::default() }, at)
            }
            None => i0,
        };
        let p0 = b.value(&llvm::GEPOp { dynamic_indices: alloc::vec![idx0], no_wrap_flags: None, ..t.clone() }, at);
        let pty = ssa.value(p0).ty();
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
        let i64t = Ty::I64;
        let h_res = i64t;
        let one = b.value(&llvm::ConstantOp { value: ctx.attr(AttrData::int(1, Some(i64t.clone()))), res: h_res, ..Default::default() }, At::Before(lt));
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
            let gr = ssa.op(g).results()[0];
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
fn latch_split(ssa: &StaticSingleAssignment<'_>, lt: OpId, hb: BlockId) -> Option<(Vec<ValueId>, bool)> {
    let cb = ssa.op(lt).get::<llvm::CondBrOp>()?;
    if cb.true_dest == hb && cb.false_dest != hb {
        Some((cb.true_dest_operands, false))
    } else if cb.false_dest == hb && cb.true_dest != hb {
        Some((cb.false_dest_operands, true))
    } else {
        None
    }
}

/// 把块参数 k 从头上去掉：前置块的 br、回边的 br / cond_br 都少送这一个（调用方保证参数已没有别的用处）
fn drop_header_arg(cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, pt: OpId, lt: OpId, hb: BlockId, k: usize) {
    for t in [pt, lt] {
        if let Some(mut br) = ssa.op(t).get::<llvm::BrOp>() {
            br.dest_operands.remove(k);
            let mut b = Build::new(ssa, cx.dialects());
            b.op(&br, At::Before(t));
            ssa.op_mut(t).erase();
        }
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
fn drop_lockstep(cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, r: RegionId) {
    let ctx = cx.ctx();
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
                    && ctx.scalar_int_width(ssa.value(args[k]).ty()) == Some(64)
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
                    mlircontext::Def::Result(d, _) => block_in(ssa, d, r).and_then(|x| cfg.index(x)).is_some_and(|x| l.contains(x)),
                    mlircontext::Def::Arg(x, _) => cfg.index(x).is_some_and(|x| l.contains(x)),
                    mlircontext::Def::Forward(_) => true,
                };
                let Some(&ki) = ivs.iter().find(|&&k| k != kb && ((ic.lhs == next[k] && !in_l(ic.rhs)) || (ic.rhs == next[k] && !in_l(ic.lhs)))) else { continue };
                let n = if ic.lhs == next[ki] { ic.rhs } else { ic.lhs };
                job = Some((pt, lt, hb, kb, pbr.dest_operands[kb], pbr.dest_operands[ki], bn, n));
                break 'l;
            }
        }
        let Some((pt, lt, hb, kb, b0, i0, bn, n)) = job else { return };
        let ty = ssa.value(b0).ty();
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
fn count_down_eq(cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, r: RegionId) {
    let ctx = cx.ctx();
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
            mlircontext::Def::Result(d, _) => block_in(ssa, d, r).and_then(|b| cfg.index(b)).is_some_and(|b| !l.contains(b)),
            mlircontext::Def::Arg(b, _) => cfg.index(b).is_none_or(|b| !l.contains(b)),
            mlircontext::Def::Forward(_) => false,
        };
        let (q, n) = if outside(ic.rhs) { (ic.lhs, ic.rhs) } else if outside(ic.lhs) { (ic.rhs, ic.lhs) } else { continue };
        if ctx.scalar_int_width(ssa.value(q).ty()) != Some(64) {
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
        let ty_id = ssa.value(n).ty();
        let ty = ssa.value(n).ty().clone();
        let mut b = Build::new(ssa, cx.dialects());
        let c0 = b.value(&llvm::SubOp { lhs: n, rhs: i0, res: ty_id, ..Default::default() }, At::Before(pt));
        let Some(mut br) = ssa.op(pt).get::<llvm::BrOp>() else { continue };
        br.dest_operands[k] = c0;
        let mut b = Build::new(ssa, cx.dialects());
        b.op(&br, At::Before(pt));
        ssa.op_mut(pt).erase();
        let cst = |b: &mut Build<'_, '_>, v: i64, at: At| b.value(&llvm::ConstantOp { value: ctx.attr(AttrData::int(v as i128, Some(ty.clone()))), res: ty_id, ..Default::default() }, at);
        let q = ssa.op(add_op).results()[0];
        // 出口边传出去的 q：出来时原来是 n（改写后 q 是新计数 0），换成 n
        if let Some(lt) = ssa.value(ssa.op(ic_op).results()[0]).uses().first().map(|u| u.op)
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
        let old = ssa.op(ic_op).results()[0];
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
fn count_down_rem(cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, r: RegionId) {
    let ctx = cx.ctx();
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
        if ic.predicate != llvm::ICmpPredicate::Uge || ctx.scalar_int_width(ssa.value(ic.lhs).ty()) != Some(64) {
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
            if let mlircontext::Def::Arg(b, i) = ssa.value(sv).def()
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
        let ty_id = ssa.value(r0).ty();
        let ty = ssa.value(r0).ty().clone();
        let cst = |b: &mut Build<'_, '_>, v: i64, at: At| b.value(&llvm::ConstantOp { value: ctx.attr(AttrData::int(v as i128, Some(ty.clone()))), res: ty_id, ..Default::default() }, at);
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
        let q = ssa.op(add_op).results()[0];
        // 出口边（回边终结符的假边）传出去的 q 也是循环外的用处：出来时 q 已是新计数（0），换成余数
        let Some(lt) = ssa.value(ssa.op(ic_op).results()[0]).uses().first().map(|u| u.op) else { continue };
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
        let old = ssa.op(ic_op).results()[0];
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
    fn rotate_one(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, r: RegionId, rotated: &mut IdSet<BlockId>) -> bool {
        let Some(cfg) = Cfg::new(ssa, r) else { return false };
        for l in loops(&cfg) {
            if !rotated.contains(&cfg.blocks[l.header]) && self.try_rotate(cx, ssa, r, &cfg, &l, rotated) {
                return true;
            }
        }
        false
    }

    fn try_rotate(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, r: RegionId, cfg: &Cfg, l: &Loop, rotated: &mut IdSet<BlockId>) -> bool {
        let ctx = cx.ctx();
        let [latch] = l.latches[..] else { return false };
        if latch == l.header {
            return false;
        }
        let Some(entering) = l.entering(cfg) else { return false };
        let (hb, lb, pb) = (cfg.blocks[l.header], cfg.blocks[latch], cfg.blocks[entering]);
        // P、L 都以只跳 H 的 llvm.br 结束。以只有一边去 H 的 llvm.cond_br 结束（L：循环体末尾判断出口，serde_json 的 SWAR，
        // 找到转义字符就出；P：剥出来的第一圈，末尾同样判断出口）的，其余条件都满足时先把这条边拆出一个只有 `br H(..)` 的块，
        // 下一轮就是普通的了
        let only_br_to = |b: BlockId| ssa.block(b).last_op().and_then(|t| ssa.op(t).get::<llvm::BrOp>()).filter(|br| br.dest == hb);
        // 去 H 的跳转；要拆边的另给原来的 cond_br
        let into = |b: BlockId| -> Option<(llvm::BrOp, Option<OpId>)> {
            if let Some(br) = only_br_to(b) {
                return Some((br, None));
            }
            let t = ssa.block(b).last_op().filter(|&t| ssa.op(t).get::<llvm::CondBrOp>().is_some_and(|c| (c.true_dest == hb) != (c.false_dest == hb)))?;
            let (_, _, ops) = edge_operands(ssa, &self.branches, b, hb)?;
            Some((llvm::BrOp { dest: hb, dest_operands: ops, ..Default::default() }, Some(t)))
        };
        let (Some((lbr, lsplit)), Some((pbr, psplit))) = (into(lb), into(pb)) else { return false };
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
        // 出口块只有 H 一个前驱（先拆出口边试过，无收益）
        if cfg.preds[xi] != [l.header] {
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
        if let Some((t, br)) = lsplit.map(|t| (t, &lbr)).or(psplit.map(|t| (t, &pbr))) {
            let nb = ssa.region_mut(r).add_block();
            Build::new(ssa, cx.dialects()).op(br, At::End(nb));
            let i = ssa.op(t).successors().iter().position(|&s| s == hb).expect("一边去 H");
            let h = self.branches.get(ctx.sym_str(ssa.op(t).data().name())).expect("llvm.cond_br is a branch");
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
                let ty = ssa.value(v).ty();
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
            let h = self.branches.get(ctx.sym_str(ssa.op(t).data().name())).expect("llvm.cond_br is a branch");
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
        // 3. 原来的头没有前驱了，循环的头现在是 B
        ssa.erase_blocks(&[hb]);
        rotated.insert(body);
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
        ds.declare(&mut ctx);
        let mut cfg = ds.parse((&crate::test_exec(), &ctx), src).unwrap();
        let mut ssa = StaticSingleAssignment::new(&mut cfg);
        PassManager::new().add(LoopRotate::new()).add(InstCombine::new()).run((&crate::test_exec(), PassCx::new(&ctx, &ds)), &mut ssa).unwrap();
        ds.print((&crate::test_exec(), &ctx), &ssa, false)
    }

    #[test]
    fn count_down_remainder() {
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
        ds.declare(&mut ctx);
        let mut cfg = ds.parse((&crate::test_exec(), &ctx), src).unwrap();
        let mut ssa = StaticSingleAssignment::new(&mut cfg);
        PassManager::new().add(LoopRotate::new().exit_uses_only()).run((&crate::test_exec(), PassCx::new(&ctx, &ds)), &mut ssa).unwrap();
        let got = ds.print((&crate::test_exec(), &ctx), &ssa, false);
        assert!(got.contains("llvm.lshr %arg0") && got.contains("llvm.and %arg0") && got.contains(r#"llvm.icmp "ne""#), "{got}");
    }

    /// sort 的 collect 形状：src[i]、dst[i + len₀] 换成指针归纳变量，与 i 同步的长度计数删掉（终值 len₀ + n），
    /// i 改成向下数（判 == 0）
    #[test]
    fn pointer_iv_lsr() {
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
        ds.declare(&mut ctx);
        let mut cfg = ds.parse((&crate::test_exec(), &ctx), src).unwrap();
        let mut ssa = StaticSingleAssignment::new(&mut cfg);
        PassManager::new().add(LoopRotate::new().exit_uses_only()).run((&crate::test_exec(), PassCx::new(&ctx, &ds)), &mut ssa).unwrap();
        let got = ds.print((&crate::test_exec(), &ctx), &ssa, false);
        // 头参数：向下数的 c 与两个指针（长度计数没了）
        let hdr = got.lines().find(|l| l.trim_start().starts_with("^bb1(")).unwrap_or("");
        assert_eq!(hdr.matches("!llvm.ptr").count(), 2, "{got}");
        assert_eq!(hdr.matches(": i64").count(), 1, "{got}");
        assert!(!got.contains("%src[%") || got.contains("[1]"), "{got}");
    }

    fn run_exit(src: &str) -> String {
        let mut ds = Dialects::new();
        ds.add(dialect!(Builtin));
        ds.add(dialect!(Llvm));
        let mut ctx = Context::new();
        ds.declare(&mut ctx);
        let mut cfg = ds.parse((&crate::test_exec(), &ctx), src).unwrap();
        let mut ssa = StaticSingleAssignment::new(&mut cfg);
        PassManager::new().add(LoopRotate::new().exit_uses_only()).run((&crate::test_exec(), PassCx::new(&ctx, &ds)), &mut ssa).unwrap();
        ds.print((&crate::test_exec(), &ctx), &ssa, false)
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
        ds.declare(&mut ctx);
        let mut cfg = ds.parse((&crate::test_exec(), &ctx), src).unwrap();
        let mut ssa = StaticSingleAssignment::new(&mut cfg);
        PassManager::new().add(LoopRotate::new().exit_uses_only()).run((&crate::test_exec(), PassCx::new(&ctx, &ds)), &mut ssa).unwrap();
        let got = ds.print((&crate::test_exec(), &ctx), &ssa, false);
        assert!(got.contains("[-8]"), "出口用 q - 8：{got}");
        assert!(!got.contains("inbounds|nuw %3[-8]") && !got.lines().any(|l| l.contains("[-8]") && l.contains("nuw")), "负偏移不带 nuw：{got}");
    }

    /// 只在出口用的 p + 8：循环里不再算，出口边上用 q - 8；循环里当比较数用的 p + 4 不动；没人用的头参数去掉
    #[test]
    fn exit_edge_via_next() {
        let got = run_exit(r#"llvm.func @h(!llvm.ptr, !llvm.ptr)
llvm.func @f(%p0: !llvm.ptr, %e: !llvm.ptr) {
  llvm.br ^bb1(%p0, %p0 : !llvm.ptr, !llvm.ptr)
^bb1(%p: !llvm.ptr, %unused: !llvm.ptr):
  %a = llvm.getelementptr %p[8] : (!llvm.ptr) -> !llvm.ptr, i8
  %b = llvm.getelementptr %p[4] : (!llvm.ptr) -> !llvm.ptr, i8
  %u = llvm.getelementptr %p[24] : (!llvm.ptr) -> !llvm.ptr, i8
  %x = llvm.load %a : !llvm.ptr -> i64
  llvm.store %x, %p : i64, !llvm.ptr
  %q = llvm.getelementptr %p[16] : (!llvm.ptr) -> !llvm.ptr, i8
  %c = llvm.icmp "ult" %b, %e : !llvm.ptr
  llvm.cond_br %c, ^bb1(%q, %u : !llvm.ptr, !llvm.ptr), ^bb2(%a, %b : !llvm.ptr, !llvm.ptr)
^bb2(%y: !llvm.ptr, %z: !llvm.ptr):
  llvm.call @h(%y, %z) : (!llvm.ptr, !llvm.ptr) -> ()
  llvm.return
}
"#);
        assert_eq!(got.matches("[-8]").count(), 1, "{got}");
        assert!(!got.contains("[-12]") && got.contains("[4]"), "循环里要用的值不动：{got}");
        assert!(!got.contains("[24]") && got.lines().any(|l| l.starts_with("^bb1(") && l.matches("!llvm.ptr").count() == 1), "没人用的头参数去掉：{got}");
    }

    /// 同一个 p + 8 在出口之后有两处用处，都换成 q - 8；原来那个只删一次
    #[test]
    fn exit_value_used_twice() {
        let got = run_exit(r#"llvm.func @h(!llvm.ptr, !llvm.ptr)
llvm.func @f(%p0: !llvm.ptr, %e: !llvm.ptr) {
  llvm.br ^bb1(%p0 : !llvm.ptr)
^bb1(%p: !llvm.ptr):
  %a = llvm.getelementptr %p[8] : (!llvm.ptr) -> !llvm.ptr, i8
  %q = llvm.getelementptr %p[16] : (!llvm.ptr) -> !llvm.ptr, i8
  %c = llvm.icmp "ult" %q, %e : !llvm.ptr
  llvm.cond_br %c, ^bb1(%q : !llvm.ptr), ^bb2(%a, %a : !llvm.ptr, !llvm.ptr)
^bb2(%y: !llvm.ptr, %z: !llvm.ptr):
  llvm.call @h(%y, %z) : (!llvm.ptr, !llvm.ptr) -> ()
  llvm.call @h(%a, %a) : (!llvm.ptr, !llvm.ptr) -> ()
  llvm.return
}
"#);
        assert!(!got.contains("[8]") && got.contains("[-8]"), "{got}");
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

    /// 入口块以条件分支结束（剥出来的第一圈，末尾判断出口）也能转：先拆出入口边。入口还有第二条边进头时不转
    #[test]
    fn rotate_cond_br_entry() {
        let f = |other: &str| {
            format!(
                r#"llvm.func @g(i64) -> i1
llvm.func @f(%n: i64, %c: i1) {{
  %one = llvm.mlir.constant(1 : i64) : i64
  %zero = llvm.mlir.constant(0 : i64) : i64
  llvm.cond_br %c, ^bb1(%zero : i64), {other}
^bb1(%i: i64):
  %end = llvm.icmp "eq" %i, %n : i64
  llvm.cond_br %end, ^bb3, ^bb2
^bb2:
  %x = llvm.call @g(%i) : (i64) -> i1
  %i1 = llvm.add %i, %one : i64
  llvm.br ^bb1(%i1 : i64)
^bb3:
  llvm.br ^bb4
^bb4:
  llvm.return
}}
"#
            )
        };
        assert_eq!(run(&f("^bb4")).matches("llvm.icmp").count(), 2, "{}", run(&f("^bb4")));
        assert_eq!(run(&f("^bb1(%one : i64)")).matches("llvm.icmp").count(), 1);
    }

}
