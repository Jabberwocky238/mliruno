//! `JumpThreading`（`llvm-jump-threading`）：前驱传进合流块的实参是常量、能定下合流块末尾 `llvm.cond_br` 的去向时，
//! 让这个前驱直接走到确定的后继（LLVM `JumpThreading` 的常用部分；mliruno 专有）。
//!
//! 只做一种形状：合流块 B 里只有至多 [`MAX_DUP`] 条纯运算（加减、位运算、扩展 / 截断、比较、`select`），末尾是
//! `llvm.cond_br`，条件由 B 的块参数算出；前驱 P 以无条件 `llvm.br` 进 B，传的实参代进去能算出条件。这时给 P 复制一份
//! B（块参数换成 P 传的值，末尾直接跳到确定的后继 S），P 改跳到这份复制。
//!
//! SSA 修补：复制之后 B 里定义的值有两个定义（B 里的原值、复制块里的值），它们在 B 外的用处按到达的定义重写（同 LLVM
//! `SSAUpdater`：沿前驱找，多前驱的块加块参数接各前驱的值；多出来的平凡块参数由之后的 instcombine 去掉）。不穿过循环头。
//!
//! 典型是 `Option` / `Result` 的 `?` 链：几个分支各算出（判别值，载荷）合流，合流后再按判别值判一次，可是大多数分支
//! 传进来的判别值是常量（hex::decode 每个字符的 `val()`）。

use alloc::vec::Vec;

use functable::MultiThreadExecutor;
use mlircontext::{ApInt, BlockId, IdMap, OpId, RegionId, Traits, ValueId};
use mlirformat::ConstQuery;
use mlirformat::dialects::llvm::{self, ICmpPredicate};
use mlirformat::{At, Mapping, SsaCfg};

use crate::passes::conversions::Build;

use crate::analysis::{block_in, loops, Cfg};
use crate::passes::manager::{isolated_children, run_each};
use crate::{BranchTable, Pass, PassCx, PassError};

/// 复制的合流块里纯运算的条数上限（同 LLVM `jump-threading-threshold` 的 6 条起步）
const MAX_DUP: usize = 6;

/// 按代价计（[`MAX_DUP`] 只计折不成常量的）时合流块运算总数的上限
const MAX_DUP_TOTAL: usize = 32;

/// 每个 region 至多做几次（每次改完重算 CFG）
const MAX_THREADS: usize = 64;

/// llvm-jump-threading
pub struct JumpThreading {
    branches: BranchTable,
}

impl Default for JumpThreading {
    fn default() -> Self {
        Self { branches: BranchTable::upstream() }
    }
}

impl JumpThreading {
    pub fn new() -> Self {
        Self::default()
    }
}

/// 能复制、能代常量算的纯运算
fn cheap(ssa: &SsaCfg<'_>, o: OpId) -> bool {
    let x = ssa.op(o);
    x.is::<llvm::AddOp>()
        || x.is::<llvm::SubOp>()
        || x.is::<llvm::AndOp>()
        || x.is::<llvm::OrOp>()
        || x.is::<llvm::XOrOp>()
        || x.is::<llvm::ZExtOp>()
        || x.is::<llvm::TruncOp>()
        || x.is::<llvm::ICmpOp>()
        || x.is::<llvm::SelectOp>()
        || x.is::<llvm::ConstantOp>()
}

/// 两块穿透时还能复制的：纯运算，以及非 volatile、非原子的读写（沿两条互不相交的路径各执行一次，读写序列不变）
fn dupable(ssa: &SsaCfg<'_>, o: OpId) -> bool {
    if cheap(ssa, o) {
        return true;
    }
    let x = ssa.op(o);
    if let Some(l) = x.get::<llvm::LoadOp>() {
        return !l.volatile_ && l.ordering.is_none();
    }
    if let Some(st) = x.get::<llvm::StoreOp>() {
        return !st.volatile_ && st.ordering.is_none();
    }
    false
}

