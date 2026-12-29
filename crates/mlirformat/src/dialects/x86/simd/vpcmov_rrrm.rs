use super::*;

/// `vpcmov`（寄存器、寄存器、寄存器、内存）
#[mlir::op(
    "x86.vpcmov_rrrm",
    asmfmt = "vpcmov $dst:xmm1, $src1:xmm2, $src2:xmm3, $addr:m128 \
        | vpcmov $dst:ymm1, $src1:ymm2, $src2:ymm3, $addr:m256",
    mcfmt = "XOP.128.08.W1(src1) A2 /r(dst, addr) /is4(src2) \
        | XOP.256.08.W1(src1) A2 /r(dst, addr) /is4(src2)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VpcmovRrrm {
    pub src1: ValueId,
    pub src2: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
