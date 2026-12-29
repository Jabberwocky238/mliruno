use super::*;

/// `vphadduwq`（寄存器、内存）
#[mlir::op(
    "x86.vphadduwq_rm",
    asmfmt = "vphadduwq $dst:xmm1, $addr:m128",
    mcfmt = "XOP.128.09.W0 D7 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VphadduwqRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
