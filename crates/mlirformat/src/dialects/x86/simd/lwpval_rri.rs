use super::*;

/// `lwpval`（寄存器、寄存器、立即数）
#[mlir::op(
    "x86.lwpval_rri",
    asmfmt = "lwpval $src1:r32, $src2:r32, $imm:imm32 \
        | lwpval $src1:r64, $src2:r32, $imm:imm32",
    mcfmt = "XOP.128.0A.W0(src1) 12 /1(src2) id(imm) \
        | XOP.128.0A.W1(src1) 12 /1(src2) id(imm)"
)]
#[derive(PartialEq)]
pub struct LwpvalRri {
    pub src1: ValueId,
    pub src2: ValueId,
    pub imm: i64,
    pub enc: EncVariant,
}