/// 条件 `cond` 是 `icmp eq/ne 块参数, x`（两边次序任意）、这条边给那个块参数传进来的正是 x：给出条件值（不要求常量）
fn ident_cmp(ssa: &SsaCfg<'_>, cond: ValueId, args: &[ValueId], incoming: &[ValueId]) -> Option<u64> {
    let cmp = ssa.value(cond).defining::<llvm::ICmpOp>()?;
    let eq = match cmp.predicate {
        ICmpPredicate::Eq => true,
        ICmpPredicate::Ne => false,
        _ => return None,
    };
    let same = |x: ValueId, y: ValueId| args.iter().position(|&a| a == x).is_some_and(|k| incoming.get(k) == Some(&y));
    (same(cmp.lhs, cmp.rhs) || same(cmp.rhs, cmp.lhs)).then_some(u64::from(eq))
}

/// 按位宽 `w` 符号扩展
fn sext(v: u64, w: u32) -> i64 {
    if w >= 64 { v as i64 } else { ((v << (64 - w)) as i64) >> (64 - w) }
}

/// 在 `env`（块参数 → 常量）下算 `v`；算不出返回 `None`。只看块 `b` 里的运算
fn eval(ssa: &SsaCfg<'_>, v: ValueId, env: &[(ValueId, u64)], b: mlircontext::BlockId, depth: u32) -> Option<u64> {
    eval_in(ssa, v, env, &[b], depth)
}

/// 同 [`eval`]，运算可以在 `bs` 里任一块
fn eval_in(ssa: &SsaCfg<'_>, v: ValueId, env: &[(ValueId, u64)], bs: &[mlircontext::BlockId], depth: u32) -> Option<u64> {
    if let Some(c) = ssa.const_u64(v) {
        return Some(c);
    }
    if let Some(&(_, c)) = env.iter().find(|(a, _)| *a == v) {
        return Some(c);
    }
    if depth == 0 {
        return None;
    }
    let d = ssa.value(v).defining_op()?;
    if !ssa.op(d).parent_block().is_some_and(|pb| bs.contains(&pb)) {
        return None;
    }
    let w = ssa.value(v).ty().scalar_int_width().filter(|&w| w <= 64)?;
    let ev = |x: ValueId| eval_in(ssa, x, env, bs, depth - 1);
    let op = ssa.op(d);
    let r = if let Some(x) = op.get::<llvm::AddOp>() {
        ev(x.lhs)?.wrapping_add(ev(x.rhs)?)
    } else if let Some(x) = op.get::<llvm::SubOp>() {
        ev(x.lhs)?.wrapping_sub(ev(x.rhs)?)
    } else if let Some(x) = op.get::<llvm::AndOp>() {
        ev(x.lhs)? & ev(x.rhs)?
    } else if let Some(x) = op.get::<llvm::OrOp>() {
        ev(x.lhs)? | ev(x.rhs)?
    } else if let Some(x) = op.get::<llvm::XOrOp>() {
        ev(x.lhs)? ^ ev(x.rhs)?
    } else if let Some(x) = op.get::<llvm::ZExtOp>() {
        ev(x.arg)?
    } else if let Some(x) = op.get::<llvm::TruncOp>() {
        ev(x.arg)?
    } else if let Some(x) = op.get::<llvm::SelectOp>() {
        if ev(x.condition)? & 1 == 1 { ev(x.true_value)? } else { ev(x.false_value)? }
    } else if let Some(x) = op.get::<llvm::ICmpOp>() {
        let wo = ssa.value(x.lhs).ty().scalar_int_width().filter(|&w| w <= 64)?;
        let (a, c) = (ApInt::low_bits(ev(x.lhs)?, wo), ApInt::low_bits(ev(x.rhs)?, wo));
        let (sa, sc) = (sext(a, wo), sext(c, wo));
        let t = match x.predicate {
            ICmpPredicate::Eq => a == c,
            ICmpPredicate::Ne => a != c,
            ICmpPredicate::Ult => a < c,
            ICmpPredicate::Ule => a <= c,
            ICmpPredicate::Ugt => a > c,
            ICmpPredicate::Uge => a >= c,
            ICmpPredicate::Slt => sa < sc,
            ICmpPredicate::Sle => sa <= sc,
            ICmpPredicate::Sgt => sa > sc,
            ICmpPredicate::Sge => sa >= sc,
        };
        u64::from(t)
    } else {
        return None;
    };
    Some(ApInt::low_bits(r, w))
}

impl Pass for JumpThreading {
    fn name(&self) -> &str {
        "llvm-jump-threading"
    }

