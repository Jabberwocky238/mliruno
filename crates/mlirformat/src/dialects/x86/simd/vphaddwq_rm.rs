use super::*;

/// `vphaddwq`（寄存器、内存）
#[mlir::op(
    "x86.vphaddwq_rm",
    asmfmt = "vphaddwq $dst:xmm1, $addr:m128",
    mcfmt = "XOP.128.09.W0 C7 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VphaddwqRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
