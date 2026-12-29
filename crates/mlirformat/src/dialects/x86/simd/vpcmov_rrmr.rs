use super::*;

/// `vpcmov`（寄存器、寄存器、内存、寄存器）
#[mlir::op(
    "x86.vpcmov_rrmr",
    asmfmt = "vpcmov $dst:xmm1, $src1:xmm2, $addr:m128, $src2:xmm4 \
        | vpcmov $dst:ymm1, $src1:ymm2, $addr:m256, $src2:ymm4",
    mcfmt = "XOP.128.08.W0(src1) A2 /r(dst, addr) /is4(src2) \
        | XOP.256.08.W0(src1) A2 /r(dst, addr) /is4(src2)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VpcmovRrmr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
