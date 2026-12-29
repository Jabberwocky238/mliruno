use super::*;

/// `vphaddbw`（寄存器、内存）
#[mlir::op(
    "x86.vphaddbw_rm",
    asmfmt = "vphaddbw $dst:xmm1, $addr:m128",
    mcfmt = "XOP.128.09.W0 C1 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VphaddbwRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
