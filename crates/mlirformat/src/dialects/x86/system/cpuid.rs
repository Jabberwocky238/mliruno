use super::*;

/// `cpuid`（无操作数）
#[mlir::op(
    "x86.cpuid",
    asmfmt = "cpuid",
    mcfmt = "0F A2"
)]
#[derive(PartialEq)]
pub struct Cpuid {
    pub eax: ValueId,
    pub ecx: ValueId,
    #[dtype]
    pub eax_out: Gpr,
    #[dtype]
    pub ebx_out: Gpr,
    #[dtype]
    pub ecx_out: Gpr,
    #[dtype]
    pub edx_out: Gpr,
}
