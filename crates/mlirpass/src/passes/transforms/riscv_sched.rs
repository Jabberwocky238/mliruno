//! `RiscvSched`（`riscv-sched`）：riscv 方言的指令调度，跑在选指令之后、寄存器分配之前（算法见 `sched.rs`）。
//!
//! 调度表照 LLVM 里 rustc 缺省 CPU `generic-rv64` 的调度模型 SpacemitX60（`RISCVSchedSpacemitX60.td`）：
//! 顺序双发射；整数运算 1 拍；`mulw` 3、`mul` / `mulh` 6；32 位除法 / 取余 12、64 位 20；读内存 4（模型里各种
//! `WriteLD*` / `WriteFLD*` 都是 4）；单精度加减乘 / 符号注入 / 最值 4、乘加 5、除 / 开方 15；双精度加减乘 / 符号注入 5、
//! 最值 4、乘加 6、除 / 开方 22；浮点比较 / 分类 / 转整数 / `fmv.x.w` 6，整数转浮点、浮点间转换与其余 `fmv` 4。
//! 原子、`lr` / `sc`、`fence`、`csr` 读写、`ebreak`、调用与跳转是屏障。
//!
//! [`RiscvSched::rocket`]：单发射顺序核（如玄铁 C906，LLVM 没有它的模型），照 LLVM 的 Rocket（`RISCVSchedRocket.td`）：
//! 整数 1 拍；乘 4；除 / 取余 34（`*w`）、33；读字 / 双字 / 浮点 2、字节 / 半字 3；单精度加减 / 符号注入 / 最值 4、
//! 乘 / 乘加 5，双精度加减 / 符号注入 / 最值 6、乘 / 乘加 7；除 20、开方 20（双精度 25）；转换、比较、分类、`fmv` 2。
//!
//! 宿主的插件方言（扩展启用 = op 注册）把自己的 op 用 [`RiscvSched::pure`] 等登记进同一张表。

use functable::Executor;
use mlirformat::dialects::riscv;
use mlircontext::{StaticSingleAssignment, Context};
use mlircontext::{Op, OpId, Ty};
use unoalloc::RegClass;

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

    /// 单发射顺序核的调度表（照 LLVM 的 Rocket，见文件头）
    pub fn rocket() -> Self {
        Self { model: rocket() }
    }

    /// 宿主插件 op 登记：只读写寄存器，结果延迟 `latency`
    pub fn pure<T: Op>(mut self, latency: u32) -> Self {
        self.model.pure::<T>(latency);
        self
    }

    /// 宿主插件 op 登记：读内存，结果延迟 `latency`
    pub fn load<T: Op>(mut self, latency: u32) -> Self {
        self.model.load::<T>(latency);
        self
    }

    /// 宿主插件 op 登记：写内存
    pub fn store<T: Op>(mut self) -> Self {
        self.model.store::<T>();
        self
    }

    /// 宿主插件 op 登记（或改登记）为屏障：前后的 op 都不越过它，结果延迟 `latency`。
    /// 例：访存是 MMIO 的核把写内存改成屏障（写的先后有副作用，地址不重叠也不能换）
    pub fn barrier<T: Op>(mut self, latency: u32) -> Self {
        self.model.barrier::<T>(latency);
        self
    }
}

impl<E: Executor + Sync> Pass<E> for RiscvSched {
    fn name(&self) -> &str {
        "riscv-sched"
    }

    fn per_function(&self) -> bool {
        true
    }

    fn run(&self, (_, cx): (&E, PassCx<'_>), ssa: &mut StaticSingleAssignment<'_>, op: OpId) -> Result<(), PassError> {
        sched::run(cx, ssa, op, self).map_err(|e| PassError::new(Pass::<E>::name(self), e))
    }
}

impl Target for RiscvSched {
    fn model(&self) -> &Model {
        &self.model
    }

    fn reg_of(&self, ctx: &Context, t: Ty) -> Option<(RegClass, Option<u8>)> {
        super::riscv_regalloc::reg_of(ctx, t)
    }

