use super::*;

/// `vcvtneebf162ps`（寄存器、内存）
#[mlir::op(
    "x86.vcvtneebf162ps_rm",
    asmfmt = "vcvtneebf162ps $dst:xmm1, $addr:m128 \
        | vcvtneebf162ps $dst:ymm1, $addr:m256",
    mcfmt = "VEX.128.F3.0F38.W0 B0 /r(dst, addr) \
        | VEX.256.F3.0F38.W0 B0 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvtneebf162psRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
