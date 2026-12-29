use super::*;

/// `vinsertf128`（寄存器、寄存器、内存、立即数）
#[mlir::op(
    "x86.vinsertf128_rrmi",
    asmfmt = "vinsertf128 $dst:ymm1, $src1:ymm2, $addr:m128, $imm:imm8",
    mcfmt = "VEX.256.66.0F3A.W0(src1) 18 /r(dst, addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Vinsertf128Rrmi {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub imm: i64,
    #[dtype]
    pub dst: Vreg,
}
