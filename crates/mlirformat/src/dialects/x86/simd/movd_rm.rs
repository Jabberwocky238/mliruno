use super::*;

/// `movd`（寄存器、内存）
#[mlir::op(
    "x86.movd_rm",
    asmfmt = "movd $dst:xmm1, $addr:m32",
    mcfmt = "66 0F 6E /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct MovdRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
