//! `RematerializeConstants`（`llvm-remat-constants`）：选指令前把便宜的常量（`llvm.mlir.constant` 整数 / 浮点、
//! `llvm.mlir.zero`、`llvm.mlir.addressof`）复制到每个用到它的块里，块内的使用改用本块的副本。
//!
//! LLVM 里常量不是指令，选指令（SelectionDAG）按块就地物化；这里的常量是 op，经 CSE / LICM 后多半集中在函数入口，
//! 活跃区间跨过整个函数，寄存器不够时溢出到栈上、在循环里反复读回。按块复制后每份只活在本块里。
//! 作为分支实参传给后继块参数的，算在分支所在的块。使用在不含常量所在块的循环里时，副本退到循环外（循环头的直接支配者），
//! 不在循环里每圈重算（相当于 LLVM 的 MachineLICM 把物化提出循环）。只用在本块的不动；复制后原来的没人用了就删掉。
//! 浮点常量池的读（[`pool_load`]）同样按块复制。

use alloc::vec::Vec;

use mlircontext::{IdMap, OpId, Traits};
use mlirformat::dialects::llvm;
use mlirformat::{At, Exec, Mapping, SsaCfg};

use super::loops::{loops, nest, Cfg};
use crate::passes::manager::{isolated_children, run_each};
use crate::{Pass, PassCx, PassError};

/// 便宜常量按块复制
#[derive(Default)]
pub struct RematerializeConstants;

impl RematerializeConstants {
    pub fn new() -> Self {
        Self
    }
}

/// 可以随处复制的常量 op
fn cheap(ssa: &SsaCfg<'_>, o: OpId) -> bool {
    let op = ssa.op(o);
    op.is::<llvm::ZeroOp>() || op.is::<llvm::AddressOfOp>() || op.get::<llvm::ConstantOp>().is_some_and(|c| matches!(c.value, mlircontext::Attribute::Int { .. } | mlircontext::Attribute::Float { .. } | mlircontext::Attribute::Bool(_))) || pool_load(ssa, o)
}

/// 读浮点常量池（`llvm-float-const-pool` 的 `load (gep @__fp_pool.*[常量])`）：池是只读常量，读可以随处复制
/// （同 LLVM 把常量池的读当可重新物化）。池在中端开头建，GVN / LICM 把各块的读合并、提到入口，
/// libm 的 rem_pio2 一进函数就读出全部 15 个常量；这里按块复制回用到它的块（基址的 adrp 仍留在原处）
fn pool_load(ssa: &SsaCfg<'_>, o: OpId) -> bool {
    let Some(l) = ssa.op(o).get::<llvm::LoadOp>() else { return false };
    if l.volatile_ || l.ordering.is_some() {
        return false;
    }
    let Some(g) = ssa.value(l.addr).defining::<llvm::GEPOp>().filter(|g| g.dynamic_indices.is_empty()) else { return false };
    let Some(a) = ssa.value(g.base).defining::<llvm::AddressOfOp>() else { return false };
    matches!(&a.global_name, mlircontext::Attribute::SymbolRef(p) if p.len() == 1 && p[0].starts_with("__fp_pool."))
}

