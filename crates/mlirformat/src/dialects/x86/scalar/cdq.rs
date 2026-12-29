use super::*;

/// `cdq`（无操作数）
#[mlir::op(
    "x86.cdq",
    asmfmt = "cdq",
    mcfmt = "99 o32"
)]
#[derive(PartialEq)]
pub struct Cdq {
    pub eax: ValueId,
    #[dtype]
    pub eax_out: Gpr,
    #[dtype]
    pub edx_out: Gpr,
}
