//! `RangeCheckSplit`（`llvm-range-check-split`）：循环里按归纳变量做的越界检查（侧出口）在一段迭代里一定成立时，
//! 把循环分成两段：前一段（复制出来的主循环）只跑那段迭代、不做检查，后一段是原循环，接着从主循环停下的地方跑，
//! 检查与 panic 照旧（LLVM `InductiveRangeCheckElimination` 的简化；LLVM 默认流水线里由 IndVarSimplify / LoopPredication
//! 一类变换消掉 `for i in 0..len - 3 { d[i] * d[i + 3] }` 的边界检查，之后才能向量化）。
//!
//! - 循环：入口块以只跳循环头的 `llvm.br` 结束；头以 `llvm.cond_br (icmp ..)` 结束，在循环里的条件是 `iv <u n`
//!   （或 `n >u iv`），`iv` 是头的块参数，`n` 在循环外定义；
//! - 侧出口：循环里别的块以 `llvm.cond_br` 结束、一边出循环，留在循环里的条件是 `x <u m`（或 `m >u x`；或取反的
//!   `x >=u m` / `m <=u x` 走出循环那边），`x` 是 `iv` 或 `iv + k`（`k` 非负常量），`m` 在循环外定义；
//!   循环的出口只能是头的出口与这些侧出口；
//! - 主循环跑到 `end = umin(n, m₁ ⊖ k₁, m₂ ⊖ k₂, ..)`（`a ⊖ k` = `a ≥ k ? a - k : 0`）：主循环里 `iv < end`，于是每个
//!   `iv + k < m`、不回绕，检查都成立，换成直接跳；主循环的头不满足条件时带着当前的块参数跳到原循环头。
//!   只改变跑哪一份代码，每圈做的事与原循环一样，所以与原循环逐圈等价（panic 时的下标也一样）。
//! - 循环（含头）至多 [`MAX_OPS`] 个 op；每个循环只分一次（原循环之后的入口块以 `cond_br` 结束，不再满足条件）。

use alloc::vec::Vec;

use functable::MultiThreadExecutor;
use mlircontext::{BlockId, OpId, RegionId, Traits, Ty, TypeData, ValueId};
use mlirformat::ApInt;
use mlirformat::ConstQuery;
use mlirformat::dialects::llvm::{self, ICmpPredicate};
use mlircontext::{At, Def, Mapping, StaticSingleAssignment};

use crate::passes::conversions::Build;

use crate::analysis::{loops, Cfg, Loop};
use crate::passes::manager::{isolated_children, run_each};
use crate::{Pass, PassCx, PassError};

/// 循环（含头）的 op 数上限
const MAX_OPS: usize = 200;

/// 循环按越界检查分成不检查的主循环与原循环
#[derive(Default)]
pub struct RangeCheckSplit;

impl RangeCheckSplit {
    pub fn new() -> Self {
        Self
    }
}

impl Pass for RangeCheckSplit {
    fn name(&self) -> &str {
        "llvm-range-check-split"
    }

    fn per_function(&self) -> bool {
        true
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, op: OpId, exec: &MultiThreadExecutor) -> Result<(), PassError> {
        let ctx = cx.ctx();
        if !ctx.has_trait(ssa.op(op).data(), Traits::IS_ISOLATED_FROM_ABOVE) || ssa.op(op).is::<mlirformat::dialects::builtin::ModuleOp>() {
            let children = isolated_children(ctx, ssa, op);
            return run_each(self, cx, ssa, children, exec);
        }
        for r in ssa.op(op).regions().to_vec() {
            for _ in 0..64 {
                if !split_one(cx, ssa, r) {
                    break;
                }
            }
        }
        Ok(())
    }
}

/// 一个侧出口：（终结符, 留在循环里的后继序号, 界 m, 偏移 k）
struct Check {
    term: OpId,
    stay: usize,
    m: ValueId,
    k: u64,
}

/// `v` 在循环 `l` 外定义
fn outside(ssa: &StaticSingleAssignment<'_>, cfg: &Cfg, l: &Loop, v: ValueId) -> bool {
    let b = match ssa.value(v).def() {
        Def::Arg(b, _) => b,
        Def::Result(o, _) => match ssa.op(o).parent_block() {
            Some(b) => b,
            None => return false,
        },
        _ => return false,
    };
    cfg.index(b).is_some_and(|i| !l.contains(i))
}

