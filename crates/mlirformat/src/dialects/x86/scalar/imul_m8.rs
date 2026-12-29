use super::*;

/// `imul`（内存）
#[mlir::op(
    "x86.imul_m8",
    asmfmt = "imul $addr:m8",
    mcfmt = "F6 /5(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct ImulM8 {
    pub al: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub al_out: Gpr,
    #[dtype]
    pub ax_out: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
