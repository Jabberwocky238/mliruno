use super::*;

/// `shld`（寄存器、寄存器、写死的操作数）
#[mlir::op(
    "x86.shld_rrf",
    asmfmt = "shld $dst:r16, $src2:r16, <cl> \
        | shld $dst:r32, $src2:r32, <cl> \
        | shld $dst:r64, $src2:r64, <cl>",
    mcfmt = "66 0F A5 /r(src2, {dst, src1}) o16 \
        | 0F A5 /r(src2, {dst, src1}) o32 \
        | REX.W 0F A5 /r(src2, {dst, src1})"
)]
#[derive(PartialEq)]
pub struct ShldRrf {
    pub src1: ValueId,
    pub src2: ValueId,
    pub cl: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
