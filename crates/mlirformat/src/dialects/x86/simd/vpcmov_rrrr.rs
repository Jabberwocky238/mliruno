use super::*;

/// `vpcmov`（寄存器、寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.vpcmov_rrrr",
    asmfmt = "vpcmov $dst:xmm1, $src1:xmm2, $src2:xmm3, $src3:xmm4 \
        | vpcmov $dst:ymm1, $src1:ymm2, $src2:ymm3, $src3:ymm4 \
        | vpcmov $dst:xmm1, $src1:xmm2, $src2:xmm3, $src3:xmm4 \
        | vpcmov $dst:ymm1, $src1:ymm2, $src2:ymm3, $src3:ymm4",
    mcfmt = "XOP.128.08.W0(src1) A2 /r(dst, src2) /is4(src3) \
        | XOP.256.08.W0(src1) A2 /r(dst, src2) /is4(src3) \
        | XOP.128.08.W1(src1) A2 /r(dst, src3) /is4(src2) \
        | XOP.256.08.W1(src1) A2 /r(dst, src3) /is4(src2)"
)]
#[derive(PartialEq)]
pub struct VpcmovRrrr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub src3: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
