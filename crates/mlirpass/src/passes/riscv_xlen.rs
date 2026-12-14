//! riscv 两种 XLEN 的差异（SPEC 12.20.2）：选指令（`llvm_to_riscv`、`arith_to_riscv`）与寄存器分配之后的
//! pass（`riscv_regalloc` 等）共用一套。差异只写在 [`RvXlen`] 的两个实现里（[`Rv32`]、[`Rv64`]），公共部分按
//! `impl<X: RvXlen>` 写，不再按运行时的 `xlen == 32` 分支。

use mlircontext::{Op, ValueId};
use mlirformat::dialects::riscv::{self, Gpr, Lo12, Rv32, Rv64, Xlen};

/// riscv 的 XLEN：寄存器宽（[`Xlen::BITS`]）以外的差异
pub(crate) trait RvXlen: Xlen + 'static {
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
}

impl RvXlen for Rv32 {
    type LoadWord = riscv::Lw;
    type StoreWord = riscv::Sw;
    const FMV_D: bool = false;

    fn load_word(rs1: ValueId, rd: Gpr, offset: Lo12) -> riscv::Lw {
        riscv::Lw { rs1, rd, offset }
    }

    fn store_word(data: ValueId, rs1: ValueId, offset: Lo12) -> riscv::Sw {
        riscv::Sw { data, rs1, offset }
    }

    fn li_value(k: i64) -> i64 {
        i64::from(k as i32)
    }
}

impl RvXlen for Rv64 {
    type LoadWord = riscv::Ld;
    type StoreWord = riscv::Sd;
    const FMV_D: bool = true;

    fn load_word(rs1: ValueId, rd: Gpr, offset: Lo12) -> riscv::Ld {
        riscv::Ld { rs1, rd, offset }
    }

    fn store_word(data: ValueId, rs1: ValueId, offset: Lo12) -> riscv::Sd {
        riscv::Sd { data, rs1, offset }
    }

    fn li_value(k: i64) -> i64 {
        k
    }
}
