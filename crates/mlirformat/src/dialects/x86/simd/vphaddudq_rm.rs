use super::*;

/// `vphaddudq`（寄存器、内存）
#[mlir::op(
    "x86.vphaddudq_rm",
    asmfmt = "vphaddudq $dst:xmm1, $addr:m128",
    mcfmt = "XOP.128.09.W0 DB /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VphaddudqRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
