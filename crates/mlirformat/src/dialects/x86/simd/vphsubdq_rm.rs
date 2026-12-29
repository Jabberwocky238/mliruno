use super::*;

/// `vphsubdq`（寄存器、内存）
#[mlir::op(
    "x86.vphsubdq_rm",
    asmfmt = "vphsubdq $dst:xmm1, $addr:m128",
    mcfmt = "XOP.128.09.W0 E3 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VphsubdqRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
