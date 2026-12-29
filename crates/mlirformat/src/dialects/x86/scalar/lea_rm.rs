use super::*;

/// `lea`（寄存器、内存）
#[mlir::op(
    "x86.lea_rm",
    asmfmt = "lea $dst:r16, $addr:m \
        | lea $dst:r32, $addr:m \
        | lea $dst:r32, $addr:m \
        | lea $dst:r64, $addr:m",
    mcfmt = "w16: 66 8D /r({dst, src1}, addr) o16 \
        | w32: 8D /r(dst, addr) o32 N.E. \
        | w32: 8D /r(dst, addr) o32 \
        | w64: REX.W 8D /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct LeaRm {
    pub src1: Option<ValueId>,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    pub width: OpWidth,
    #[dtype]
    pub dst: Gpr,
}