impl Pass for RematerializeConstants {
    fn name(&self) -> &str {
        "llvm-remat-constants"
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
            let Some(cfg) = Cfg::new(ssa, r) else { continue };
            let lps = loops(&cfg);
            let (inner, parent) = nest(&cfg, &lps);
            // 含 `b` 不含 `home` 的最里层循环：沿嵌套树从 `b` 的最里层循环往外找
            let escape = |b: usize, home: usize| {
                let mut k = inner[b];
                while let Some(i) = k {
                    if !lps[i].contains(home) {
                        return Some(i);
                    }
                    k = parent[i];
                }
                None
            };
            let consts: Vec<OpId> = cfg.blocks.iter().flat_map(|&b| ssa.block(b).ops().collect::<Vec<_>>()).filter(|&o| cheap(ssa, o)).collect();
            for c in consts {
                let Some(home) = ssa.op(c).parent_block().and_then(|b| cfg.index(b)) else { continue };
                let res = ssa.op(c).result(0);
                // 每个使用放副本的块：使用所在的块，在不含 home 的循环里时退到循环头的直接支配者
                let mut by_block: IdMap<usize, Vec<(OpId, usize)>> = IdMap::default();
                for u in ssa.value(res).uses() {
                    let Some(mut b) = ssa.op(u.op).parent_block().and_then(|b| cfg.index(b)) else { continue };
                    if !cfg.reachable(b) {
                        continue;
                    }
                    while let Some(i) = escape(b, home) {
                        let Some(d) = cfg.idom(lps[i].header) else { break };
                        b = d;
                    }
                    if b != home {
                        by_block.entry(b).or_default().push((u.op, u.index as usize));
                    }
                }
                for (b, uses) in by_block {
                    let blk = cfg.blocks[b];
                    let copy = ssa.op_mut(c).clone_op(&mut Mapping::new());
                    let at = ssa.block(blk).first_op().map_or(At::End(blk), At::Before);
                    ssa.op_mut(copy).insert(at);
                    let nr = ssa.op(copy).result(0);
                    for (o, i) in uses {
                        ssa.op_mut(o).set_operand(i, nr);
                    }
                }
                if !ssa.value(res).has_uses() {
                    ssa.op_mut(c).erase();
                }
            }
        }
        Ok(())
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
        PassManager::new().add(RematerializeConstants::new()).run(PassCx::new(&ctx, &ds), &mut ssa, &crate::test_exec()).unwrap();
        ds.print(&ctx, &ssa, false, &crate::test_exec())
    }

    /// 入口的 7 只在出口块用：搬进出口块；循环体里用的 1 不进循环，退到循环前（入口）不动
    #[test]
    fn per_block_not_into_loops() {
        let src = r#"llvm.func @f(%n: i64) -> i64 {
  %c0 = llvm.mlir.constant(0 : i64) : i64
  %c1 = llvm.mlir.constant(1 : i64) : i64
  %c7 = llvm.mlir.constant(7 : i64) : i64
  llvm.br ^bb1(%c0 : i64)
^bb1(%i: i64):
  %go = llvm.icmp "ult" %i, %n : i64
  llvm.cond_br %go, ^bb2, ^bb3
^bb2:
  %next = llvm.add %i, %c1 : i64
  llvm.br ^bb1(%next : i64)
^bb3:
  %r = llvm.add %i, %c7 : i64
  llvm.return %r : i64
}
"#;
        let out = run(src);
        let exit = out.split("^bb3:").nth(1).unwrap();
        assert!(exit.contains("constant(7"), "{out}");
        let body = out.split("^bb2:").nth(1).unwrap().split("^bb3:").next().unwrap();
        assert!(!body.contains("constant"), "{out}");
        assert_eq!(out.matches("constant(1 ").count(), 1, "{out}");
    }

    /// 浮点常量池的读在入口（GVN / LICM 提上来的），两个分支各用一个：读复制进各自的分支，入口不再读
    #[test]
    fn pool_loads_per_block() {
        let src = r#"module {
  llvm.mlir.global private constant @__fp_pool.f(dense<[4614253070214989087, 4613303441197561744]> : tensor<2xi64>) : !llvm.array<2 x i64>
  llvm.func @f(%c: i1, %x: f64) -> f64 {
    %p = llvm.mlir.addressof @__fp_pool.f : !llvm.ptr
    %g0 = llvm.getelementptr %p[0] : (!llvm.ptr) -> !llvm.ptr, i8
    %a = llvm.load %g0 : !llvm.ptr -> f64
    %g1 = llvm.getelementptr %p[8] : (!llvm.ptr) -> !llvm.ptr, i8
    %b = llvm.load %g1 : !llvm.ptr -> f64
    llvm.cond_br %c, ^bb1, ^bb2
  ^bb1:
    %r1 = llvm.fmul %x, %a : f64
    llvm.return %r1 : f64
  ^bb2:
    %r2 = llvm.fadd %x, %b : f64
    llvm.return %r2 : f64
  }
}
"#;
        let got = run(src);
        let entry = &got[got.find("llvm.func @f").expect("函数")..got.find("^bb1:").expect("分支")];
        assert!(!entry.contains("llvm.load"), "入口不再读：{got}");
        assert_eq!(got.matches("llvm.load").count(), 2, "{got}");
    }
}
