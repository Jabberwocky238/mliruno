use super::*;

/// `erets`（无操作数）
#[mlir::op(
    "x86.erets",
    asmfmt = "erets",
    mcfmt = "F2 0F 01 CA"
)]
#[derive(PartialEq)]
pub struct Erets {
    #[dtype]
    pub rsp_out: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
