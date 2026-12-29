use super::*;

/// `fnstsw`（写死的操作数）
#[mlir::op(
    "x86.fnstsw_f",
    asmfmt = "fnstsw <ax>",
    mcfmt = "DF E0"
)]
#[derive(PartialEq)]
pub struct FnstswF {
    pub x87: ValueId,
    #[dtype]
    pub ax_out: Gpr,
    #[dtype]
    pub x87_out: X87,
}
