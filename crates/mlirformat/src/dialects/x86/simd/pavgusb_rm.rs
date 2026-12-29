use super::*;

/// `pavgusb`（寄存器、内存）
#[mlir::op(
    "x86.pavgusb_rm",
    asmfmt = "pavgusb $dst:mm1, $addr:m64",
    mcfmt = "0F 0F /r({dst, src1}, addr) BF",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PavgusbRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Mmx,
}
