use super::*;

/// `shrd`（寄存器、寄存器、写死的操作数）
#[mlir::op(
    "x86.shrd_rrf",
    asmfmt = "shrd $dst:r16, $src2:r16, <cl> \
        | shrd $dst:r32, $src2:r32, <cl> \
        | shrd $dst:r64, $src2:r64, <cl>",
    mcfmt = "66 0F AD /r(src2, {dst, src1}) o16 \
        | 0F AD /r(src2, {dst, src1}) o32 \
        | REX.W 0F AD /r(src2, {dst, src1})"
)]
#[derive(PartialEq)]
pub struct ShrdRrf {
    pub src1: ValueId,
    pub src2: ValueId,
    pub cl: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
