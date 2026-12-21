//! `riscv.fmvh_x_q`：FMVH.X.Q（Q 扩展、Zfa，只在 RV64），`fmvh.x.q rd, rs1`。

use mlircontext::ValueId;

use super::reg::{Fpr, Gpr};
use crate::mlir;

/// FMVH.X.Q：四精度的高 64 位搬到通用寄存器
#[mlir::op(
    "riscv.fmvh_x_q",
    format = "$rs1 attr-dict `:` type($rs1) `->` type($rd)",
    asmfmt = "`fmvh.x.q` $rd `,` $rs1",
    mcfmt = "1110011 00001 rs1:5 000 rd:5 1010011",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct FmvhXQ {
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

    /// 参考编码来自 llvm-mc -triple=riscv64 -mattr=+q,+zfa -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<FmvhXQ>(&[
            ("fmvh.x.q a0, fa1", 0xE615_8553),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<FmvhXQ>(&["fmvh.x.q fa0, fa1"]);
    }
}
