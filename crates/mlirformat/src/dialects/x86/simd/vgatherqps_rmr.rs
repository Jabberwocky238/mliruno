use super::*;

/// `vgatherqps`（寄存器、内存、寄存器）
#[mlir::op(
    "x86.vgatherqps_rmr",
    asmfmt = "vgatherqps $dst:xmm1, $addr:vm32x, $dst2:xmm3 \
        | vgatherqps $dst:xmm1, $addr:vm32y, $dst2:xmm3",
    mcfmt = "VEX.128.66.0F38.W0({dst2, src2}) 93 /r({dst, src1}, addr) \
        | VEX.256.66.0F38.W0({dst2, src2}) 93 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VgatherqpsRmr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
    #[dtype]
    pub dst2: Vreg,
}
