use super::*;

/// `comiss`（寄存器、内存）
#[mlir::op(
    "x86.comiss_rm",
    asmfmt = "comiss $src1:xmm1, $addr:m32",
    mcfmt = "0F 2F /r(src1, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct ComissRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub eflags: Eflags,
}
