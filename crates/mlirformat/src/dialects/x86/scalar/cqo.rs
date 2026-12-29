use super::*;

/// `cqo`（无操作数）
#[mlir::op(
    "x86.cqo",
    asmfmt = "cqo",
    mcfmt = "REX.W 99"
)]
#[derive(PartialEq)]
pub struct Cqo {
    pub rax: ValueId,
    #[dtype]
    pub rax_out: Gpr,
    #[dtype]
    pub rdx_out: Gpr,
}
