use super::*;

/// `vphadduwd`（寄存器、内存）
#[mlir::op(
    "x86.vphadduwd_rm",
    asmfmt = "vphadduwd $dst:xmm1, $addr:m128",
    mcfmt = "XOP.128.09.W0 D6 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VphadduwdRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
