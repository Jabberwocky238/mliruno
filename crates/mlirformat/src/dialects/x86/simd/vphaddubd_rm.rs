use super::*;

/// `vphaddubd`（寄存器、内存）
#[mlir::op(
    "x86.vphaddubd_rm",
    asmfmt = "vphaddubd $dst:xmm1, $addr:m128",
    mcfmt = "XOP.128.09.W0 D2 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VphaddubdRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
