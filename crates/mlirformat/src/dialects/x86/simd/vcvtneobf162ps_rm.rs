use super::*;

/// `vcvtneobf162ps`（寄存器、内存）
#[mlir::op(
    "x86.vcvtneobf162ps_rm",
    asmfmt = "vcvtneobf162ps $dst:xmm1, $addr:m128 \
        | vcvtneobf162ps $dst:ymm1, $addr:m256",
    mcfmt = "VEX.128.F2.0F38.W0 B0 /r(dst, addr) \
        | VEX.256.F2.0F38.W0 B0 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvtneobf162psRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