    fn copy_roles(&self) -> crate::behaviors::Roles {
        super::riscv_regalloc::copy_roles()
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
    m.barrier::<riscv::Invoke>(1).barrier::<riscv::LandingPad>(1);
    m.barrier::<riscv::Call>(1).barrier::<riscv::Jalr>(1).barrier::<riscv::Jr>(1).barrier::<riscv::J>(1).barrier::<riscv::Bcond>(1).barrier::<riscv::Fallthrough>(1);
    m
}

/// Rocket 的调度表（单发射）
fn rocket() -> Model {
    let mut m = Model::new(1, [16, 26]);
    // 整数
    m.pure::<riscv::Add>(1).pure::<riscv::Addi>(1).pure::<riscv::Addiw>(1).pure::<riscv::Addw>(1).pure::<riscv::Sub>(1).pure::<riscv::Subw>(1);
    m.pure::<riscv::And>(1).pure::<riscv::Andi>(1).pure::<riscv::Or>(1).pure::<riscv::Ori>(1).pure::<riscv::Xor>(1).pure::<riscv::Xori>(1);
    m.pure::<riscv::Lui>(1).pure::<riscv::Auipc>(1);
    m.pure::<riscv::Sll>(1).pure::<riscv::Slli>(1).pure::<riscv::SlliRv32>(1).pure::<riscv::Slliw>(1).pure::<riscv::Sllw>(1);
    m.pure::<riscv::Srl>(1).pure::<riscv::Srli>(1).pure::<riscv::SrliRv32>(1).pure::<riscv::Srliw>(1).pure::<riscv::Srlw>(1);
    m.pure::<riscv::Sra>(1).pure::<riscv::Srai>(1).pure::<riscv::SraiRv32>(1).pure::<riscv::Sraiw>(1).pure::<riscv::Sraw>(1);
    m.pure::<riscv::Slt>(1).pure::<riscv::Slti>(1).pure::<riscv::Sltiu>(1).pure::<riscv::Sltu>(1);
    m.pure::<riscv::Mulw>(4).pure::<riscv::Mul>(4).pure::<riscv::Mulh>(4).pure::<riscv::Mulhu>(4);
    m.pure::<riscv::Divw>(34).pure::<riscv::Divuw>(34).pure::<riscv::Remw>(34).pure::<riscv::Remuw>(34);
    m.pure::<riscv::Div>(33).pure::<riscv::Divu>(33).pure::<riscv::Rem>(33).pure::<riscv::Remu>(33);
    // 访存
    m.load::<riscv::Lb>(3).load::<riscv::Lbu>(3).load::<riscv::Lh>(3).load::<riscv::Lhu>(3).load::<riscv::Lw>(2).load::<riscv::Lwu>(2).load::<riscv::Ld>(2);
    m.load::<riscv::Flw>(2).load::<riscv::Fld>(2);
    m.store::<riscv::Sb>().store::<riscv::Sh>().store::<riscv::Sw>().store::<riscv::Sd>().store::<riscv::Fsw>().store::<riscv::Fsd>();
    // 单精度
    m.pure::<riscv::FaddS>(4).pure::<riscv::FsubS>(4).pure::<riscv::FmulS>(5).pure::<riscv::FmaddS>(5).pure::<riscv::FdivS>(20).pure::<riscv::FsqrtS>(20);
    m.pure::<riscv::FsgnjS>(4).pure::<riscv::FsgnjnS>(4).pure::<riscv::FsgnjxS>(4).pure::<riscv::FminS>(4).pure::<riscv::FmaxS>(4);
    m.pure::<riscv::FeqS>(2).pure::<riscv::FltS>(2).pure::<riscv::FleS>(2).pure::<riscv::FclassS>(2);
    // 双精度
    m.pure::<riscv::FaddD>(6).pure::<riscv::FsubD>(6).pure::<riscv::FmulD>(7).pure::<riscv::FmaddD>(7).pure::<riscv::FdivD>(20).pure::<riscv::FsqrtD>(25);
    m.pure::<riscv::FsgnjD>(6).pure::<riscv::FsgnjnD>(6).pure::<riscv::FsgnjxD>(6).pure::<riscv::FminD>(6).pure::<riscv::FmaxD>(6);
    m.pure::<riscv::FeqD>(2).pure::<riscv::FltD>(2).pure::<riscv::FleD>(2).pure::<riscv::FclassD>(2);
    // 转换与搬运
    m.pure::<riscv::FcvtWS>(2).pure::<riscv::FcvtWuS>(2).pure::<riscv::FcvtLS>(2).pure::<riscv::FcvtLuS>(2);
    m.pure::<riscv::FcvtWD>(2).pure::<riscv::FcvtWuD>(2).pure::<riscv::FcvtLD>(2).pure::<riscv::FcvtLuD>(2);
    m.pure::<riscv::FcvtSW>(2).pure::<riscv::FcvtSWu>(2).pure::<riscv::FcvtSL>(2).pure::<riscv::FcvtSLu>(2);
    m.pure::<riscv::FcvtDW>(2).pure::<riscv::FcvtDWu>(2).pure::<riscv::FcvtDL>(2).pure::<riscv::FcvtDLu>(2);
    m.pure::<riscv::FcvtSD>(2).pure::<riscv::FcvtDS>(2);
    m.pure::<riscv::FmvXW>(2).pure::<riscv::FmvWX>(2).pure::<riscv::FmvXD>(2).pure::<riscv::FmvDX>(2);
    // 屏障（原子的结果同读，3 拍）
    m.barrier::<riscv::AmoaddW>(3).barrier::<riscv::AmoaddD>(3).barrier::<riscv::AmoandW>(3).barrier::<riscv::AmoandD>(3);
    m.barrier::<riscv::AmoorW>(3).barrier::<riscv::AmoorD>(3).barrier::<riscv::AmoxorW>(3).barrier::<riscv::AmoxorD>(3);
    m.barrier::<riscv::AmoswapW>(3).barrier::<riscv::AmoswapD>(3);
    m.barrier::<riscv::AmomaxW>(3).barrier::<riscv::AmomaxD>(3).barrier::<riscv::AmomaxuW>(3).barrier::<riscv::AmomaxuD>(3);
    m.barrier::<riscv::AmominW>(3).barrier::<riscv::AmominD>(3).barrier::<riscv::AmominuW>(3).barrier::<riscv::AmominuD>(3);
    m.barrier::<riscv::LrW>(3).barrier::<riscv::LrD>(3).barrier::<riscv::ScW>(3).barrier::<riscv::ScD>(3);
    m.barrier::<riscv::Fence>(1).barrier::<riscv::Ebreak>(1).barrier::<riscv::Csrrs>(1).barrier::<riscv::CsrrsRv32>(1);
    m.barrier::<riscv::Invoke>(1).barrier::<riscv::LandingPad>(1);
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
        ds.declare(&mut ctx);
        let mut cfg = ds.parse((&crate::test_exec(), &ctx), src).unwrap();
        let mut ssa = StaticSingleAssignment::new(&mut cfg);
        PassManager::new().add(RiscvSched::new()).run((&crate::test_exec(), PassCx::new(&ctx, &ds)), &mut ssa)?;
        Ok(ds.print((&crate::test_exec(), &ctx), &ssa, false))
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
