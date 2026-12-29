use super::*;

/// `vrsqrtps`（寄存器、内存）
#[mlir::op(
    "x86.vrsqrtps_rm",
    asmfmt = "vrsqrtps $dst:xmm1, $addr:m128 \
        | vrsqrtps $dst:ymm1, $addr:m256",
    mcfmt = "VEX.128.0F.WIG 52 /r(dst, addr) \
        | VEX.256.0F.WIG 52 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VrsqrtpsRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
