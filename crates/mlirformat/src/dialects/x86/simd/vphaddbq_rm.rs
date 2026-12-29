use super::*;

/// `vphaddbq`（寄存器、内存）
#[mlir::op(
    "x86.vphaddbq_rm",
    asmfmt = "vphaddbq $dst:xmm1, $addr:m128",
    mcfmt = "XOP.128.09.W0 C3 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VphaddbqRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
