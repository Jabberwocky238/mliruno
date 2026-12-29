use super::*;

/// `popal`（无操作数）
#[mlir::op(
    "x86.popal",
    asmfmt = "popal",
    mcfmt = "61 o32 N.E."
)]
#[derive(PartialEq)]
pub struct Popal {
    pub esp: ValueId,
    #[dtype]
    pub edi_out: Gpr,
    #[dtype]
    pub esi_out: Gpr,
    #[dtype]
    pub ebp_out: Gpr,
    #[dtype]
    pub ebx_out: Gpr,
    #[dtype]
    pub edx_out: Gpr,
    #[dtype]
    pub ecx_out: Gpr,
    #[dtype]
    pub eax_out: Gpr,
    #[dtype]
    pub esp_out: Gpr,
}
