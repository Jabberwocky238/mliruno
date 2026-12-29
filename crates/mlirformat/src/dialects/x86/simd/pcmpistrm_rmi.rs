use super::*;

/// `pcmpistrm`（寄存器、内存、立即数）
#[mlir::op(
    "x86.pcmpistrm_rmi",
    asmfmt = "pcmpistrm $src1:xmm1, $addr:m128, $imm:imm8",
    mcfmt = "66 0F 3A 62 /r(src1, addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PcmpistrmRmi {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub imm: i64,
    #[dtype]
    pub xmm0_out: Vreg,
    #[dtype]
    pub eflags: Eflags,
}
