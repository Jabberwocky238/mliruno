use super::*;

/// `verw`（寄存器）
#[mlir::op(
    "x86.verw_r",
    asmfmt = "verw $src1:r16",
    mcfmt = "0F 00 /5(src1)"
)]
#[derive(PartialEq)]
pub struct VerwR {
    pub src1: ValueId,
    #[dtype]
    pub eflags: Eflags,
}
