use super::*;

/// `senduipi`（寄存器）
#[mlir::op(
    "x86.senduipi_r",
    asmfmt = "senduipi $src1:r64",
    mcfmt = "F3 0F C7 /6(src1)"
)]
#[derive(PartialEq)]
pub struct SenduipiR {
    pub src1: ValueId,
}
