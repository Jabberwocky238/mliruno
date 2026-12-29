use super::*;

/// `vphaddwd`（寄存器、内存）
#[mlir::op(
    "x86.vphaddwd_rm",
    asmfmt = "vphaddwd $dst:xmm1, $addr:m128",
    mcfmt = "XOP.128.09.W0 C6 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VphaddwdRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
