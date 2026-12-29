use super::*;

/// `rdtscp`（无操作数）
#[mlir::op(
    "x86.rdtscp",
    asmfmt = "rdtscp",
    mcfmt = "0F 01 F9"
)]
#[derive(PartialEq)]
pub struct Rdtscp {
    #[dtype]
    pub rax_out: Gpr,
    #[dtype]
    pub rcx_out: Gpr,
    #[dtype]
    pub rdx_out: Gpr,
}
