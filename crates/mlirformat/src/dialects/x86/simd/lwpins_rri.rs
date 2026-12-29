use super::*;

/// `lwpins`（寄存器、寄存器、立即数）
#[mlir::op(
    "x86.lwpins_rri",
    asmfmt = "lwpins $src1:r32, $src2:r32, $imm:imm32 \
        | lwpins $src1:r64, $src2:r32, $imm:imm32",
    mcfmt = "XOP.128.0A.W0(src1) 12 /0(src2) id(imm) \
        | XOP.128.0A.W1(src1) 12 /0(src2) id(imm)"
)]
#[derive(PartialEq)]
pub struct LwpinsRri {
    pub src1: ValueId,
    pub src2: ValueId,
    pub imm: i64,
    pub enc: EncVariant,
    #[dtype]
    pub eflags: Eflags,
}
