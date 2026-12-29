use super::*;

/// `comisd`（寄存器、内存）
#[mlir::op(
    "x86.comisd_rm",
    asmfmt = "comisd $src1:xmm1, $addr:m64",
    mcfmt = "66 0F 2F /r(src1, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct ComisdRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub eflags: Eflags,
}
