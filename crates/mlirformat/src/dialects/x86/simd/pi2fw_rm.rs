use super::*;

/// `pi2fw`（寄存器、内存）
#[mlir::op(
    "x86.pi2fw_rm",
    asmfmt = "pi2fw $dst:mm1, $addr:m64",
    mcfmt = "0F 0F /r(dst, addr) 0C",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct Pi2fwRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Mmx,
}