/// `cond_br` 的条件留在循环里时是 `x <u m`：（x, m）。`stay_true` 是留在循环里的那边是不是真分支
fn below(ssa: &StaticSingleAssignment<'_>, cond: ValueId, stay_true: bool) -> Option<(ValueId, ValueId)> {
    use ICmpPredicate as P;
    let c = ssa.value(cond).defining::<llvm::ICmpOp>()?;
    match (c.predicate, stay_true) {
        (P::Ult, true) | (P::Uge, false) => Some((c.lhs, c.rhs)),
        (P::Ugt, true) | (P::Ule, false) => Some((c.rhs, c.lhs)),
        _ => None,
    }
}

/// `x` 是 `iv` 或 `iv + k`（k 非负常量）：k
fn offset_of(ssa: &StaticSingleAssignment<'_>, x: ValueId, iv: ValueId) -> Option<u64> {
    if x == iv {
        return Some(0);
    }
    let a = ssa.value(x).defining::<llvm::AddOp>()?;
    let k = if a.lhs == iv { ssa.const_u64(a.rhs)? } else if a.rhs == iv { ssa.const_u64(a.lhs)? } else { return None };
    // 当有符号数是负的就不认（那是减法）
    (k as i64 >= 0).then_some(k)
}

/// 在 region `r` 里分一个循环；分了返回真
fn split_one(cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, r: RegionId) -> bool {
    let Some(cfg) = Cfg::new(ssa, r) else { return false };
    for l in loops(&cfg) {
        if try_split(cx, ssa, r, &cfg, &l) {
            return true;
        }
    }
    false
}

