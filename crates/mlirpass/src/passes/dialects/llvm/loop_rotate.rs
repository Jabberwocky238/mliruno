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

use mlircontext::{BlockId, OpId, RegionId, Traits, ValueId};
use mlirformat::dialects::llvm;
use mlirformat::{At, Exec, Mapping, SsaCfg, Use};

use super::loops::{block_in, edge_operands, loops, Cfg, Loop};
use crate::passes::manager::{isolated_children, run_each};
use crate::{BranchTable, Pass, PassCx, PassError};

/// 循环转成先判断一次、回边上判断
pub struct LoopRotate {
    max_header: usize,
    branches: BranchTable,
}

impl Default for LoopRotate {
    fn default() -> Self {
        Self { max_header: 16, branches: BranchTable::upstream() }
    }
}

impl LoopRotate {
    /// 头里最多 16 个 op
    pub fn new() -> Self {
        Self::default()
    }

    /// 头里最多几个 op（复制两份）
    pub fn max_header(mut self, n: usize) -> Self {
        self.max_header = n;
        self
    }
}

impl Pass for LoopRotate {
    fn name(&self) -> &str {
        "llvm-loop-rotate"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, op: OpId, exec: &dyn Exec) -> Result<(), PassError> {
        let ctx = cx.ctx();
        if !ctx.has_trait(ssa.op(op).data(), Traits::IS_ISOLATED_FROM_ABOVE) || ssa.op(op).is::<mlirformat::dialects::builtin::ModuleOp>() {
            let children = isolated_children(ctx, ssa, op);
            return run_each(self, cx, ssa, children, exec);
        }
        for r in ssa.op(op).regions().to_vec() {
            for _ in 0..256 {
                if !self.rotate_one(ssa, r) {
                    break;
                }
            }
        }
        Ok(())
    }
}

/// 一个值改由哪个块的参数接
#[derive(Clone, Copy, PartialEq, Eq)]
enum Via {
    Body,
    Exit,
}

impl LoopRotate {
    fn rotate_one(&self, ssa: &mut SsaCfg<'_>, r: RegionId) -> bool {
        let Some(cfg) = Cfg::new(ssa, r) else { return false };
        for l in loops(&cfg) {
            if self.try_rotate(ssa, r, &cfg, &l) {
                return true;
            }
        }
        false
    }

    fn try_rotate(&self, ssa: &mut SsaCfg<'_>, r: RegionId, cfg: &Cfg, l: &Loop) -> bool {
        let [latch] = l.latches[..] else { return false };
        if latch == l.header {
            return false;
        }
        let Some(entering) = l.entering(cfg) else { return false };
        let (hb, lb, pb) = (cfg.blocks[l.header], cfg.blocks[latch], cfg.blocks[entering]);
        // P、L 都以只跳 H 的 llvm.br 结束
        let only_br_to = |b: BlockId| ssa.block(b).last_op().and_then(|t| ssa.op(t).get::<llvm::BrOp>()).filter(|br| br.dest == hb);
        let (Some(pbr), Some(lbr)) = (only_br_to(pb), only_br_to(lb)) else { return false };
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
        if body == exit || cfg.preds[bi] != [l.header] || cfg.preds[xi] != [l.header] {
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
        // 1. 改由 B / X 的参数接
        let mut extra: Vec<(Via, ValueId)> = Vec::new();
        for (v, ub_uses, ux_uses) in plan {
            for (w, uses) in [(Via::Body, ub_uses), (Via::Exit, ux_uses)] {
                if uses.is_empty() {
                    continue;
                }
                let ty = ssa.value(v).ty().clone();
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

    /// 头里判断的循环：入口的判断折掉，回边上判断；头里的值在循环体里改由块参数接（出口只有回边块一个前驱，
    /// 随后的 instcombine 把出口的块参数换成传来的值，见 simplify_cfg 的 single_pred_args）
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
