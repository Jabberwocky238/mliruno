//! `LoopHoist`：把循环里不变的纯运算提到循环前（LLVM `LICM` 的提升部分；mliruno 专有，`llvm-licm`；上游的
//! `loop-invariant-code-motion` 只管带 region 的循环 op）。
//!
//! - 循环见 `loops.rs`；从循环外进头的唯一前驱只跳头时就是前置块，否则在它和头之间插一个前置块（参数同头，原样转交）。
//! - 能提的：操作数都在循环外定义（或已提出去）、不读写内存、不会出错的 op——整数 / 浮点运算、比较、`select`、类型转换、
//!   `getelementptr`、`extractvalue` / `insertvalue`、常量类；整数除法 / 取余只在除数是非零常量（`sdiv` / `srem` 还不能是 -1）时提。
//!   提出去的 op 多算一次也没有副作用（结果至多是 poison，不用就无妨），所以不要求循环一定执行。
//! - 里层循环先提（提到里层前置块，它在外层循环里，外层再接着提）。

use alloc::vec::Vec;

use mlircontext::{OpId, RegionId, Traits};
use mlirformat::dialects::llvm;
use mlirformat::{At, Exec, SsaCfg};

use super::super::super::conversions::Build;
use super::instcombine::{cint, mask, width};
use super::loops::{block_in, loops, Cfg, Loop};
use crate::passes::manager::{isolated_children, run_each};
use crate::{Pass, PassCx, PassError};

/// 循环不变量外提
#[derive(Default)]
pub struct LoopHoist;

impl LoopHoist {
    pub fn new() -> Self {
        Self
    }
}

impl Pass for LoopHoist {
    fn name(&self) -> &str {
        "llvm-licm"
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, op: OpId, exec: &dyn Exec) -> Result<(), PassError> {
        let ctx = cx.ctx();
        if !ctx.has_trait(ssa.op(op).data(), Traits::IS_ISOLATED_FROM_ABOVE) || ssa.op(op).is::<mlirformat::dialects::builtin::ModuleOp>() {
            let children = isolated_children(ctx, ssa, op);
            return run_each(self, cx, ssa, children, exec);
        }
        for r in ssa.op(op).regions().to_vec() {
            // 先给缺前置块的循环插前置块（改了结构就重算）
            for _ in 0..256 {
                let Some(cfg) = Cfg::new(ssa, r) else { break };
                if !loops(&cfg).iter().any(|l| ensure_preheader(cx, ssa, &cfg, l)) {
                    break;
                }
            }
            let Some(cfg) = Cfg::new(ssa, r) else { continue };
            for l in loops(&cfg) {
                hoist(ssa, r, &cfg, &l);
            }
        }
        Ok(())
    }
}

/// 循环的前置块：从循环外进头的唯一前驱，且只跳头
fn preheader(ssa: &SsaCfg<'_>, cfg: &Cfg, l: &Loop) -> Option<usize> {
    let p = l.entering(cfg)?;
    let t = ssa.block(cfg.blocks[p]).last_op()?;
    ssa.op(t).get::<llvm::BrOp>().filter(|b| b.dest == cfg.blocks[l.header]).map(|_| p)
}

/// 缺前置块（唯一外前驱还跳别处）时插一个；插了返回真
fn ensure_preheader(cx: PassCx<'_>, ssa: &mut SsaCfg<'_>, cfg: &Cfg, l: &Loop) -> bool {
    if preheader(ssa, cfg, l).is_some() {
        return false;
    }
    let Some(p) = l.entering(cfg) else { return false };
    let (pb, hb) = (cfg.blocks[p], cfg.blocks[l.header]);
    let Some(t) = ssa.block(pb).last_op() else { return false };
    let slots: Vec<usize> = ssa.op(t).successors().iter().enumerate().filter(|&(_, &s)| s == hb).map(|(i, _)| i).collect();
    if slots.len() != 1 {
        return false;
    }
    let Some(r) = ssa.block(hb).parent() else { return false };
    let at = ssa.region(r).blocks().iter().position(|&b| b == hb).unwrap_or(0);
    let nb = ssa.region_mut(r).insert_block(at);
    let tys: Vec<_> = ssa.block(hb).args().iter().map(|&a| ssa.value(a).ty().clone()).collect();
    let args: Vec<_> = tys.into_iter().map(|ty| ssa.block_mut(nb).add_arg(ty, None)).collect();
    Build::new(ssa, cx.dialects()).op(&llvm::BrOp { dest: hb, dest_operands: args, ..Default::default() }, At::End(nb));
    ssa.op_mut(t).set_successor(slots[0], nb);
    true
}

