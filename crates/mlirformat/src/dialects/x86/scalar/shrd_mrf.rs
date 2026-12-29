use super::*;

/// `shrd`（内存、寄存器、写死的操作数）
#[mlir::op(
    "x86.shrd_mrf",
    asmfmt = "shrd $addr:m16, $src1:r16, <cl> \
        | shrd $addr:m32, $src1:r32, <cl> \
        | shrd $addr:m64, $src1:r64, <cl>",
    mcfmt = "66 0F AD /r(src1, addr) o16 \
        | 0F AD /r(src1, addr) o32 \
        | REX.W 0F AD /r(src1, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct ShrdMrf {
    pub src1: ValueId,
    pub cl: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub eflags: Eflags,
}
