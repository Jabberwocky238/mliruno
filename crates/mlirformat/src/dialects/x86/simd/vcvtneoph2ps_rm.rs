use super::*;

/// `vcvtneoph2ps`（寄存器、内存）
#[mlir::op(
    "x86.vcvtneoph2ps_rm",
    asmfmt = "vcvtneoph2ps $dst:xmm1, $addr:m128 \
        | vcvtneoph2ps $dst:ymm1, $addr:m256",
    mcfmt = "VEX.128.0F38.W0 B0 /r(dst, addr) \
        | VEX.256.0F38.W0 B0 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vcvtneoph2psRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