/// `o` 能提：纯、不会出错
fn hoistable(ssa: &SsaCfg<'_>, o: OpId) -> bool {
    let op = ssa.op(o);
    if !op.regions().is_empty() || op.results().len() != 1 {
        return false;
    }
    let pure = op.is::<llvm::AddOp>()
        || op.is::<llvm::SubOp>()
        || op.is::<llvm::MulOp>()
        || op.is::<llvm::AndOp>()
        || op.is::<llvm::OrOp>()
        || op.is::<llvm::XOrOp>()
        || op.is::<llvm::ShlOp>()
        || op.is::<llvm::LShrOp>()
        || op.is::<llvm::AShrOp>()
        || op.is::<llvm::ICmpOp>()
        || op.is::<llvm::FCmpOp>()
        || op.is::<llvm::SelectOp>()
        || op.is::<llvm::ZExtOp>()
        || op.is::<llvm::SExtOp>()
        || op.is::<llvm::TruncOp>()
        || op.is::<llvm::GEPOp>()
        || op.is::<llvm::PtrToIntOp>()
        || op.is::<llvm::IntToPtrOp>()
        || op.is::<llvm::BitcastOp>()
        || op.is::<llvm::ExtractValueOp>()
        || op.is::<llvm::InsertValueOp>()
        || op.is::<llvm::FAddOp>()
        || op.is::<llvm::FSubOp>()
        || op.is::<llvm::FMulOp>()
        || op.is::<llvm::FDivOp>()
        || op.is::<llvm::FNegOp>()
        || op.is::<llvm::FPExtOp>()
        || op.is::<llvm::FPTruncOp>()
        || op.is::<llvm::SIToFPOp>()
        || op.is::<llvm::UIToFPOp>()
        || op.is::<llvm::ConstantOp>()
        || op.is::<llvm::AddressOfOp>()
        || op.is::<llvm::ZeroOp>()
        || op.is::<llvm::UndefOp>()
        || op.is::<llvm::PoisonOp>();
    if pure {
        return true;
    }
    // 除法 / 取余：除数是非零常量（有符号的还不能是 -1）
    let divisor = |rhs, signed: bool| {
        let Some(w) = width(ssa.value(rhs).ty()) else { return false };
        cint(ssa, rhs).is_some_and(|c| c != 0 && !(signed && c == mask(u64::MAX, w)))
    };
    if let Some(d) = op.get::<llvm::UDivOp>() {
        divisor(d.rhs, false)
    } else if let Some(d) = op.get::<llvm::URemOp>() {
        divisor(d.rhs, false)
    } else if let Some(d) = op.get::<llvm::SDivOp>() {
        divisor(d.rhs, true)
    } else if let Some(d) = op.get::<llvm::SRemOp>() {
        divisor(d.rhs, true)
    } else {
        false
    }
}

/// 把循环 `l` 里能提的 op 提到前置块末尾（终结符前）；提了返回真
fn hoist(ssa: &mut SsaCfg<'_>, r: RegionId, cfg: &Cfg, l: &Loop) -> bool {
    let Some(p) = preheader(ssa, cfg, l) else { return false };
    let Some(term) = ssa.block(cfg.blocks[p]).last_op() else { return false };
    let mut moved = false;
    // 按支配树先序走：定义先于使用，提出去的 op 的结果接着算作循环外
    for b in cfg.dom_order(&l.body) {
        let ops: Vec<OpId> = ssa.block(cfg.blocks[b]).ops().collect();
        for o in ops {
            if !hoistable(ssa, o) {
                continue;
            }
            let invariant = ssa.op(o).operands().iter().all(|&v| {
                let def = match ssa.value(v).defining_op() {
                    Some(d) => block_in(ssa, d, r),
                    None => match ssa.value(v).def() {
                        mlirformat::Def::Arg(b, _) => Some(b),
                        _ => None,
                    },
                };
                def.and_then(|d| cfg.index(d)).is_some_and(|d| !l.contains(d))
            });
            if invariant {
                ssa.op_mut(o).move_to(At::Before(term));
                moved = true;
            }
        }
    }
    moved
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
        PassManager::new().add(LoopHoist::new()).run(PassCx::new(&ctx, &ds), &mut ssa, &crate::test_exec()).unwrap();
        ds.print(&ctx, &ssa, false, &crate::test_exec())
    }

    /// 不变的乘法、按常量除提到前置块；依赖归纳变量的、按变量除的、读内存的留下
    #[test]
    fn hoist_invariants() {
        let src = r#"llvm.func @f(%a: i64, %b: i64, %p: !llvm.ptr) -> i64 {
  %c0 = llvm.mlir.constant(0 : i64) : i64
  %c1 = llvm.mlir.constant(1 : i64) : i64
  %c7 = llvm.mlir.constant(7 : i64) : i64
  llvm.br ^bb1(%c0, %c0 : i64, i64)
^bb1(%i: i64, %s: i64):
  %m = llvm.mul %a, %b : i64
  %d = llvm.udiv %m, %c7 : i64
  %q = llvm.udiv %a, %b : i64
  %v = llvm.load %p : !llvm.ptr -> i64
  %t = llvm.add %i, %d : i64
  %u = llvm.add %t, %q : i64
  %w = llvm.add %u, %v : i64
  %s2 = llvm.add %s, %w : i64
  %n = llvm.add %i, %c1 : i64
  %c = llvm.icmp "ult" %n, %a : i64
  llvm.cond_br %c, ^bb1(%n, %s2 : i64, i64), ^bb2
^bb2:
  llvm.return %s2 : i64
}
"#;
        let want = r#"llvm.func @f(%arg0: i64, %arg1: i64, %arg2: !llvm.ptr) -> i64 {
  %0 = llvm.mlir.constant(0 : i64) : i64
  %1 = llvm.mlir.constant(1 : i64) : i64
  %2 = llvm.mlir.constant(7 : i64) : i64
  %3 = llvm.mul %arg0, %arg1 : i64
  %4 = llvm.udiv %3, %2 : i64
  llvm.br ^bb1(%0, %0 : i64, i64)
^bb1(%5: i64, %6: i64):  // 2 preds: ^bb0, ^bb1
  %7 = llvm.udiv %arg0, %arg1 : i64
  %8 = llvm.load %arg2 : !llvm.ptr -> i64
  %9 = llvm.add %5, %4 : i64
  %10 = llvm.add %9, %7 : i64
  %11 = llvm.add %10, %8 : i64
  %12 = llvm.add %6, %11 : i64
  %13 = llvm.add %5, %1 : i64
  %14 = llvm.icmp "ult" %13, %arg0 : i64
  llvm.cond_br %14, ^bb1(%13, %12 : i64, i64), ^bb2
^bb2:  // pred: ^bb1
  llvm.return %12 : i64
}
"#;
        let got = run(src);
        assert_eq!(got, want, "{got}");
    }
}
