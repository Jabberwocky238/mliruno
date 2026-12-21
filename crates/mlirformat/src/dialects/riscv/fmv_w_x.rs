//! `riscv.fmv_w_x`：FMV.W.X，`fmv.w.x rd, rs1`。

use mlircontext::ValueId;

use super::reg::{Fpr, Gpr};
use crate::mlir;

/// FMV.W.X：通用寄存器的位原样搬成单精度
#[mlir::op(
    "riscv.fmv_w_x",
    format = "$rs1 attr-dict `:` type($rs1) `->` type($rd)",
    asmfmt = "`fmv.w.x` $rd `,` $rs1",
    mcfmt = "1111000 00000 rs1:5 000 rd:5 1010011",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct FmvWX {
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
        check_asm_mc::<FmvWX>(&[
            ("fmv.w.x fa0, a0", 0xF005_0553),
            ("fmv.w.x ft0, zero", 0xF000_0053),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<FmvWX>(&["fmv.w.x fa0, fa0"]);
    }
}
