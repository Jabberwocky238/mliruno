use super::*;

/// `pushfd`（无操作数）
#[mlir::op(
    "x86.pushfd",
    asmfmt = "pushfd",
    mcfmt = "9C o32 N.E."
)]
#[derive(PartialEq)]
pub struct Pushfd {
    pub esp: ValueId,
    pub flags: ValueId,
    #[dtype]
    pub esp_out: Gpr,
}
