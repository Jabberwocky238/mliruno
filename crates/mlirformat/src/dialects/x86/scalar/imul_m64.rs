use super::*;

/// `imul`（内存）
#[mlir::op(
    "x86.imul_m64",
    asmfmt = "imul $addr:m64",
    mcfmt = "REX.W F7 /5(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct ImulM64 {
    pub rax: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub rax_out: Gpr,
    #[dtype]
    pub rdx_out: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
