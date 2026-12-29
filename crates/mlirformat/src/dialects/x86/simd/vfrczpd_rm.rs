use super::*;

/// `vfrczpd`（寄存器、内存）
#[mlir::op(
    "x86.vfrczpd_rm",
    asmfmt = "vfrczpd $dst:xmm1, $addr:m128 \
        | vfrczpd $dst:ymm1, $addr:m256",
    mcfmt = "XOP.128.09.W0 81 /r(dst, addr) \
        | XOP.256.09.W0 81 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VfrczpdRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Vreg,
}
