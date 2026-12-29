use super::*;

/// `vphadddq`（寄存器、内存）
#[mlir::op(
    "x86.vphadddq_rm",
    asmfmt = "vphadddq $dst:xmm1, $addr:m128",
    mcfmt = "XOP.128.09.W0 CB /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VphadddqRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
