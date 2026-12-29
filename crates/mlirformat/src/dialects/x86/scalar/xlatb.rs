use super::*;

/// `xlatb`（无操作数）
#[mlir::op(
    "x86.xlatb",
    asmfmt = "xlatb",
    mcfmt = "D7"
)]
#[derive(PartialEq)]
pub struct Xlatb {
    pub al: ValueId,
    pub ebx: ValueId,
    #[dtype]
    pub al_out: Gpr,
}
