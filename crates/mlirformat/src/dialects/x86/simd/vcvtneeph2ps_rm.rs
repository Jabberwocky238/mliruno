use super::*;

/// `vcvtneeph2ps`（寄存器、内存）
#[mlir::op(
    "x86.vcvtneeph2ps_rm",
    asmfmt = "vcvtneeph2ps $dst:xmm1, $addr:m128 \
        | vcvtneeph2ps $dst:ymm1, $addr:m256",
    mcfmt = "VEX.128.66.0F38.W0 B0 /r(dst, addr) \
        | VEX.256.66.0F38.W0 B0 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvtneeph2psRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
