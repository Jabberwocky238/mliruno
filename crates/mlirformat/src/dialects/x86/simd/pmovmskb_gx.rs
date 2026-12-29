use super::*;

/// `pmovmskb`（通用寄存器、MMX 寄存器）
#[mlir::op(
    "x86.pmovmskb_gx",
    asmfmt = "pmovmskb $dst:r32, $src1:mm2",
    mcfmt = "0F D7 /r(dst, src1)"
)]
#[derive(PartialEq)]
pub struct PmovmskbGx {
    pub src1: ValueId,
    #[dtype]
    pub dst: Gpr,
}
