use super::*;

/// `rdpru`（无操作数）
#[mlir::op(
    "x86.rdpru",
    asmfmt = "rdpru",
    mcfmt = "0F 01 FD"
)]
#[derive(PartialEq)]
pub struct Rdpru {
    pub ecx: ValueId,
    #[dtype]
    pub eax_out: Gpr,
    #[dtype]
    pub edx_out: Gpr,
}