    fn per_function(&self) -> bool {
        true
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, op: OpId, exec: &MultiThreadExecutor) -> Result<(), PassError> {
        let ctx = cx.ctx();
        if !ctx.has_trait(ssa.op(op).data(), Traits::IS_ISOLATED_FROM_ABOVE) || ssa.op(op).is::<mlirformat::dialects::builtin::ModuleOp>() {
            let children = isolated_children(ctx, ssa, op);
            return run_each(self, cx, ssa, children, exec);
        }
        for r in ssa.op(op).regions().to_vec() {
            for _ in 0..MAX_THREADS {
                if !self.thread_one(cx, ssa, r) {
                    break;
                }
            }
        }
        Ok(())
    }
}

impl JumpThreading {
    /// 找一处能做的做掉；做了返回真
    fn thread_one(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'_>, r: RegionId) -> bool {
        let Some(cfg) = Cfg::new(ssa, r) else { return false };
        // 不穿过循环头（同 LLVM JumpThreading 的 LoopHeaders）：进循环的前驱传常量初值时会复制循环头、剥出一圈，
        // 循环形状坏了展开 / 向量化就认不出（ops::matmul4 的读 19 → 62）
        let headers: Vec<usize> = loops(&cfg).iter().map(|l| l.header).collect();
        for bi in 1..cfg.blocks.len() {
            if !cfg.reachable(bi) || headers.contains(&bi) {
                continue;
            }
            let b = cfg.blocks[bi];
            let Some(term) = ssa.block(b).last_op() else { continue };
            let Some(cb) = ssa.op(term).get::<llvm::CondBrOp>() else { continue };
            if cb.true_dest == cb.false_dest || cb.true_dest == b || cb.false_dest == b {
                continue;
            }
            let ops: Vec<OpId> = ssa.block(b).ops().filter(|&o| o != term).collect();
            // 复制上限只计代入常量后折不成常量的运算（同 LLVM 的代价估计扣掉会折掉的指令），总数另设上限 MAX_DUP_TOTAL——
            // hex decode 里 GenericShunt 的 Option<Result<u8>> 判别值合流块十来条运算，判别值传常量时几乎全部折掉。
            // 两块穿透时 B 里允许读写；单块穿透仍只认纯运算（见下面 eval 前的判断）
            // lifetime.start / end 也算（复制到每条路径上各执行一次，语义不变）——hashbrown
            // entry() 的 RustcEntry 合流块里有 lifetime.end，判别值是常量却不穿，表的地址经块参数 / ptrtoint 流走，SROA 拆不开
            // HashMap，插入循环每圈从栈上重读表的字段（map 1.22×）
            let marker = |o: OpId| ssa.op(o).is::<llvm::LifetimeStartOp>() || ssa.op(o).is::<llvm::LifetimeEndOp>();
            if ops.len() > MAX_DUP_TOTAL || !ops.iter().all(|&o| dupable(ssa, o) || marker(o)) {
                continue;
            }
            let b_pure = ops.iter().all(|&o| cheap(ssa, o) || marker(o));
            let args: Vec<ValueId> = ssa.block(b).args().to_vec();
            if args.is_empty() {
                continue;
            }
            // 前驱也可以是 cond_br / switch 的某一条边（逐个槽位穿），条件是 `块参数 == x`、
            // 这条边传进来的正是 x 时直接定（不要求常量）——inflate::core::decompress 回拷的三路汇合：只有一条边传进来的判别值
            // 等于比较的那个值，走到 memmove，那条路上长度是常量 4
            for &pi in &cfg.preds[bi] {
                let p = cfg.blocks[pi];
                let Some(pt) = ssa.block(p).last_op() else { continue };
                let is_br = ssa.op(pt).is::<llvm::BrOp>();
                // 边模式只认 cond_br 的边，前驱不能是 B 自己（自环边：复制的块又用 B 里的值，修补不对，libm 寄存器分配
                // 报 EntryLivein）
                if !is_br && !(ssa.op(pt).is::<llvm::CondBrOp>() && p != b) {
                    continue;
                }
                let Some(h) = self.branches.get(ssa.op(pt).data().name()) else { continue };
                let slots: Vec<usize> = ssa.op(pt).successors().iter().enumerate().filter(|&(_, &x)| x == b).map(|(i, _)| i).collect();
                for slot in slots {
                let Some(incoming) = h.operands(ssa, pt, slot) else { continue };
                if incoming.len() != args.len() {
                    continue;
                }
                let env: Vec<(ValueId, u64)> = args.iter().zip(&incoming).filter_map(|(&a, &v)| Some((a, ssa.const_u64(v)?))).collect();
                let idc = ident_cmp(ssa, cb.condition, &args, &incoming);
                if env.is_empty() && idc.is_none() {
                    continue;
                }
                let Some(c) = eval(ssa, cb.condition, &env, b, 8).or(idc) else {
                    if !is_br {
                        continue;
                    }
                    // 穿过两个块（同 LLVM threadThroughTwoBasicBlocks）：B 的分支与块参数无关、一边是
                    // 直接 unreachable 的块（越界 / 溢出的 panic），另一边 C 只有 B 一个前驱、C 的分支由 B 的块参数定——hex decode
                    // 的判别值合流块后面先查一次 enumerate 计数溢出、再判判别值
                    if self.thread_two(cx, ssa, r, &cfg, &headers, (p, pt, pi), b, &cb, &args, &incoming, &ops, &env) {
                        return true;
                    }
                    continue;
                };
                if !b_pure {
                    continue;
                }
                let left = ops.iter().filter(|&&o| ssa.op(o).results().iter().any(|&v| eval(ssa, v, &env, b, 8).is_none())).count();
                if left > MAX_DUP {
                    continue;
                }
                let (s, t, s_ops) = if c & 1 == 1 { (cb.true_dest, cb.false_dest, cb.true_dest_operands.clone()) } else { (cb.false_dest, cb.true_dest, cb.false_dest_operands.clone()) };
                let Some(si) = cfg.index(s) else { continue };
                if s == t || cfg.dominates(si, pi) {
                    continue;
                }
                let _ = t;
                self.rewrite(cx, ssa, r, (p, pt, slot), b, s, &s_ops, &args, &incoming, &ops);
                return true;
                }
            }
        }
        false
    }

