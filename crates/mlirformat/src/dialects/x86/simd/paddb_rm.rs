use super::*;

/// `paddb`（寄存器、内存）
#[mlir::op(
    "x86.paddb_rm",
    asmfmt = "paddb $dst:xmm1, $addr:m128",
    mcfmt = "66 0F FC /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PaddbRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Vreg,
}
