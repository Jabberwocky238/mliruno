use super::*;

/// `vmaskmovps`（寄存器、寄存器、内存）
#[mlir::op(
    "x86.vmaskmovps_rrm",
    asmfmt = "vmaskmovps $dst:xmm1, $src1:xmm2, $addr:m128 \
        | vmaskmovps $dst:ymm1, $src1:ymm2, $addr:m256",
    mcfmt = "VEX.128.66.0F38.W0(src1) 2C /r(dst, addr) \
        | VEX.256.66.0F38.W0(src1) 2C /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VmaskmovpsRrm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
