use super::*;

/// `bound`（寄存器、内存）
#[mlir::op(
    "x86.bound_rm",
    asmfmt = "bound $dst:r16, $addr:m16 \
        | bound $dst:r32, $addr:m32",
    mcfmt = "w16: 66 62 /r({dst, src1}, addr) o16 N.E. \
        | w32: 62 /r(dst, addr) o32 N.E.",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct BoundRm {
    pub src1: Option<ValueId>,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    pub width: OpWidth,
    #[dtype]
    pub dst: Gpr,
}
