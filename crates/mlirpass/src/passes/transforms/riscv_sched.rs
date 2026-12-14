//! `RiscvSched`（`riscv-sched`）：riscv 方言的指令调度，跑在选指令之后、寄存器分配之前（算法见 `sched.rs`）。
//!
//! 调度表照 LLVM 里 rustc 缺省 CPU `generic-rv64` 的调度模型 SpacemitX60（`RISCVSchedSpacemitX60.td`）：
//! 顺序双发射；整数运算 1 拍；`mulw` 3、`mul` / `mulh` 6；32 位除法 / 取余 12、64 位 20；读内存 4（模型里各种
//! `WriteLD*` / `WriteFLD*` 都是 4）；单精度加减乘 / 符号注入 / 最值 4、乘加 5、除 / 开方 15；双精度加减乘 / 符号注入 5、
//! 最值 4、乘加 6、除 / 开方 22；浮点比较 / 分类 / 转整数 / `fmv.x.w` 6，整数转浮点、浮点间转换与其余 `fmv` 4。
//! 原子、`lr` / `sc`、`fence`、`csr` 读写、`ebreak`、调用与跳转是屏障。

use mlirformat::dialects::riscv;
use mlirformat::{Exec, SsaCfg};
use mlircontext::{OpId, Type};
use regalloc2::RegClass;

use super::sched::{self, Model, Target};
use crate::{Pass, PassCx, PassError};

/// riscv 的指令调度
pub struct RiscvSched {
    model: Model,
}

impl Default for RiscvSched {
    fn default() -> Self {
        Self::new()
    }
}

impl RiscvSched {
    pub fn new() -> Self {
        Self { model: model() }
    }
}

impl Pass for RiscvSched {
    fn name(&self) -> &str {
        "riscv-sched"
    }

    fn per_function(&self) -> bool {
        true
    }

    fn run<'a>(&self, cx: PassCx<'_>, ssa: &mut SsaCfg<'a>, op: OpId, _exec: &dyn Exec) -> Result<(), PassError> {
        sched::run(cx, ssa, op, self).map_err(|e| PassError::new(self.name(), e))
    }
}

impl Target for RiscvSched {
    fn model(&self) -> &Model {
        &self.model
    }

    fn reg_of(&self, t: &Type<'_>) -> Option<(RegClass, Option<u8>)> {
        super::riscv_regalloc::reg_of(t)
    }
}