    /// 两块穿透：见 [`Self::thread_one`] 里的说明；做了返回真
    #[allow(clippy::too_many_arguments)]
    fn thread_two(
        &self,
        cx: PassCx<'_>,
        ssa: &mut SsaCfg<'_>,
        r: RegionId,
        cfg: &Cfg,
        headers: &[usize],
        (p, pt, pi): (BlockId, OpId, usize),
        b: BlockId,
        cb: &llvm::CondBrOp,
        args: &[ValueId],
        incoming: &[ValueId],
        b_ops: &[OpId],
        env: &[(ValueId, u64)],
    ) -> bool {
        let cold = |x: BlockId| ssa.block(x).last_op().is_some_and(|t| ssa.op(t).is::<llvm::UnreachableOp>()) && ssa.block(x).len() <= 3;
        let (c, c_ops_in, cold_side) = if cold(cb.true_dest) && !cold(cb.false_dest) {
            (cb.false_dest, &cb.false_dest_operands, true)
        } else if cold(cb.false_dest) && !cold(cb.true_dest) {
            (cb.true_dest, &cb.true_dest_operands, false)
        } else {
            return false;
        };
        let _ = cold_side;
        let Some(ci) = cfg.index(c) else { return false };
        if !c_ops_in.is_empty() || cfg.preds[ci] != [cfg.index(b).unwrap_or(usize::MAX)] || headers.contains(&ci) || c == b {
            return false;
        }
        let Some(ct) = ssa.block(c).last_op() else { return false };
        let Some(ccb) = ssa.op(ct).get::<llvm::CondBrOp>() else { return false };
        let c_ops: Vec<OpId> = ssa.block(c).ops().filter(|&o| o != ct).collect();
        if c_ops.len() + b_ops.len() > MAX_DUP_TOTAL || !c_ops.iter().all(|&o| dupable(ssa, o)) || ccb.true_dest == ccb.false_dest {
            return false;
        }
        let Some(k) = eval_in(ssa, ccb.condition, env, &[b, c], 8) else { return false };
        let left = b_ops.iter().chain(&c_ops).filter(|&&o| ssa.op(o).results().iter().any(|&v| eval_in(ssa, v, env, &[b, c], 8).is_none())).count();
        if left > MAX_DUP {
            return false;
        }
        let (s, s_ops) = if k & 1 == 1 { (ccb.true_dest, ccb.true_dest_operands.clone()) } else { (ccb.false_dest, ccb.false_dest_operands.clone()) };
        // S 可以支配 P（S 是循环头、这条路回到循环开头：多出一条回边，SSA 修补照样处理环）
        if s == c || s == b || cfg.index(s).is_none() {
            return false;
        }
        let _ = pi;
        // B、C 里定义、在两块外有用处的值
        let outside = |ssa: &SsaCfg<'_>, defs: Vec<ValueId>| -> Vec<(ValueId, Vec<mlirformat::Use>)> {
            defs.into_iter()
                .map(|x| (x, ssa.value(x).uses().iter().filter(|u| { let q = block_in(ssa, u.op, r); q != Some(b) && q != Some(c) }).cloned().collect::<Vec<_>>()))
                .filter(|(_, us)| !us.is_empty())
                .collect()
        };
        let b_defs: Vec<ValueId> = args.iter().copied().chain(b_ops.iter().flat_map(|&o| ssa.op(o).results().to_vec())).collect();
        let c_defs: Vec<ValueId> = c_ops.iter().flat_map(|&o| ssa.op(o).results().to_vec()).collect();
        let (bo, co) = (outside(ssa, b_defs), outside(ssa, c_defs));
        // 复制：nb = B 的运算 + B 的分支（C 一侧改到 nc），nc = C 的运算 + 直接跳 S
        let nb = ssa.region_mut(r).add_block();
        let nc = ssa.region_mut(r).add_block();
        let mut map = Mapping::new();
        for (&a, &v) in args.iter().zip(incoming) {
            map.map_value(a, v);
        }
        for &o in b_ops {
            let cl = ssa.op_mut(o).clone_op(&mut map);
            ssa.op_mut(cl).insert(At::End(nb));
        }
        map.map_block(c, nc);
        let bt = ssa.block(b).last_op().expect("B ends in cond_br");
        let tcl = ssa.op_mut(bt).clone_op(&mut map);
        ssa.op_mut(tcl).insert(At::End(nb));
        for &o in &c_ops {
            let cl = ssa.op_mut(o).clone_op(&mut map);
            ssa.op_mut(cl).insert(At::End(nc));
        }
        let dest_operands: Vec<ValueId> = s_ops.iter().map(|&v| map.value(v)).collect();
        Build::new(ssa, cx.dialects()).op(&llvm::BrOp { dest: s, dest_operands, ..Default::default() }, At::End(nc));
        let h = self.branches.get(ssa.op(pt).data().name()).expect("llvm.br is a branch");
        h.set_operands(ssa, pt, 0, Vec::new());
        ssa.op_mut(pt).set_successor(0, nb);
        let _ = p;
        // SSA 修补
        let Some(cfg2) = Cfg::new(ssa, r) else { return true };
        for (defs, db, cb_) in [(bo, b, nb), (co, c, nc)] {
            let (Some(di), Some(ni)) = (cfg2.index(db), cfg2.index(cb_)) else { continue };
            for (x, _) in defs {
                let mut up = Updater { cfg: &cfg2, branches: &self.branches, cx, b: di, nb: ni, x, xc: map.value(x), memo: IdMap::default(), poison: None };
                let mut kept = Vec::new();
                while let Some(u) = current_uses(ssa, x, r, &[b, c, nb, nc]).into_iter().find(|u| !kept.contains(&u.op)) {
                    let Some(ub) = block_in(ssa, u.op, r).and_then(|q| cfg2.index(q)) else {
                        kept.push(u.op);
                        continue;
                    };
                    let v = up.value_in(ssa, ub);
                    replace_in(ssa, u.op, x, v);
                    if v == x {
                        kept.push(u.op);
                    }
                }
            }
        }
        true
    }

    /// 改写：给 P 复制一份 B（块参数换成 P 传的值），末尾直接跳 S；P 改跳到复制的块。之后 B 里定义的每个值有两个定义
    /// （B 里的原值、复制块里的值），在 B 外的用处按到达的定义重写（同 LLVM SSAUpdater：多前驱的块加块参数接各前驱的值）
    #[allow(clippy::too_many_arguments)]
    fn rewrite(
        &self,
        cx: PassCx<'_>,
        ssa: &mut SsaCfg<'_>,
        r: RegionId,
        (_p, pt, slot): (BlockId, OpId, usize),
        b: BlockId,
        s: BlockId,
        s_ops: &[ValueId],
        args: &[ValueId],
        incoming: &[ValueId],
        ops: &[OpId],
    ) {
        // B 里定义、在 B 外有用处的值，和这些用处（先记下：之后加的块参数实参也是用处）
        let defined: Vec<ValueId> = args.iter().copied().chain(ops.iter().flat_map(|&o| ssa.op(o).results().to_vec())).collect();
        let outside: Vec<(ValueId, Vec<mlirformat::Use>)> = defined
            .iter()
            .map(|&x| (x, ssa.value(x).uses().iter().filter(|u| block_in(ssa, u.op, r) != Some(b)).cloned().collect::<Vec<_>>()))
            .filter(|(_, us)| !us.is_empty())
            .collect();
        // 1. 复制 B 给 P
        let nb = ssa.region_mut(r).add_block();
        let mut map = Mapping::new();
        for (&a, &v) in args.iter().zip(incoming) {
            map.map_value(a, v);
        }
        for &o in ops {
            let c = ssa.op_mut(o).clone_op(&mut map);
            ssa.op_mut(c).insert(At::End(nb));
        }
        let dest_operands: Vec<ValueId> = s_ops.iter().map(|&v| map.value(v)).collect();
        Build::new(ssa, cx.dialects()).op(&llvm::BrOp { dest: s, dest_operands, ..Default::default() }, At::End(nb));
        // 2. P 改跳复制的块
        let h = self.branches.get(ssa.op(pt).data().name()).expect("llvm.br is a branch");
        h.set_operands(ssa, pt, slot, Vec::new());
        ssa.op_mut(pt).set_successor(slot, nb);
        // 3. SSA 修补
        let Some(cfg) = Cfg::new(ssa, r) else { return };
        let (Some(bi), Some(ni)) = (cfg.index(b), cfg.index(nb)) else { return };
        for (x, _) in outside {
            let mut up = Updater { cfg: &cfg, branches: &self.branches, cx, b: bi, nb: ni, x, xc: map.value(x), memo: IdMap::default(), poison: None };
            let mut kept = Vec::new();
            while let Some(u) = current_uses(ssa, x, r, &[b, nb]).into_iter().find(|u| !kept.contains(&u.op)) {
                let Some(ub) = block_in(ssa, u.op, r).and_then(|q| cfg.index(q)) else {
                    kept.push(u.op);
                    continue;
                };
                let v = up.value_in(ssa, ub);
                replace_in(ssa, u.op, x, v);
                if v == x {
                    kept.push(u.op);
                }
            }
        }
    }
}

