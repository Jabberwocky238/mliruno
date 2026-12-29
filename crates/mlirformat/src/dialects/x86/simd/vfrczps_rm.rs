use super::*;

/// `vfrczps`（寄存器、内存）
#[mlir::op(
    "x86.vfrczps_rm",
    asmfmt = "vfrczps $dst:xmm1, $addr:m128 \
        | vfrczps $dst:ymm1, $addr:m256",
    mcfmt = "XOP.128.09.W0 80 /r(dst, addr) \
        | XOP.256.09.W0 80 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VfrczpsRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
