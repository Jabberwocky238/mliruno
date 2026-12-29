use super::*;

/// `lkgs`（寄存器）
#[mlir::op(
    "x86.lkgs_r",
    asmfmt = "lkgs $src1:r16",
    mcfmt = "F2 0F 00 /6(src1)"
)]
#[derive(PartialEq)]
pub struct LkgsR {
    pub src1: ValueId,
}
