use super::*;

/// `pushaw`（无操作数）
#[mlir::op(
    "x86.pushaw",
    asmfmt = "pushaw",
    mcfmt = "66 60 o16 N.E."
)]
#[derive(PartialEq)]
pub struct Pushaw {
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
