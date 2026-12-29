use super::*;

/// `bt`（寄存器、立即数）
#[mlir::op(
    "x86.bt_ri",
    asmfmt = "bt $src1:r16, $imm:imm8 \
        | bt $src1:r32, $imm:imm8 \
        | bt $src1:r64, $imm:imm8",
    mcfmt = "66 0F BA /4(src1) ib(imm) o16 \
        | 0F BA /4(src1) ib(imm) o32 \
        | REX.W 0F BA /4(src1) ib(imm)"
)]
#[derive(PartialEq)]
pub struct BtRi {
    pub src1: ValueId,
    pub imm: i64,
    pub enc: EncVariant,
    #[dtype]
    pub eflags: Eflags,
}
