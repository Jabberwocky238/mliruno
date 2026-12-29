use super::*;

/// `cwd`（无操作数）
#[mlir::op(
    "x86.cwd",
    asmfmt = "cwd",
    mcfmt = "66 99 o16"
)]
#[derive(PartialEq)]
pub struct Cwd {
    pub ax: ValueId,
    #[dtype]
    pub ax_out: Gpr,
    #[dtype]
    pub dx_out: Gpr,
}
