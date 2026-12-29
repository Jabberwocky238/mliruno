use super::*;

/// `leave`（无操作数）
#[mlir::op(
    "x86.leave",
    asmfmt = "leave",
    mcfmt = "C9"
)]
#[derive(PartialEq)]
pub struct Leave64 {
    pub rbp: ValueId,
    pub rsp: ValueId,
    #[dtype]
    pub rbp_out: Gpr,
    #[dtype]
    pub rsp_out: Gpr,
}
