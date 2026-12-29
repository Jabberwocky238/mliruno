use super::*;

/// `cdqe`（无操作数）
#[mlir::op(
    "x86.cdqe",
    asmfmt = "cdqe",
    mcfmt = "REX.W 98"
)]
#[derive(PartialEq)]
pub struct Cdqe {
    pub eax: ValueId,
    #[dtype]
    pub rax_out: Gpr,
}