/// SpacemitX60 的调度表；可分配的整数寄存器约 26 个、浮点 32 个
fn model() -> Model {
    let mut m = Model::new(2, [16, 26]);
    // 整数
    m.pure::<riscv::Add>(1).pure::<riscv::Addi>(1).pure::<riscv::Addiw>(1).pure::<riscv::Addw>(1).pure::<riscv::Sub>(1).pure::<riscv::Subw>(1);
    m.pure::<riscv::And>(1).pure::<riscv::Andi>(1).pure::<riscv::Or>(1).pure::<riscv::Ori>(1).pure::<riscv::Xor>(1).pure::<riscv::Xori>(1);
    m.pure::<riscv::Lui>(1).pure::<riscv::Auipc>(1);
    m.pure::<riscv::Sll>(1).pure::<riscv::Slli>(1).pure::<riscv::SlliRv32>(1).pure::<riscv::Slliw>(1).pure::<riscv::Sllw>(1);
    m.pure::<riscv::Srl>(1).pure::<riscv::Srli>(1).pure::<riscv::SrliRv32>(1).pure::<riscv::Srliw>(1).pure::<riscv::Srlw>(1);
    m.pure::<riscv::Sra>(1).pure::<riscv::Srai>(1).pure::<riscv::SraiRv32>(1).pure::<riscv::Sraiw>(1).pure::<riscv::Sraw>(1);
    m.pure::<riscv::Slt>(1).pure::<riscv::Slti>(1).pure::<riscv::Sltiu>(1).pure::<riscv::Sltu>(1);
    m.pure::<riscv::Mulw>(3).pure::<riscv::Mul>(6).pure::<riscv::Mulh>(6).pure::<riscv::Mulhu>(6);
    m.pure::<riscv::Divw>(12).pure::<riscv::Divuw>(12).pure::<riscv::Remw>(12).pure::<riscv::Remuw>(12);
    m.pure::<riscv::Div>(20).pure::<riscv::Divu>(20).pure::<riscv::Rem>(20).pure::<riscv::Remu>(20);
    // 访存
    m.load::<riscv::Lb>(4).load::<riscv::Lbu>(4).load::<riscv::Lh>(4).load::<riscv::Lhu>(4).load::<riscv::Lw>(4).load::<riscv::Lwu>(4).load::<riscv::Ld>(4);
    m.load::<riscv::Flw>(4).load::<riscv::Fld>(4);
    m.store::<riscv::Sb>().store::<riscv::Sh>().store::<riscv::Sw>().store::<riscv::Sd>().store::<riscv::Fsw>().store::<riscv::Fsd>();
    // 单精度
    m.pure::<riscv::FaddS>(4).pure::<riscv::FsubS>(4).pure::<riscv::FmulS>(4).pure::<riscv::FmaddS>(5).pure::<riscv::FdivS>(15).pure::<riscv::FsqrtS>(15);
    m.pure::<riscv::FsgnjS>(4).pure::<riscv::FsgnjnS>(4).pure::<riscv::FsgnjxS>(4).pure::<riscv::FminS>(4).pure::<riscv::FmaxS>(4);
    m.pure::<riscv::FeqS>(6).pure::<riscv::FltS>(6).pure::<riscv::FleS>(6).pure::<riscv::FclassS>(6);
    // 双精度
    m.pure::<riscv::FaddD>(5).pure::<riscv::FsubD>(5).pure::<riscv::FmulD>(5).pure::<riscv::FmaddD>(6).pure::<riscv::FdivD>(22).pure::<riscv::FsqrtD>(22);
    m.pure::<riscv::FsgnjD>(5).pure::<riscv::FsgnjnD>(5).pure::<riscv::FsgnjxD>(5).pure::<riscv::FminD>(4).pure::<riscv::FmaxD>(4);
    m.pure::<riscv::FeqD>(6).pure::<riscv::FltD>(6).pure::<riscv::FleD>(6).pure::<riscv::FclassD>(6);
    // 转换与搬运
    m.pure::<riscv::FcvtWS>(6).pure::<riscv::FcvtWuS>(6).pure::<riscv::FcvtLS>(6).pure::<riscv::FcvtLuS>(6);
    m.pure::<riscv::FcvtWD>(6).pure::<riscv::FcvtWuD>(6).pure::<riscv::FcvtLD>(6).pure::<riscv::FcvtLuD>(6);
    m.pure::<riscv::FcvtSW>(4).pure::<riscv::FcvtSWu>(4).pure::<riscv::FcvtSL>(4).pure::<riscv::FcvtSLu>(4);
    m.pure::<riscv::FcvtDW>(4).pure::<riscv::FcvtDWu>(4).pure::<riscv::FcvtDL>(4).pure::<riscv::FcvtDLu>(4);
    m.pure::<riscv::FcvtSD>(4).pure::<riscv::FcvtDS>(4);
    m.pure::<riscv::FmvXW>(6).pure::<riscv::FmvWX>(4).pure::<riscv::FmvXD>(4).pure::<riscv::FmvDX>(4);
    // 屏障
    m.barrier::<riscv::AmoaddW>(12).barrier::<riscv::AmoaddD>(12).barrier::<riscv::AmoandW>(12).barrier::<riscv::AmoandD>(12);
    m.barrier::<riscv::AmoorW>(12).barrier::<riscv::AmoorD>(12).barrier::<riscv::AmoxorW>(12).barrier::<riscv::AmoxorD>(12);
    m.barrier::<riscv::AmoswapW>(12).barrier::<riscv::AmoswapD>(12);
    m.barrier::<riscv::AmomaxW>(12).barrier::<riscv::AmomaxD>(12).barrier::<riscv::AmomaxuW>(12).barrier::<riscv::AmomaxuD>(12);
    m.barrier::<riscv::AmominW>(12).barrier::<riscv::AmominD>(12).barrier::<riscv::AmominuW>(12).barrier::<riscv::AmominuD>(12);
    m.barrier::<riscv::LrW>(8).barrier::<riscv::LrD>(8).barrier::<riscv::ScW>(8).barrier::<riscv::ScD>(8);
    m.barrier::<riscv::Fence>(1).barrier::<riscv::Ebreak>(1).barrier::<riscv::Csrrs>(1).barrier::<riscv::CsrrsRv32>(1);
    m.barrier::<riscv::Call>(1).barrier::<riscv::Jalr>(1).barrier::<riscv::Jr>(1).barrier::<riscv::J>(1).barrier::<riscv::Bcond>(1).barrier::<riscv::Fallthrough>(1);
    m
}

