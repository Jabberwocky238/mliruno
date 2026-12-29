use super::*;

/// `vrcpps`（寄存器、内存）
#[mlir::op(
    "x86.vrcpps_rm",
    asmfmt = "vrcpps $dst:xmm1, $addr:m128 \
        | vrcpps $dst:ymm1, $addr:m256",
    mcfmt = "VEX.128.0F.WIG 53 /r(dst, addr) \
        | VEX.256.0F.WIG 53 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VrcppsRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
