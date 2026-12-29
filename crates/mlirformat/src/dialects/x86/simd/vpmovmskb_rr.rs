use super::*;

/// `vpmovmskb`（寄存器、寄存器）
#[mlir::op(
    "x86.vpmovmskb_rr",
    asmfmt = "vpmovmskb $dst:r32, $src1:xmm2 \
        | vpmovmskb $dst:r32, $src1:ymm2",
    mcfmt = "VEX.128.66.0F.WIG D7 /r(dst, src1) \
        | VEX.256.66.0F.WIG D7 /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct VpmovmskbRr {
    pub src1: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