fn try_split(cx: PassCx<'_>, ssa: &mut StaticSingleAssignment<'_>, r: RegionId, cfg: &Cfg, l: &Loop) -> bool {
    let Some(entering) = l.entering(cfg) else { return false };
    let (hb, pb) = (cfg.blocks[l.header], cfg.blocks[entering]);
    let Some(pt) = ssa.block(pb).last_op() else { return false };
    if ssa.op(pt).get::<llvm::BrOp>().is_none_or(|b| b.dest != hb) {
        return false;
    }
    // 头：iv <u n
    let Some(ht) = ssa.block(hb).last_op() else { return false };
    let Some(hc) = ssa.op(ht).get::<llvm::CondBrOp>() else { return false };
    let in_loop = |b: BlockId| cfg.index(b).is_some_and(|i| l.contains(i));
    let stay_true = match (in_loop(hc.true_dest), in_loop(hc.false_dest)) {
        (true, false) => true,
        (false, true) => false,
        _ => return false,
    };
    let Some((iv, n)) = below(ssa, hc.condition, stay_true) else { return false };
    let args = ssa.block(hb).args().to_vec();
    if !args.contains(&iv) || !outside(ssa, cfg, l, n) {
        return false;
    }
    let Some(w) = ssa.value(iv).ty().scalar_int_width() else { return false };
    // 大小，以及各侧出口
    let mut size = 0usize;
    let mut checks: Vec<Check> = Vec::new();
    for &bi in &l.body {
        let b = cfg.blocks[bi];
        for o in ssa.block(b).ops() {
            size += ssa.op(o).preorder().count();
        }
        if b == hb {
            continue;
        }
        let Some(t) = ssa.block(b).last_op() else { return false };
        let succs = ssa.op(t).successors().to_vec();
        if succs.iter().all(|&s| in_loop(s)) {
            continue;
        }
        let Some(cb) = ssa.op(t).get::<llvm::CondBrOp>() else { return false };
        let stay = match (in_loop(cb.true_dest), in_loop(cb.false_dest)) {
            (true, false) => 0,
            (false, true) => 1,
            _ => return false,
        };
        let Some((x, m)) = below(ssa, cb.condition, stay == 0) else { return false };
        if !outside(ssa, cfg, l, m) || ssa.value(m).ty() != ssa.value(iv).ty() {
            return false;
        }
        let Some(k) = offset_of(ssa, x, iv) else { return false };
        checks.push(Check { term: t, stay, m, k });
    }
    if checks.is_empty() || size > MAX_OPS {
        return false;
    }
    let ty: Ty = IntoStatic::into_static(ssa.value(iv).ty().clone());
    // 入口处算主循环的上界
    let at = At::Before(pt);
    let mut b = Build::new(ssa, cx.dialects());
    let h_res = b.ssa.cfg().interners().legacy_ty(&ty);
    let k_of = |b: &mut Build<'_, '_>, v: u64| b.value(&llvm::ConstantOp { value: Attribute::of_int((v as i64) as i128, ty.clone()), res: h_res, ..Default::default() }, at);
    let umin = |b: &mut Build<'_, '_>, x: ValueId, y: ValueId| {
        let h_res = mlircontext::Ty::I1;
        let lt = b.value(&llvm::ICmpOp { lhs: x, rhs: y, predicate: ICmpPredicate::Ult, res: h_res, ..Default::default() }, at);
        b.value(&llvm::SelectOp { condition: lt, true_value: x, false_value: y, res: b.ssa.cfg().interners().legacy_ty(&ty), ..Default::default() }, at)
    };
    let mut end = n;
    for c in &checks {
        let lim = if c.k == 0 {
            c.m
        } else {
            if c.k > ApInt::low_bits(u64::MAX, w) {
                return false;
            }
            let kc = k_of(&mut b, c.k);
            let h_res = mlircontext::Ty::I1;
            let ge = b.value(&llvm::ICmpOp { lhs: c.m, rhs: kc, predicate: ICmpPredicate::Uge, res: h_res, ..Default::default() }, at);
            let h_res = b.ssa.cfg().interners().legacy_ty(&ty);
            let sub = b.value(&llvm::SubOp { lhs: c.m, rhs: kc, res: h_res, ..Default::default() }, at);
            let z = k_of(&mut b, 0);
            b.value(&llvm::SelectOp { condition: ge, true_value: sub, false_value: z, res: b.ssa.cfg().interners().legacy_ty(&ty), ..Default::default() }, at)
        };
        end = umin(&mut b, end, lim);
    }
    let ssa = b.ssa;
    // 复制循环
    let mut map = Mapping::new();
    // 按支配顺序复制：用到的值先在定义它的块里复制、进了映射（回边上传的 iv + 1 在前面的块里算）
    let blocks: Vec<BlockId> = cfg.dom_order(&l.body).into_iter().map(|bi| cfg.blocks[bi]).collect();
    for &blk in &blocks {
        let nb = ssa.region_mut(r).add_block();
        map.map_block(blk, nb);
        for v in ssa.block(blk).args().to_vec() {
            let t = ssa.value(v).ty();
            let nv = ssa.block_mut(nb).add_arg(t, None);
            map.map_value(v, nv);
        }
    }
    for &blk in &blocks {
        let nb = map.block(blk);
        for o in ssa.block(blk).ops().collect::<Vec<_>>() {
            let c = ssa.op_mut(o).clone_op(&mut map);
            ssa.op_mut(c).insert(At::End(nb));
        }
    }
    let dialects = cx.dialects();
    // 主循环的侧出口换成直接跳
    for c in &checks {
        let blk = ssa.op(c.term).parent_block().expect("终结符在块里");
        let nb = map.block(blk);
        let Some(nt) = ssa.block(nb).last_op() else { continue };
        let Some(cb) = ssa.op(nt).get::<llvm::CondBrOp>() else { continue };
        let (dest, ops) = if c.stay == 0 { (cb.true_dest, cb.true_dest_operands) } else { (cb.false_dest, cb.false_dest_operands) };
        Build::new(ssa, dialects).op(&llvm::BrOp { dest, dest_operands: ops, ..Default::default() }, At::Before(nt));
        ssa.op_mut(nt).erase();
    }
    // 主循环的头：iv' <u end 留下，否则带着当前的块参数到原循环头
    let nh = map.block(hb);
    let nht = ssa.block(nh).last_op().expect("头以 cond_br 结束");
    let ncb = ssa.op(nht).get::<llvm::CondBrOp>().expect("头以 cond_br 结束");
    let nargs = ssa.block(nh).args().to_vec();
    let niv = map.value(iv);
    let mut b = Build::new(ssa, dialects);
    let h_res = mlircontext::Ty::I1;
    let go = b.value(&llvm::ICmpOp { lhs: niv, rhs: end, predicate: ICmpPredicate::Ult, res: h_res, ..Default::default() }, At::Before(nht));
    let (stay_dest, stay_ops) = if stay_true { (ncb.true_dest, ncb.true_dest_operands.clone()) } else { (ncb.false_dest, ncb.false_dest_operands.clone()) };
    b.op(&llvm::CondBrOp { condition: go, true_dest: stay_dest, true_dest_operands: stay_ops, false_dest: hb, false_dest_operands: nargs, ..Default::default() }, At::Before(nht));
    let ssa = b.ssa;
    ssa.op_mut(nht).erase();
    // 入口改进主循环
    ssa.op_mut(pt).set_successor(0, nh);
    true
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
        PassManager::new().add(RangeCheckSplit::new()).run(PassCx::new(&ctx, &ds), &mut ssa, &crate::test_exec()).unwrap();
        // 复制出来的主循环要支配正确（回边上传的值是复制品，不是原循环里的）
        let top = ssa.block(ssa.cfg().top()).ops().next().expect("有顶层 op");
        crate::Verifier::new().verify(&ctx, &ssa, top).unwrap();
        PassManager::new().add(InstCombine::new()).run(PassCx::new(&ctx, &ds), &mut ssa, &crate::test_exec()).unwrap();
        ds.print(&ctx, &ssa, false, &crate::test_exec())
    }

    /// op_bounds：`for i in 0..n { s += d[i] * d[i + 3] }`，两次越界检查。主循环不检查，原循环照旧接在后面
    #[test]
    fn bounds_split() {
        let src = r#"llvm.func @panic(i64)
llvm.func @f(%d: !llvm.ptr, %len: i64, %n: i64) -> i64 {
  %c0 = llvm.mlir.constant(0 : i64) : i64
  %c1 = llvm.mlir.constant(1 : i64) : i64
  %c3 = llvm.mlir.constant(3 : i64) : i64
  llvm.br ^bb1(%c0, %c0 : i64, i64)
^bb1(%s: i64, %i: i64):
  %go = llvm.icmp "ugt" %n, %i : i64
  llvm.cond_br %go, ^bb2, ^bb6
^bb2:
  %ok0 = llvm.icmp "ugt" %len, %i : i64
  llvm.cond_br %ok0, ^bb3, ^bb4
^bb3:
  %p0 = llvm.getelementptr inbounds %d[%i] : (!llvm.ptr, i64) -> !llvm.ptr, i8
  %a = llvm.load %p0 : !llvm.ptr -> i8
  %i3 = llvm.add %i, %c3 : i64
  %ok3 = llvm.icmp "ugt" %len, %i3 : i64
  llvm.cond_br %ok3, ^bb5, ^bb4
^bb4:
  llvm.call @panic(%i) : (i64) -> ()
  llvm.unreachable
^bb5:
  %p3 = llvm.getelementptr inbounds %d[%i3] : (!llvm.ptr, i64) -> !llvm.ptr, i8
  %b = llvm.load %p3 : !llvm.ptr -> i8
  %za = llvm.zext %a : i8 to i64
  %zb = llvm.zext %b : i8 to i64
  %m = llvm.mul %za, %zb : i64
  %s1 = llvm.add %s, %m : i64
  %i1 = llvm.add %i, %c1 : i64
  llvm.br ^bb1(%s1, %i1 : i64, i64)
^bb6:
  llvm.return %s : i64
}
"#;
        let got = run(src);
        // 两份循环：主循环 2 次读、原循环 2 次读；panic 只在原循环里
        assert_eq!(got.matches("llvm.load").count(), 4, "{got}");
        assert_eq!(got.matches("llvm.call @panic").count(), 1, "{got}");
        assert!(got.matches("llvm.select").count() >= 2, "主循环上界 umin(n, len, len ⊖ 3)：{got}");
    }
}
