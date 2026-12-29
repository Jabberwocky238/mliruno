use super::*;

/// `xgetbv`（无操作数）
#[mlir::op(
    "x86.xgetbv",
    asmfmt = "xgetbv",
    mcfmt = "0F 01 D0"
)]
#[derive(PartialEq)]
pub struct Xgetbv {
    pub ecx: ValueId,
    #[dtype]
    pub edx_out: Gpr,
    #[dtype]
    pub eax_out: Gpr,
}
