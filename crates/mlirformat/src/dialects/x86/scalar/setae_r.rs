use super::*;

/// `setae`（寄存器）
#[mlir::op(
    "x86.setae_r",
    asmfmt = "setae $dst:r8",
    mcfmt = "0F 93 /0({dst, src1})"
)]
#[derive(PartialEq)]
pub struct SetaeR {
    pub src1: ValueId,
    pub flags: ValueId,
    #[dtype]
    pub dst: Gpr,
}