/// `x` 现在的用处（不在 `skip` 的块里）。修补时现取：事先记下的用处下标会过时——给合流块加块参数时往前驱的 cond_br
/// 追加实参，排在后面的另一个后继的实参下标整体后移，按旧下标改会改错位置、真正的用处留着原值（regex-syntax
/// StrSearcher::next_match，可达块用着穿成不可达的块的参数）。加块参数时追加的原值 `x` 只出现在 B 的终结符里（在 skip 里）
fn current_uses(ssa: &SsaCfg<'_>, x: ValueId, r: RegionId, skip: &[BlockId]) -> Vec<mlirformat::Use> {
    ssa.value(x).uses().iter().filter(|u| block_in(ssa, u.op, r).is_some_and(|q| !skip.contains(&q))).cloned().collect()
}

/// op `o` 里现在还是 `x` 的操作数都换成 `v`（按现取的下标：算 `v` 时可能刚往 `o` 追加过实参）
fn replace_in(ssa: &mut SsaCfg<'_>, o: OpId, x: ValueId, v: ValueId) {
    let at: Vec<usize> = ssa.op(o).operands().iter().enumerate().filter(|&(_, &y)| y == x).map(|(i, _)| i).collect();
    for i in at {
        ssa.op_mut(o).set_operand(i, v);
    }
}

