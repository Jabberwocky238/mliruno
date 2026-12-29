use super::*;

/// `paddb`（MMX 寄存器、内存）
#[mlir::op(
    "x86.paddb_xm",
    asmfmt = "paddb $dst:mm1, $addr:m64",
    mcfmt = "0F FC /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PaddbXm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Mmx,
}
