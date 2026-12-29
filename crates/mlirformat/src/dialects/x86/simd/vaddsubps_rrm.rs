use super::*;

/// `vaddsubps`（寄存器、寄存器、内存）
#[mlir::op(
    "x86.vaddsubps_rrm",
    asmfmt = "vaddsubps $dst:xmm1, $src1:xmm2, $addr:m128 \
        | vaddsubps $dst:ymm1, $src1:ymm2, $addr:m256",
    mcfmt = "VEX.128.F2.0F.WIG(src1) D0 /r(dst, addr) \
        | VEX.256.F2.0F.WIG(src1) D0 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VaddsubpsRrm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
