use super::*;

/// `movq`（MMX 寄存器、MMX 寄存器）
#[mlir::op(
    "x86.movq_xx",
    asmfmt = "movq $dst:mm1, $src1:mm2 \
        | movq $dst:mm1, $src1:mm2",
    mcfmt = "0F 6F /r(dst, src1) \
        | 0F 7F /r(src1, dst)"
)]
#[derive(PartialEq)]
pub struct MovqXx {
    pub src1: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Mmx,
}
