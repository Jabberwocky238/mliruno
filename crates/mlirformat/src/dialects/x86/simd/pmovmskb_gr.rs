use super::*;

/// `pmovmskb`（通用寄存器、寄存器）
#[mlir::op(
    "x86.pmovmskb_gr",
    asmfmt = "pmovmskb $dst:r32, $src1:xmm2",
    mcfmt = "66 0F D7 /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct PmovmskbGr {
    pub src1: ValueId,
    #[dtype]
    pub dst: Gpr,
}
