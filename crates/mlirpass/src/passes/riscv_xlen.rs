//! riscv 两种 XLEN 的差异（SPEC 12.20.2）：选指令（`llvm_to_riscv`、`arith_to_riscv`）与寄存器分配之后的
//! pass（`riscv_regalloc` 等）共用一套。差异只写在 [`RvXlen`] 的两个实现里（[`Rv32`]、[`Rv64`]），公共部分按
//! `impl<X: RvXlen>` 写，不再按运行时的 `xlen == 32` 分支。

use crate::behaviors::{HighBits, SignExt, SignExtW};
use mlircontext::{Op, ValueId};
use mlirformat::dialects::riscv::{self, Fpr, Gpr, Lo12, Rv32, Rv64, Xlen};

/// riscv 的 XLEN：寄存器宽（[`mlircontext::BitWide::BITS`]）以外的差异
/// （`pub`、但模块私有：`LlvmToRiscv<X>` 等公开 pass 的约束要它，外面拿不到，同 sealed trait）
pub trait RvXlen: Xlen + 'static {
    /// 通用寄存器的位宽（寄存器分配的溢出槽按它算）
    type Width: unoalloc::RegWidth;
    /// 读一个寄存器宽：`lw` / `ld`
    type LoadWord: for<'a> Op<'a>;
    /// 写一个寄存器宽：`sw` / `sd`
    type StoreWord: for<'a> Op<'a>;
    /// `f64` 能在通用寄存器与浮点寄存器之间直接搬（RV64 的 `fmv.x.d` / `fmv.d.x`）；RV32 没有，`f64` 的位样式按一对
    /// 32 位寄存器放（经栈搬）
    const FMV_D: bool;

    /// `rd ← [rs1 + offset]`，一个寄存器宽
    fn load_word(rs1: ValueId, rd: Gpr, offset: Lo12) -> Self::LoadWord;
    /// `[rs1 + offset] ← data`，一个寄存器宽
    fn store_word(data: ValueId, rs1: ValueId, offset: Lo12) -> Self::StoreWord;
    /// 常量 `k` 在寄存器里的值：RV32 取低 32 位按有符号数读
    fn li_value(k: i64) -> i64;

    /// 寄存器分配用：`lui` 之后加低 12 位、结果按 32 位符号扩展：`addi`（RV32）/ `addiw`（RV64）
    type AddImmWord: for<'a> Op<'a>;
    /// 寄存器分配用：整数 → 浮点寄存器按寄存器宽的位拷贝：`fmv.w.x` / `fmv.d.x`
    type MvToFp: for<'a> Op<'a>;
    /// 寄存器分配用：浮点 → 整数寄存器按寄存器宽的位拷贝：`fmv.x.w` / `fmv.x.d`
    type MvToGp: for<'a> Op<'a>;

    /// 选指令的窄整数约定：RV32 [`SignExt`]，RV64 [`SignExtW`]（`i32` 用 `*w`）
    type HighBits: HighBits;
    /// 同宽的指针（llvm 类型布局用，见 `Ty::of_xlen`）
    type Ptr: crate::PtrWidth;

    fn add_imm_word(rs1: ValueId, rd: Gpr, imm: Lo12) -> Self::AddImmWord;

    /// 选指令用：立即数移位（RV32 的移位量 5 位，是单独的 op `*_rv32`）
    type Slli: for<'a> Op<'a>;
    type Srli: for<'a> Op<'a>;
    type Srai: for<'a> Op<'a>;
    fn slli(rs1: ValueId, rd: Gpr, shamt: u8) -> Self::Slli;
    fn srli(rs1: ValueId, rd: Gpr, shamt: u8) -> Self::Srli;
    fn srai(rs1: ValueId, rd: Gpr, shamt: u8) -> Self::Srai;
    /// 选指令用：两倍寄存器宽的整数的库函数后缀（RV32 的 `i64` 是 `__*di3`，RV64 的 `i128` 是 `__*ti3`）
    const PAIR_SUFFIX: &str;
    fn mv_to_fp(rs1: ValueId, rd: Fpr) -> Self::MvToFp;
    fn mv_to_gp(rs1: ValueId, rd: Gpr) -> Self::MvToGp;
}

impl RvXlen for Rv32 {
    type Width = unoalloc::Bits<32>;
    type Ptr = crate::P32;
    type Slli = riscv::SlliRv32;
    type Srli = riscv::SrliRv32;
    type Srai = riscv::SraiRv32;
    const PAIR_SUFFIX: &str = "di";