/// 一个值在两个定义（B 里的原值 `x`、复制块里的 `xc`）下的 SSA 修补
struct Updater<'u> {
    cfg: &'u Cfg,
    branches: &'u BranchTable,
    cx: PassCx<'u>,
    b: usize,
    nb: usize,
    x: ValueId,
    xc: ValueId,
    /// 块入口的值
    memo: IdMap<usize, ValueId>,
    /// 两个定义都到不了的地方（函数入口）用的 poison（建在入口块开头，支配一切）
    poison: Option<ValueId>,
}

impl Updater<'_> {
    /// 块 `q` 末尾的值，是两个定义之一时
    fn defined(&self, q: usize) -> Option<ValueId> {
        if q == self.b {
            Some(self.x)
        } else {
            (q == self.nb).then_some(self.xc)
        }
    }

    /// 块 `u` 入口的值；多个前驱汇合的块加块参数，接各前驱末尾的值
    fn value_in(&mut self, ssa: &mut SsaCfg<'_>, u: usize) -> ValueId {
        // 还没接上值的入边（汇合块，前驱），后进先出
        let mut edges = Vec::new();
        let value = self.reaching(ssa, u, &mut edges);
        while let Some((u, q)) = edges.pop() {
            let v = match self.defined(q) {
                Some(v) => v,
                None => self.reaching(ssa, q, &mut edges),
            };
            let (ub, qb) = (self.cfg.blocks[u], self.cfg.blocks[q]);
            let Some(term) = ssa.block(qb).last_op() else { continue };
            let Some(h) = self.branches.get(ssa.op(term).data().name()) else { continue };
            let slots: Vec<usize> = ssa.op(term).successors().iter().enumerate().filter(|&(_, &x)| x == ub).map(|(i, _)| i).collect();
            for i in slots {
                let mut ins = h.operands(ssa, term, i).unwrap_or_default();
                ins.push(v);
                h.set_operands(ssa, term, i, ins);
            }
        }
        value
    }

    /// 到达块 `u` 入口的值：只有一个前驱就往上走，直到碰到定义、已知的块、函数入口或汇合块。汇合块在这里加块参数
    /// （先登记，环上不重复加），它的各条入边放进 `edges`
    fn reaching(&mut self, ssa: &mut SsaCfg<'_>, mut u: usize, edges: &mut Vec<(usize, usize)>) -> ValueId {
        let cfg = self.cfg;
        let mut passed = Vec::new();
        let v = loop {
            if let Some(&v) = self.memo.get(&u) {
                break v;
            }
            match cfg.preds[u].as_slice() {
                [] => break self.poison(ssa),
                &[q] => {
                    passed.push(u);
                    // 走过的块比函数里的还多：在一个从入口走不到的环里绕圈，给哪个值都行
                    if let Some(v) = self.defined(q).or_else(|| (passed.len() > cfg.blocks.len()).then_some(self.x)) {
                        break v;
                    }
                    u = q;
                }
                preds => {
                    let ty = ssa.value(self.x).ty_id();
                    let a = ssa.block_mut(cfg.blocks[u]).add_arg(ty, None);
                    self.memo.insert(u, a);
                    edges.extend(preds.iter().rev().map(|&q| (u, q)));
                    break a;
                }
            }
        };
        self.memo.extend(passed.into_iter().map(|u| (u, v)));
        v
    }

    /// 走到函数入口还没碰到 B / 复制块：这条路上两个定义都到不了（原来的用处由 B 支配，这条路走不到用处），
    /// 给 poison。原来返回 B 里的原值：B 被穿成不可达后，入口进循环头那条边上传的是它，可达块用着不可达块的
    /// 块参数（regex-syntax StrSearcher::next_match debug 构建，erase_unreachable_blocks 报错）
    fn poison(&mut self, ssa: &mut SsaCfg<'_>) -> ValueId {
        if let Some(p) = self.poison {
            return p;
        }
        let ty = ssa.value(self.x).ty_id();
        let entry = self.cfg.blocks[0];
        let p = Build::new(ssa, self.cx.dialects()).value(&llvm::PoisonOp { res: ty, ..Default::default() }, At::Start(entry));
        self.poison = Some(p);
        p
    }
}

