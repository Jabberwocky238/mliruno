//! `riscv.fmv_x_h`：FMV.X.H（Zfh 扩展），`fmv.x.h rd, rs1`。

use mlircontext::ValueId;

use super::reg::{Fpr, Gpr};
use crate::mlir;

/// FMV.X.H：半精度的位原样搬到通用寄存器
#[mlir::op(
    "riscv.fmv_x_h",
    format = "$rs1 attr-dict `:` type($rs1) `->` type($rd)",
    asmfmt = "`fmv.x.h` $rd `,` $rs1",
    mcfmt = "1110010 00000 rs1:5 000 rd:5 1010011",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct FmvXH {
    /// 源 rs1（浮点寄存器）
    #[dtype(reg = Fpr)]
    pub rs1: ValueId,
    /// 结果 rd 的通用寄存器
    #[dtype]
    pub rd: Gpr,
}

#[cfg(test)]
mod tests {
    use crate::dialects::riscv::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=riscv64 -mattr=+zfh,+d -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<FmvXH>(&[
            ("fmv.x.h a0, fa0", 0xE405_0553),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<FmvXH>(&["fmv.x.h fa0, fa0"]);
    }
}
