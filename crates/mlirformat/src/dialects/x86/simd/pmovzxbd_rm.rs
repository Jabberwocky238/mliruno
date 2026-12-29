use super::*;

/// `pmovzxbd`（寄存器、内存）
#[mlir::op(
    "x86.pmovzxbd_rm",
    asmfmt = "pmovzxbd $dst:xmm1, $addr:m32",
    mcfmt = "66 0F 38 31 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PmovzxbdRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
