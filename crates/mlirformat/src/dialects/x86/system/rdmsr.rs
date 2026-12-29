use super::*;

/// `rdmsr`（无操作数）
#[mlir::op(
    "x86.rdmsr",
    asmfmt = "rdmsr",
    mcfmt = "0F 32"
)]
#[derive(PartialEq)]
pub struct Rdmsr {
    pub ecx: ValueId,
    #[dtype]
    pub eax_out: Gpr,
    #[dtype]
    pub edx_out: Gpr,
}
