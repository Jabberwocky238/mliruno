use super::*;

/// `pavgusb`（寄存器、寄存器）
#[mlir::op(
    "x86.pavgusb_rr",
    asmfmt = "pavgusb $dst:mm1, $src2:mm2",
    mcfmt = "0F 0F /r({dst, src1}, src2) BF"
)]
#[derive(PartialEq)]
pub struct PavgusbRr {
    pub src1: ValueId,
    pub src2: ValueId,
    #[dtype]
    pub dst: Mmx,
}
