use super::*;

/// `cvtdq2ps`（寄存器、内存）
#[mlir::op(
    "x86.cvtdq2ps_rm",
    asmfmt = "cvtdq2ps $dst:xmm1, $addr:m128",
    mcfmt = "0F 5B /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Cvtdq2psRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
