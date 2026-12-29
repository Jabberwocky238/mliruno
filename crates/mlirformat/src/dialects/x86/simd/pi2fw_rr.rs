use super::*;

/// `pi2fw`（寄存器、寄存器）
#[mlir::op(
    "x86.pi2fw_rr",
    asmfmt = "pi2fw $dst:mm1, $src1:mm2",
    mcfmt = "0F 0F /r(dst, src1) 0C"
)]
#[derive(PartialEq)]
pub struct Pi2fwRr {
    pub src1: ValueId,
    #[dtype]
    pub dst: Mmx,
}
