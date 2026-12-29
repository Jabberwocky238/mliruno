use super::*;

/// `pi2fd`（寄存器、内存）
#[mlir::op(
    "x86.pi2fd_rm",
    asmfmt = "pi2fd $dst:mm1, $addr:m64",
    mcfmt = "0F 0F /r(dst, addr) 0D",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Pi2fdRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Mmx,
}
