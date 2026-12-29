use super::*;

/// `popaw`（无操作数）
#[mlir::op(
    "x86.popaw",
    asmfmt = "popaw",
    mcfmt = "66 61 o16 N.E."
)]
#[derive(PartialEq)]
pub struct Popaw {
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
