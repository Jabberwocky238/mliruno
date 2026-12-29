use super::*;

/// `pcmpistri`（寄存器、内存、立即数）
#[mlir::op(
    "x86.pcmpistri_rmi",
    asmfmt = "pcmpistri $src1:xmm1, $addr:m128, $imm:imm8",
    mcfmt = "66 0F 3A 63 /r(src1, addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PcmpistriRmi {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub imm: i64,
    #[dtype]
    pub ecx_out: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
