use super::*;

/// `vbroadcastf128`（寄存器、内存）
#[mlir::op(
    "x86.vbroadcastf128_rm",
    asmfmt = "vbroadcastf128 $dst:ymm1, $addr:m128",
    mcfmt = "VEX.256.66.0F38.W0 1A /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vbroadcastf128Rm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
