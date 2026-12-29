use super::*;

/// `ucomiss`（寄存器、内存）
#[mlir::op(
    "x86.ucomiss_rm",
    asmfmt = "ucomiss $src1:xmm1, $addr:m32",
    mcfmt = "0F 2E /r(src1, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct UcomissRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub eflags: Eflags,
}
