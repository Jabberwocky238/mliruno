use super::*;

/// `vhaddpd`（寄存器、寄存器、内存）
#[mlir::op(
    "x86.vhaddpd_rrm",
    asmfmt = "vhaddpd $dst:xmm1, $src1:xmm2, $addr:m128 \
        | vhaddpd $dst:ymm1, $src1:ymm2, $addr:m256",
    mcfmt = "VEX.128.66.0F.WIG(src1) 7C /r(dst, addr) \
        | VEX.256.66.0F.WIG(src1) 7C /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VhaddpdRrm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
