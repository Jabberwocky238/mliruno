use super::*;

/// `tileloaddrs`（寄存器、内存）
#[mlir::op(
    "x86.tileloaddrs_rm",
    asmfmt = "tileloaddrs $dst:tmm1, $addr:sibmem \
        | tileloaddrs $dst:tmm1, $addr:sibmem",
    mcfmt = "VEX.128.F2.0F38.W0 4A /r(dst, addr) disp8*1 \
        | EVEX.128.F2.0F38.W0 4A /r(dst, addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct TileloaddrsRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Tmm,
}
