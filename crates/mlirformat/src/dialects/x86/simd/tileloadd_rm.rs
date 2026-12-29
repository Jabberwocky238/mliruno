use super::*;

/// `tileloadd`（寄存器、内存）
#[mlir::op(
    "x86.tileloadd_rm",
    asmfmt = "tileloadd $dst:tmm1, $addr:sibmem \
        | tileloadd $dst:tmm1, $addr:sibmem",
    mcfmt = "VEX.128.F2.0F38.W0 4B /r(dst, addr) disp8*1 \
        | EVEX.128.F2.0F38.W0 4B /r(dst, addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct TileloaddRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Tmm,
}
