use super::*;

/// `jmp`（寄存器）
#[mlir::op(
    "x86.jmp_r",
    asmfmt = "jmp $src1:r16 \
        | notrack jmp $src1:r16 \
        | jmp $src1:r32 \
        | notrack jmp $src1:r32 \
        | jmp $src1:r64 \
        | notrack jmp $src1:r64",
    mcfmt = "66 FF /4(src1) o16 N.E. \
        | 3E 66 FF /4(src1) o16 N.E. \
        | FF /4(src1) o32 N.E. \
        | 3E FF /4(src1) o32 N.E. \
        | FF /4(src1) \
        | 3E FF /4(src1)",
    traits(IsTerminator)
)]
#[derive(PartialEq)]
pub struct JmpR {
    pub src1: ValueId,
    pub enc: EncVariant,
}
