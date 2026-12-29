use super::*;

/// `vaesimc`（寄存器、内存）
#[mlir::op(
    "x86.vaesimc_rm",
    asmfmt = "vaesimc $dst:xmm1, $addr:m128",
    mcfmt = "VEX.128.66.0F38.WIG DB /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VaesimcRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
