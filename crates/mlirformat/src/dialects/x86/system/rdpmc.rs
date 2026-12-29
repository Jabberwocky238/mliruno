use super::*;

/// `rdpmc`（无操作数）
#[mlir::op(
    "x86.rdpmc",
    asmfmt = "rdpmc",
    mcfmt = "0F 33"
)]
#[derive(PartialEq)]
pub struct Rdpmc {
    pub ecx: ValueId,
    #[dtype]
    pub rax_out: Gpr,
    #[dtype]
    pub rdx_out: Gpr,
}
