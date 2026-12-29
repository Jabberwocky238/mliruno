use super::*;

/// `aesimc`（寄存器、内存）
#[mlir::op(
    "x86.aesimc_rm",
    asmfmt = "aesimc $dst:xmm1, $addr:m128",
    mcfmt = "66 0F 38 DB /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct AesimcRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
