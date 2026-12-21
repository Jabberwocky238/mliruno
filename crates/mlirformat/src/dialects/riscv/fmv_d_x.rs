//! `riscv.fmv_d_x`：FMV.D.X，`fmv.d.x rd, rs1`。

use mlircontext::ValueId;

use super::reg::{Fpr, Gpr};
use crate::mlir;

/// FMV.D.X：通用寄存器的位原样搬成双精度
#[mlir::op(
    "riscv.fmv_d_x",
    format = "$rs1 attr-dict `:` type($rs1) `->` type($rd)",
    asmfmt = "`fmv.d.x` $rd `,` $rs1",
    mcfmt = "1111001 00000 rs1:5 000 rd:5 1010011",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct FmvDX {
    /// 源 rs1（通用寄存器）
    #[dtype(reg = Gpr)]
    pub rs1: ValueId,
    /// 结果 rd 的浮点寄存器
    #[dtype]
    pub rd: Fpr,
}

#[cfg(test)]
mod tests {
    use crate::dialects::riscv::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=riscv64 -mattr=+m,+a,+f,+d -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<FmvDX>(&[
            ("fmv.d.x fa0, a0", 0xF205_0553),
            ("fmv.d.x ft0, zero", 0xF200_0053),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<FmvDX>(&["fmv.d.x fa0, fa0"]);
    }
}
