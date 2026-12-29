use super::*;

/// `tileloaddt1`（寄存器、内存）
#[mlir::op(
    "x86.tileloaddt1_rm",
    asmfmt = "tileloaddt1 $dst:tmm1, $addr:sibmem \
        | tileloaddt1 $dst:tmm1, $addr:sibmem",
    mcfmt = "VEX.128.66.0F38.W0 4B /r(dst, addr) disp8*1 \
        | EVEX.128.66.0F38.W0 4B /r(dst, addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Tileloaddt1Rm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Tmm,
}
