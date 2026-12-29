use super::*;

/// `verr`（寄存器）
#[mlir::op(
    "x86.verr_r",
    asmfmt = "verr $src1:r16",
    mcfmt = "0F 00 /4(src1)"
)]
#[derive(PartialEq)]
pub struct VerrR {
    pub src1: ValueId,
    #[dtype]
    pub eflags: Eflags,
}