#[cfg(test)]
mod tests {
    use mlircontext::Context;
    use mlirformat::dialects::{builtin, llvm};
    use mlirformat::Dialects;

    use super::*;
    use crate::PassManager;

    fn run(src: &str) -> String {
        let mut ds = Dialects::new();
        ds.add(builtin::BuiltinDialect::all());
        ds.add(llvm::LlvmDialect::all());
        let mut ctx = Context::new();
        ds.declare_traits(&mut ctx);
        let mut ssa = ds.parse(&ctx, src, &crate::test_exec()).unwrap();
        PassManager::new().add(JumpThreading::new()).run(PassCx::new(&ctx, &ds), &mut ssa, &crate::test_exec()).unwrap();
        ds.print(&ctx, &ssa, false, &crate::test_exec())
    }

    /// 用处离定义很远（中间几百上千个块）：穿过去之后照样在 Ok 的后继加块参数接载荷，用处不再指着合流块自己的参数
    #[test]
    fn use_far_below_the_threaded_block() {
        for n in [3, 600, 20_000] {
            let chain: alloc::string::String = (0..n).map(|i| alloc::format!("  llvm.br ^c{i}\n^c{i}:\n")).collect();
            let src = alloc::format!(
                r#"llvm.func @use(i32)
llvm.func @err()
llvm.func @f(%c: i1, %x: i32, %d: i32, %y: i32) {{
  %z = llvm.mlir.constant(0 : i32) : i32
  llvm.cond_br %c, ^bb1, ^bb2
^bb1:
  llvm.br ^bb3(%z, %x : i32, i32)
^bb2:
  llvm.br ^bb3(%d, %y : i32, i32)
^bb3(%k: i32, %v: i32):
  %ok = llvm.icmp "eq" %k, %z : i32
  llvm.cond_br %ok, ^bb4, ^bb5
^bb4:
{chain}  llvm.call @use(%v) : (i32) -> ()
  llvm.return
^bb5:
  llvm.call @err() : () -> ()
  llvm.return
}}
"#
            );
            let mut ds = Dialects::new();
            ds.add(builtin::BuiltinDialect::all());
            ds.add(llvm::LlvmDialect::all());
            let mut ctx = Context::new();
            ds.declare_traits(&mut ctx);
            let mut ssa = ds.parse(&ctx, &src, &crate::test_exec()).unwrap();
            let pass = || PassManager::new().add(JumpThreading::new()).run(PassCx::new(&ctx, &ds), &mut ssa, &crate::one_thread()).unwrap();
            std::thread::scope(|s| std::thread::Builder::new().stack_size(256 << 10).spawn_scoped(s, pass).unwrap().join().unwrap());
            let f = ssa.block(ssa.top()).ops().last().unwrap();
            let blocks = ssa.region(ssa.op(f).regions()[0]).blocks().to_vec();
            let call = blocks.iter().flat_map(|&b| ssa.block(b).ops()).find(|&o| ssa.op(o).is::<llvm::CallOp>() && ssa.op(o).operands().len() == 1).unwrap();
            let arg = ssa.op(call).operand(0);
            let mlirformat::Def::Arg(at, _) = ssa.value(arg).def() else { panic!("{n}：载荷不是块参数") };
            // 接载荷的块：有两条入边，终结符是无条件跳转（合流块 ^bb3 的是条件跳转）
            assert!(ssa.block(at).preds().len() == 2 && ssa.op(ssa.block(at).last_op().unwrap()).successors().len() == 1, "{n}：用处仍指着合流块的参数");
        }
    }

