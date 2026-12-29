use super::*;

/// `cmovb`（寄存器、内存）
#[mlir::op(
    "x86.cmovb_rm",
    asmfmt = "cmovb $dst:r16, $addr:m16 \
        | cmovb $dst:r32, $addr:m32 \
        | cmovb $dst:r64, $addr:m64",
    mcfmt = "66 0F 42 /r({dst, src1}, addr) o16 \
        | 0F 42 /r({dst, src1}, addr) o32 \
        | REX.W 0F 42 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct CmovbRm {
    pub src1: ValueId,
    pub flags: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
