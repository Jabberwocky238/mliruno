use super::*;

/// `cmovle`（寄存器、内存）
#[mlir::op(
    "x86.cmovle_rm",
    asmfmt = "cmovle $dst:r16, $addr:m16 \
        | cmovle $dst:r32, $addr:m32 \
        | cmovle $dst:r64, $addr:m64",
    mcfmt = "66 0F 4E /r({dst, src1}, addr) o16 \
        | 0F 4E /r({dst, src1}, addr) o32 \
        | REX.W 0F 4E /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct CmovleRm {
    pub src1: ValueId,
    pub flags: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
