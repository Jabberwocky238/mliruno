use super::*;

/// `ftst`（无操作数）
#[mlir::op(
    "x86.ftst",
    asmfmt = "ftst",
    mcfmt = "D9 E4"
)]
#[derive(PartialEq)]
pub struct Ftst {
    pub x87: ValueId,
    #[dtype]
    pub x87_out: X87,
}
