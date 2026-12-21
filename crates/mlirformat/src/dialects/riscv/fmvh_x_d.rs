//! `riscv.fmvh_x_d`：FMVH.X.D（Zfa 扩展，只在 RV32），`fmvh.x.d rd, rs1`。

use mlircontext::ValueId;

use super::reg::{Fpr, Gpr};
use crate::mlir;

/// FMVH.X.D：双精度的高 32 位搬到通用寄存器
#[mlir::op(
    "riscv.fmvh_x_d",
    format = "$rs1 attr-dict `:` type($rs1) `->` type($rd)",
    asmfmt = "`fmvh.x.d` $rd `,` $rs1",
    mcfmt = "1110001 00001 rs1:5 000 rd:5 1010011",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct FmvhXD {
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

    /// 参考编码来自 llvm-mc -triple=riscv32 -mattr=+zfa,+zfh,+d -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<FmvhXD>(&[
            ("fmvh.x.d a0, fa1", 0xE215_8553),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<FmvhXD>(&["fmvh.x.d fa0, fa1"]);
    }
}