    /// Result 式的合流：一支传常量判别值 0（Ok），合流后按判别值判；那一支直接走到 Ok 的后继，载荷由后继的新块参数接
    #[test]
    fn threads_constant_discriminant() {
        let got = run(r#"llvm.func @use(i32)
llvm.func @err()
llvm.func @f(%c: i1, %x: i32, %d: i32) {
  %z = llvm.mlir.constant(0 : i32) : i32
  llvm.cond_br %c, ^bb1, ^bb2
^bb1:
  llvm.br ^bb3(%z, %x : i32, i32)
^bb2:
  llvm.br ^bb3(%d, %x : i32, i32)
^bb3(%k: i32, %v: i32):
  %ok = llvm.icmp "eq" %k, %z : i32
  llvm.cond_br %ok, ^bb4, ^bb5
^bb4:
  llvm.call @use(%v) : (i32) -> ()
  llvm.return
^bb5:
  llvm.call @err() : () -> ()
  llvm.return
}
"#);
        // ^bb1 不再进合流块：它的复制直接跳 Ok 的后继，后继多一个块参数接载荷
        assert_eq!(got.matches("llvm.icmp \"eq\"").count(), 2, "合流块复制了一份：{got}");
        assert!(got.contains("llvm.call @use(%"), "{got}");
        assert!(!got.contains("llvm.call @use(%arg1)"), "载荷改由块参数接：{got}");
    }
}
