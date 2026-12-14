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
use super::super::super::conversions::Build;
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
                .filter(|a| a.lhs == p && super::instcombine::cint(ssa, a.rhs).is_some() && super::instcombine::width(ssa.value(q).ty()) == Some(64));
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
            let neg: Option<Vec<mlircontext::Str<'static>>> = values
                .iter()
                .map(|v| v.trim().parse::<i64>().ok().map(|k| mlircontext::Str::from(alloc::format!("{}", -k))))
                .collect();
            let Some(neg) = neg else { continue };
            // 负偏移：去掉 nuw，只留 inbounds
            let flags = g.no_wrap_flags.as_ref().and_then(|a| match a {
                mlircontext::Attribute::Int { lit, .. } => lit.trim().parse::<i64>().ok(),
                _ => None,
            });
            let no_wrap_flags = flags.map(|f| f & 3).filter(|&f| f != 0).map(|f| mlircontext::Attribute::Int { lit: mlircontext::Str::from(alloc::format!("{f}")), ty: Some(mlircontext::Type::int(32)) });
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
            let Some(c) = super::instcombine::cint(b.ssa, a.rhs) else { continue };
            let ty = mlircontext::IntoStatic::into_static(b.ssa.value(q).ty().clone());
            let nc = b.value(&llvm::ConstantOp { value: mlircontext::Attribute::Int { lit: mlircontext::Str::from(alloc::format!("{}", -(c as i64))), ty: Some(ty.clone()) }, res: ty.clone(), ..Default::default() }, at);
            b.value(&llvm::AddOp { lhs: q, rhs: nc, res: ty, ..Default::default() }, at)
        };
        if ssa.op(user).operands().get(i) == Some(&p) {
            ssa.op_mut(user).set_operand(i, prev);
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

    fn try_rotate(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'_>, r: RegionId, cfg: &Cfg, l: &Loop) -> bool {
        let [latch] = l.latches[..] else { return false };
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
            (None, Some(t)) => {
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
    /// 回边是循环体末尾的 cond_br（serde_json 的 SWAR：剩下 ≥ 8 字节就读一个字，找到转义字符就出、否则回头）：拆出回边块再转，
    /// 头里的判断复制到回边上
    /// 出口用归纳变量旧值 p：改成回边上传的新值 q = p + 8 再减 8（p 在 q 之后没人用）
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
