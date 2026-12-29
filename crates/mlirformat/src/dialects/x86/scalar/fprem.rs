use super::*;

/// `fprem`（无操作数）
#[mlir::op(
    "x86.fprem",
    asmfmt = "fprem",
    mcfmt = "D9 F8"
)]
#[derive(PartialEq)]
pub struct Fprem {
    pub x87: ValueId,
    #[dtype]
    pub x87_out: X87,
}
