use super::*;

/// `vextracti128`（内存、寄存器、立即数）
#[mlir::op(
    "x86.vextracti128_mri",
    asmfmt = "vextracti128 $addr:m128, $src1:ymm2, $imm:imm8",
    mcfmt = "VEX.256.66.0F3A.W0 39 /r(src1, addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vextracti128Mri {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub imm: i64,
}
