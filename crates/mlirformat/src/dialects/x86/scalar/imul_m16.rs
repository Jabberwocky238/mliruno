use super::*;

/// `imul`（内存）
#[mlir::op(
    "x86.imul_m16",
    asmfmt = "imul $addr:m16",
    mcfmt = "66 F7 /5(addr) o16",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct ImulM16 {
    pub ax: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub ax_out: Gpr,
    #[dtype]
    pub dx_out: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
