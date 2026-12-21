//! `riscv.fmv_h_x`：FMV.H.X（Zfh 扩展），`fmv.h.x rd, rs1`。

use mlircontext::ValueId;

use super::reg::{Fpr, Gpr};
use crate::mlir;

/// FMV.H.X：通用寄存器的位原样搬成半精度
#[mlir::op(
    "riscv.fmv_h_x",
    format = "$rs1 attr-dict `:` type($rs1) `->` type($rd)",
    asmfmt = "`fmv.h.x` $rd `,` $rs1",
    mcfmt = "1111010 00000 rs1:5 000 rd:5 1010011",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct FmvHX {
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

    /// 参考编码来自 llvm-mc -triple=riscv64 -mattr=+zfh,+d -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<FmvHX>(&[
            ("fmv.h.x fa0, a0", 0xF405_0553),
            ("fmv.h.x ft0, zero", 0xF400_0053),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<FmvHX>(&["fmv.h.x fa0, fa0"]);
    }
}
