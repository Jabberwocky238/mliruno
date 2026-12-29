use super::*;

/// `salc`（无操作数）
#[mlir::op(
    "x86.salc",
    asmfmt = "salc",
    mcfmt = "D6 N.E."
)]
#[derive(PartialEq)]
pub struct Salc {
    pub flags: ValueId,
    #[dtype]
    pub al_out: Gpr,
}