    fn slli(rs1: ValueId, rd: Gpr, shamt: u8) -> riscv::SlliRv32 {
        riscv::SlliRv32 { rs1, rd, shamt: mlirformat::UImm(shamt.into()), ..Default::default() }
    }

    fn srli(rs1: ValueId, rd: Gpr, shamt: u8) -> riscv::SrliRv32 {
        riscv::SrliRv32 { rs1, rd, shamt: mlirformat::UImm(shamt.into()), ..Default::default() }
    }

    fn srai(rs1: ValueId, rd: Gpr, shamt: u8) -> riscv::SraiRv32 {
        riscv::SraiRv32 { rs1, rd, shamt: mlirformat::UImm(shamt.into()), ..Default::default() }
    }

    type LoadWord = riscv::Lw;
    type StoreWord = riscv::Sw;
    const FMV_D: bool = false;

    fn load_word(rs1: ValueId, rd: Gpr, offset: Lo12) -> riscv::Lw {
        riscv::Lw { rs1, rd, offset, ..Default::default() }
    }

    fn store_word(data: ValueId, rs1: ValueId, offset: Lo12) -> riscv::Sw {
        riscv::Sw { data, rs1, offset, ..Default::default() }
    }

    fn li_value(k: i64) -> i64 {
        i64::from(k as i32)
    }

    type AddImmWord = riscv::Addi;
    type HighBits = SignExt;
    type MvToFp = riscv::FmvWX;
    type MvToGp = riscv::FmvXW;

    fn add_imm_word(rs1: ValueId, rd: Gpr, imm: Lo12) -> riscv::Addi {
        riscv::Addi { rs1, rd, imm, ..Default::default() }
    }

    fn mv_to_fp(rs1: ValueId, rd: Fpr) -> riscv::FmvWX {
        riscv::FmvWX { rs1, rd, ..Default::default() }
    }

    fn mv_to_gp(rs1: ValueId, rd: Gpr) -> riscv::FmvXW {
        riscv::FmvXW { rs1, rd, ..Default::default() }
    }
}

impl RvXlen for Rv64 {
    type Width = unoalloc::Bits<64>;
    type Ptr = crate::P64;
    type Slli = riscv::Slli;
    type Srli = riscv::Srli;
    type Srai = riscv::Srai;
    const PAIR_SUFFIX: &str = "ti";

    fn slli(rs1: ValueId, rd: Gpr, shamt: u8) -> riscv::Slli {
        riscv::Slli { rs1, rd, shamt: mlirformat::UImm(shamt.into()), ..Default::default() }
    }

    fn srli(rs1: ValueId, rd: Gpr, shamt: u8) -> riscv::Srli {
        riscv::Srli { rs1, rd, shamt: mlirformat::UImm(shamt.into()), ..Default::default() }
    }

    fn srai(rs1: ValueId, rd: Gpr, shamt: u8) -> riscv::Srai {
        riscv::Srai { rs1, rd, shamt: mlirformat::UImm(shamt.into()), ..Default::default() }
    }

    type LoadWord = riscv::Ld;
    type StoreWord = riscv::Sd;
    const FMV_D: bool = true;

    fn load_word(rs1: ValueId, rd: Gpr, offset: Lo12) -> riscv::Ld {
        riscv::Ld { rs1, rd, offset, ..Default::default() }
    }

    fn store_word(data: ValueId, rs1: ValueId, offset: Lo12) -> riscv::Sd {
        riscv::Sd { data, rs1, offset, ..Default::default() }
    }

    fn li_value(k: i64) -> i64 {
        k
    }

    type AddImmWord = riscv::Addiw;
    type HighBits = SignExtW;
    type MvToFp = riscv::FmvDX;
    type MvToGp = riscv::FmvXD;

    fn add_imm_word(rs1: ValueId, rd: Gpr, imm: Lo12) -> riscv::Addiw {
        riscv::Addiw { rs1, rd, imm, ..Default::default() }
    }

    fn mv_to_fp(rs1: ValueId, rd: Fpr) -> riscv::FmvDX {
        riscv::FmvDX { rs1, rd, ..Default::default() }
    }

    fn mv_to_gp(rs1: ValueId, rd: Gpr) -> riscv::FmvXD {
        riscv::FmvXD { rs1, rd, ..Default::default() }
    }
}
