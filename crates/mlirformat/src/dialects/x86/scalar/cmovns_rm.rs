use super::*;

/// `cmovns`（寄存器、内存）
#[mlir::op(
    "x86.cmovns_rm",
    asmfmt = "cmovns $dst:r16, $addr:m16 \
        | cmovns $dst:r32, $addr:m32 \
        | cmovns $dst:r64, $addr:m64",
    mcfmt = "66 0F 49 /r({dst, src1}, addr) o16 \
        | 0F 49 /r({dst, src1}, addr) o32 \
        | REX.W 0F 49 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct CmovnsRm {
    pub src1: ValueId,
    pub flags: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
