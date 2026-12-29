use super::*;

/// `aesdec128kl`（寄存器、内存）
#[mlir::op(
    "x86.aesdec128kl_rm",
    asmfmt = "aesdec128kl $dst:xmm1, $addr:m",
    mcfmt = "F3 0F 38 DD /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Aesdec128klRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
    #[dtype]
    pub eflags: Eflags,
}
