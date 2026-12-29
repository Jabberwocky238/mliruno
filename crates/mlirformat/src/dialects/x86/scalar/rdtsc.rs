use super::*;

/// `rdtsc`（无操作数）
#[mlir::op(
    "x86.rdtsc",
    asmfmt = "rdtsc",
    mcfmt = "0F 31"
)]
#[derive(PartialEq)]
pub struct Rdtsc {
    #[dtype]
    pub rax_out: Gpr,
    #[dtype]
    pub rdx_out: Gpr,
}
