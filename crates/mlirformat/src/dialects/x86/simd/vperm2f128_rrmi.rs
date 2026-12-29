use super::*;

/// `vperm2f128`（寄存器、寄存器、内存、立即数）
#[mlir::op(
    "x86.vperm2f128_rrmi",
    asmfmt = "vperm2f128 $dst:ymm1, $src1:ymm2, $addr:m256, $imm:imm8",
    mcfmt = "VEX.256.66.0F3A.W0(src1) 06 /r(dst, addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vperm2f128Rrmi {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub imm: i64,
    #[dtype]
    pub dst: Vreg,
}
