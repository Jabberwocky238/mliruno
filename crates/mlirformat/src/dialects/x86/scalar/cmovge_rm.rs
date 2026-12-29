use super::*;

/// `cmovge`（寄存器、内存）
#[mlir::op(
    "x86.cmovge_rm",
    asmfmt = "cmovge $dst:r16, $addr:m16 \
        | cmovge $dst:r32, $addr:m32 \
        | cmovge $dst:r64, $addr:m64",
    mcfmt = "66 0F 4D /r({dst, src1}, addr) o16 \
        | 0F 4D /r({dst, src1}, addr) o32 \
        | REX.W 0F 4D /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct CmovgeRm {
    pub src1: ValueId,
    pub flags: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
