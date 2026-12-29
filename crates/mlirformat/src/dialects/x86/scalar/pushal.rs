use super::*;

/// `pushal`（无操作数）
#[mlir::op(
    "x86.pushal",
    asmfmt = "pushal",
    mcfmt = "60 o32 N.E."
)]
#[derive(PartialEq)]
pub struct Pushal {
    pub edi: ValueId,
    pub esi: ValueId,
    pub ebp: ValueId,
    pub ebx: ValueId,
    pub edx: ValueId,
    pub ecx: ValueId,
    pub eax: ValueId,
    pub esp: ValueId,
    #[dtype]
    pub esp_out: Gpr,
}
