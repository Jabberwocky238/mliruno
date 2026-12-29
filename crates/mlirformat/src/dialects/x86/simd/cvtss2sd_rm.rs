use super::*;

/// `cvtss2sd`（寄存器、内存）
#[mlir::op(
    "x86.cvtss2sd_rm",
    asmfmt = "cvtss2sd $dst:xmm1, $addr:m32",
    mcfmt = "F3 0F 5A /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Cvtss2sdRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
