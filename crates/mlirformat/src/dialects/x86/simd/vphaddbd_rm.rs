use super::*;

/// `vphaddbd`（寄存器、内存）
#[mlir::op(
    "x86.vphaddbd_rm",
    asmfmt = "vphaddbd $dst:xmm1, $addr:m128",
    mcfmt = "XOP.128.09.W0 C2 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VphaddbdRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
