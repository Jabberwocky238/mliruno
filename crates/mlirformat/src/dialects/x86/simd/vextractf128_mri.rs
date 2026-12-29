use super::*;

/// `vextractf128`（内存、寄存器、立即数）
#[mlir::op(
    "x86.vextractf128_mri",
    asmfmt = "vextractf128 $addr:m128, $src1:ymm2, $imm:imm8",
    mcfmt = "VEX.256.66.0F3A.W0 19 /r(src1, addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vextractf128Mri {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub imm: i64,
}
