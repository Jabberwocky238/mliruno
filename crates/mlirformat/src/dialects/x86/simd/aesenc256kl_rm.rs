use super::*;

/// `aesenc256kl`（寄存器、内存）
#[mlir::op(
    "x86.aesenc256kl_rm",
    asmfmt = "aesenc256kl $dst:xmm1, $addr:m",
    mcfmt = "F3 0F 38 DE /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Aesenc256klRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
    #[dtype]
    pub eflags: Eflags,
}
