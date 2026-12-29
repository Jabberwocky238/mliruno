use super::*;

/// `pushf`（无操作数）
#[mlir::op(
    "x86.pushf",
    asmfmt = "pushf",
    mcfmt = "66 9C o16 N.E."
)]
#[derive(PartialEq)]
pub struct Pushf {
    pub esp: ValueId,
    pub flags: ValueId,
    #[dtype]
    pub esp_out: Gpr,
}
