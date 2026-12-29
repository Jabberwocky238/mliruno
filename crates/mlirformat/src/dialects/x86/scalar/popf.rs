use super::*;

/// `popf`（无操作数）
#[mlir::op(
    "x86.popf",
    asmfmt = "popf",
    mcfmt = "66 9D o16 N.E."
)]
#[derive(PartialEq)]
pub struct Popf {
    pub esp: ValueId,
    #[dtype]
    pub esp_out: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
