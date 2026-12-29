use super::*;

/// `cmove`（寄存器、内存）
#[mlir::op(
    "x86.cmove_rm",
    asmfmt = "cmove $dst:r16, $addr:m16 \
        | cmove $dst:r32, $addr:m32 \
        | cmove $dst:r64, $addr:m64",
    mcfmt = "66 0F 44 /r({dst, src1}, addr) o16 \
        | 0F 44 /r({dst, src1}, addr) o32 \
        | REX.W 0F 44 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct CmoveRm {
    pub src1: ValueId,
    pub flags: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
