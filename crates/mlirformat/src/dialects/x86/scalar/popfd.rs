use super::*;

/// `popfd`（无操作数）
#[mlir::op(
    "x86.popfd",
    asmfmt = "popfd",
    mcfmt = "9D o32 N.E."
)]
#[derive(PartialEq)]
pub struct Popfd {
    pub esp: ValueId,
    #[dtype]
    pub esp_out: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
