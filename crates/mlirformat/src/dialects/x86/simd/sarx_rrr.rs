use super::*;

/// `sarx`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.sarx_rrr",
    asmfmt = "sarx $dst:r32, $src1:r32, $src2:r32 \
        | sarx $dst:r64, $src1:r64, $src2:r64 \
        | sarx $dst:r32, $src1:r32, $src2:r32 \
        | sarx $dst:r64, $src1:r64, $src2:r64",
    mcfmt = "VEX.128.F3.0F38.W0(src2) F7 /r(dst, src1) \
        | VEX.128.F3.0F38.W1(src2) F7 /r(dst, src1) \
        | EVEX.128.F3.0F38.W0(src2) F7 /r(dst, src1) \
        | EVEX.128.F3.0F38.W1(src2) F7 /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct SarxRrr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
