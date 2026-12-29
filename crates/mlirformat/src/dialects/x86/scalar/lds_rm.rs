use super::*;

/// `lds`（寄存器、内存）
#[mlir::op(
    "x86.lds_rm",
    asmfmt = "lds $dst:r16, $addr:m \
        | lds $dst:r32, $addr:m",
    mcfmt = "w16: 66 C5 /r({dst, src1}, addr) o16 N.E. \
        | w32: C5 /r(dst, addr) o32 N.E.",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct LdsRm {
    pub src1: Option<ValueId>,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    pub width: OpWidth,
    #[dtype]
    pub dst: Gpr,
}
