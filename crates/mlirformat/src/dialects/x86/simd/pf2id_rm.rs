use super::*;

/// `pf2id`（寄存器、内存）
#[mlir::op(
    "x86.pf2id_rm",
    asmfmt = "pf2id $dst:mm1, $addr:m64",
    mcfmt = "0F 0F /r(dst, addr) 1D",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Pf2idRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Mmx,
}
