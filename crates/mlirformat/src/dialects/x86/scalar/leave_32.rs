use super::*;

/// `leave`（无操作数）
#[mlir::op(
    "x86.leave",
    asmfmt = "leave",
    mcfmt = "C9 N.E."
)]
#[derive(PartialEq)]
pub struct Leave32 {
    pub ebp: ValueId,
    pub esp: ValueId,
    #[dtype]
    pub ebp_out: Gpr,
    #[dtype]
    pub esp_out: Gpr,
}
