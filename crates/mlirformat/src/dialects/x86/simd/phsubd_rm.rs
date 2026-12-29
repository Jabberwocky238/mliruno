use super::*;

/// `phsubd`（寄存器、内存）
#[mlir::op(
    "x86.phsubd_rm",
    asmfmt = "phsubd $dst:xmm1, $addr:m128",
    mcfmt = "66 0F 38 06 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PhsubdRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
