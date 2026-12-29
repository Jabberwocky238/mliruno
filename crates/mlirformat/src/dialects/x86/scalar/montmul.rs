use super::*;

/// `montmul`（无操作数）
#[mlir::op(
    "x86.montmul",
    asmfmt = "montmul",
    mcfmt = "F3 0F A6 C0"
)]
#[derive(PartialEq)]
pub struct Montmul {
    pub rax: ValueId,
    pub rsi: ValueId,
    #[dtype]
    pub rax_out: Gpr,
    #[dtype]
    pub rdx_out: Gpr,
    #[dtype]
    pub rsi_out: Gpr,
}
