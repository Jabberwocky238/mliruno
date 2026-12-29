use super::*;

/// `pf2iw`（寄存器、内存）
#[mlir::op(
    "x86.pf2iw_rm",
    asmfmt = "pf2iw $dst:mm1, $addr:m64",
    mcfmt = "0F 0F /r(dst, addr) 1C",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Pf2iwRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Mmx,
}
