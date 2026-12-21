//! `riscv.fmvp_d_x`：FMVP.D.X（Zfa 扩展，只在 RV32），`fmvp.d.x rd, rs1, rs2`。

use mlircontext::ValueId;

use super::reg::{Fpr, Gpr};
use crate::mlir;

/// FMVP.D.X：两个通用寄存器拼成双精度（rs1 低 32 位，rs2 高 32 位）
#[mlir::op(
    "riscv.fmvp_d_x",
    format = "$rs1 `,` $rs2 attr-dict `:` type($rs1) `,` type($rs2) `->` type($rd)",
    asmfmt = "`fmvp.d.x` $rd `,` $rs1 `,` $rs2",
    mcfmt = "1011001 rs2:5 rs1:5 000 rd:5 1010011",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct FmvpDX {
    /// 低 32 位 rs1（通用寄存器）
    #[dtype(reg = Gpr)]
    pub rs1: ValueId,
    /// 高 32 位 rs2（通用寄存器）
    #[dtype(reg = Gpr)]
    pub rs2: ValueId,
    /// 结果 rd 的浮点寄存器
    #[dtype]
    pub rd: Fpr,
}

#[cfg(test)]
mod tests {
    use crate::dialects::riscv::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=riscv32 -mattr=+zfa,+zfh,+d -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<FmvpDX>(&[
            ("fmvp.d.x fa0, a1, a2", 0xB2C5_8553),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<FmvpDX>(&["fmvp.d.x a0, a1, a2"]);
    }
}
