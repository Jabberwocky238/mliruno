use super::*;

/// `cmpps`（寄存器、内存、立即数）
#[mlir::op(
    "x86.cmpps_rmi",
    asmfmt = "cmpps $dst:xmm1, $addr:m128, $imm:imm8",
    mcfmt = "0F C2 /r({dst, src1}, addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct CmppsRmi {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub imm: i64,
    #[dtype]
    pub dst: Vreg,
}
