use super::*;

/// `pshufw`（寄存器、内存、立即数）
#[mlir::op(
    "x86.pshufw_rmi",
    asmfmt = "pshufw $dst:mm1, $addr:m64, $imm:imm8",
    mcfmt = "0F 70 /r(dst, addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PshufwRmi {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub imm: i64,
    #[dtype]
    pub dst: Mmx,
}
