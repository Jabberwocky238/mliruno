use super::*;

/// `shld`（内存、寄存器、立即数）
#[mlir::op(
    "x86.shld_mri",
    asmfmt = "shld $addr:m16, $src1:r16, $imm:imm8 \
        | shld $addr:m32, $src1:r32, $imm:imm8 \
        | shld $addr:m64, $src1:r64, $imm:imm8",
    mcfmt = "66 0F A4 /r(src1, addr) ib(imm) o16 \
        | 0F A4 /r(src1, addr) ib(imm) o32 \
        | REX.W 0F A4 /r(src1, addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct ShldMri {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub imm: i64,
    pub enc: EncVariant,
    #[dtype]
    pub eflags: Eflags,
}
