use super::*;

/// `cvtpi2ps`（寄存器、内存）
#[mlir::op(
    "x86.cvtpi2ps_rm",
    asmfmt = "cvtpi2ps $dst:xmm1, $addr:m64",
    mcfmt = "0F 2A /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Cvtpi2psRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
