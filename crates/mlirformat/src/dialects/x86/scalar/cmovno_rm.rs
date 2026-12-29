use super::*;

/// `cmovno`（寄存器、内存）
#[mlir::op(
    "x86.cmovno_rm",
    asmfmt = "cmovno $dst:r16, $addr:m16 \
        | cmovno $dst:r32, $addr:m32 \
        | cmovno $dst:r64, $addr:m64",
    mcfmt = "66 0F 41 /r({dst, src1}, addr) o16 \
        | 0F 41 /r({dst, src1}, addr) o32 \
        | REX.W 0F 41 /r({dst, src1}, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct CmovnoRm {
    pub src1: ValueId,
    pub flags: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
