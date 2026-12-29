use super::*;

/// `vfrczss`（寄存器、内存）
#[mlir::op(
    "x86.vfrczss_rm",
    asmfmt = "vfrczss $dst:xmm1, $addr:m32",
    mcfmt = "XOP.128.09.W0 82 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VfrczssRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
