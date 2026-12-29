use super::*;

/// `les`（寄存器、内存）
#[mlir::op(
    "x86.les_rm",
    asmfmt = "les $dst:r16, $addr:m \
        | les $dst:r32, $addr:m",
    mcfmt = "w16: 66 C4 /r({dst, src1}, addr) o16 N.E. \
        | w32: C4 /r(dst, addr) o32 N.E.",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct LesRm {
    pub src1: Option<ValueId>,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    pub width: OpWidth,
    #[dtype]
    pub dst: Gpr,
}
