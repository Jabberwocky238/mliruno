use super::*;

/// `dppd`（寄存器、内存、立即数）
#[mlir::op(
    "x86.dppd_rmi",
    asmfmt = "dppd $dst:xmm1, $addr:m128, $imm:imm8",
    mcfmt = "66 0F 3A 41 /r({dst, src1}, addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct DppdRmi {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub imm: i64,
    #[dtype]
    pub dst: Vreg,
}
