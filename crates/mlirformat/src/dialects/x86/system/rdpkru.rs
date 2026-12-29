use super::*;

/// `rdpkru`（无操作数）
#[mlir::op(
    "x86.rdpkru",
    asmfmt = "rdpkru",
    mcfmt = "0F 01 EE"
)]
#[derive(PartialEq)]
pub struct Rdpkru {
    pub ecx: ValueId,
    #[dtype]
    pub eax_out: Gpr,
    #[dtype]
    pub edx_out: Gpr,
}
