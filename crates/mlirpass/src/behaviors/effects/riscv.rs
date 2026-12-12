//! riscv 方言的副作用：CSR 读写算易变状态（计数器每次读都不同；其余 CSR 也可能被别处改写）。

use alloc::vec::Vec;

use mlircontext::OpId;
use mlirformat::SsaCfg;
use mlirformat::dialects::riscv;

use super::{Effect, Effects};

/// `csrrs rd, csr, rs1`：rs1 为 `zero` 时只读 CSR（`rdcycle` / `rdtime` / `rdinstret` / `csrr` 等），否则还置位写 CSR
impl<'a> Effects<'a> for riscv::Csrrs {
    fn effects(&self, ssa: &SsaCfg<'a>, _op: OpId, out: &mut Vec<Effect>) {
        out.push(Effect::volatile_read());
        if riscv::Gpr::try_from(ssa.value(self.rs1).ty()).ok() != Some(riscv::Gpr::ZERO) || self.frm {
            out.push(Effect::volatile_write());
        }
    }
}

/// RV32 的 `csrrs`（另认 `cycleh` 等 RV32 独有的 CSR）：同上
impl<'a> Effects<'a> for riscv::CsrrsRv32 {
    fn effects(&self, ssa: &SsaCfg<'a>, _op: OpId, out: &mut Vec<Effect>) {
        out.push(Effect::volatile_read());
        if riscv::Gpr::try_from(ssa.value(self.rs1).ty()).ok() != Some(riscv::Gpr::ZERO) || self.frm {
            out.push(Effect::volatile_write());
        }
    }
}

#[cfg(test)]
mod tests {
    use mlircontext::Context;
    use mlirformat::dialects::func::FuncDialect;
    use mlirformat::{dialect, Dialects};

    use crate::{CommonSubexpressionElimination, PassCx, PassManager};

    /// 两次读 `cycle` 不合并；结果没人用的读删掉
    #[test]
    fn counter_reads() {
        let mut ds = Dialects::new();
        ds.add(dialect!(Builtin));
        ds.add(mlirformat::dialects::riscv::Riscv::<mlirformat::dialects::riscv::Rv64>::default());
        ds.add(FuncDialect::all());
        let mut ctx = Context::new();
        ds.declare_traits(&mut ctx);
        let src = r#"func.func @f(%z: !riscv.x<0>) -> (!riscv.x<10>, !riscv.x<11>) {
  %a = riscv.csrrs %z [csr = 3072] : !riscv.x<0> -> !riscv.x<10>
  %u = riscv.csrrs %z [csr = 3072] : !riscv.x<0> -> !riscv.x<12>
  %b = riscv.csrrs %z [csr = 3072] : !riscv.x<0> -> !riscv.x<11>
  func.return %a, %b : !riscv.x<10>, !riscv.x<11>
}
"#;
        let mut ssa = ds.parse(&ctx, src, &crate::test_exec()).unwrap();
        PassManager::new().add(CommonSubexpressionElimination::new()).run(PassCx::new(&ctx, &ds), &mut ssa, &crate::test_exec()).unwrap();
        let got = ds.print(&ctx, &ssa, false, &crate::test_exec());
        assert_eq!(got.matches("riscv.csrrs").count(), 2, "{got}");
        assert!(!got.contains("x<12>"), "{got}");
    }
}