#[cfg(test)]
mod tests {
    use alloc::string::String;

    use mlircontext::Context;
    use mlirformat::{dialect, Dialects};

    use super::*;
    use crate::PassManager;

    fn run(src: &str) -> Result<String, PassError> {
        let mut ds = Dialects::new();
        ds.add(dialect!(Builtin));
        ds.add(dialect!(Func));
        ds.add(dialect!(Riscv));
        let mut ctx = Context::new();
        ds.declare_traits(&mut ctx);
        let mut ssa = ds.parse(&ctx, src, &crate::test_exec()).unwrap();
        PassManager::new().add(RiscvSched::new()).run(PassCx::new(&ctx, &ds), &mut ssa, &crate::test_exec())?;
        Ok(ds.print(&ctx, &ssa, false, &crate::test_exec()))
    }

    /// 第二次读内存提到第一次读的使用之前，填进读内存的延迟
    #[test]
    fn hides_load_latency() {
        let src = r#"func.func @f(%arg0: !riscv.x<10>, %arg1: !riscv.x<1>) {
  %0 = riscv.addi %arg0 [imm = 0] : !riscv.x<10> -> !riscv.x
  %1 = riscv.ld %arg0 [offset = 0] : !riscv.x<10> -> !riscv.x
  %2 = riscv.addi %1 [imm = 1] : !riscv.x -> !riscv.x
  %3 = riscv.ld %0 [offset = 8] : !riscv.x -> !riscv.x
  %4 = riscv.addi %3 [imm = 1] : !riscv.x -> !riscv.x
  %5 = riscv.mul %2, %4 : !riscv.x, !riscv.x -> !riscv.x
  %6 = riscv.addi %5 [imm = 0] : !riscv.x -> !riscv.x<10>
  riscv.jr %arg1 implicit(%6) [offset = 0] : !riscv.x<1>, !riscv.x<10> -> ()
}
"#;
        let got = run(src).unwrap();
        let ld2 = got.find("[offset = 8]").unwrap();
        let use1 = got.find("riscv.addi %1 [imm = 1]").or_else(|| got.find("[imm = 1]")).unwrap();
        assert!(ld2 < use1, "{got}");
        assert!(got.trim_end().trim_end_matches('}').trim_end().ends_with("-> ()"), "{got}");
    }

    /// 调度表里没有的 op 报错
    #[test]
    fn unregistered_is_error() {
        let src = r#"func.func @f(%arg0: !riscv.x<10>, %arg1: !riscv.x<1>) {
  %0 = riscv.ld %arg0 [offset = 0] : !riscv.x<10> -> !riscv.x
  %1 = riscv.mulhsu %0, %0 : !riscv.x, !riscv.x -> !riscv.x
  %2 = riscv.addi %1 [imm = 0] : !riscv.x -> !riscv.x<10>
  riscv.jr %arg1 implicit(%2) [offset = 0] : !riscv.x<1>, !riscv.x<10> -> ()
}
"#;
        let e = run(src).unwrap_err();
        assert!(alloc::format!("{e}").contains("riscv.mulhsu"), "{e}");
    }
}
