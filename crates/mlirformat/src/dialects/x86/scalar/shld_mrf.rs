use super::*;

/// `shld`（内存、寄存器、写死的操作数）
#[mlir::op(
    "x86.shld_mrf",
    asmfmt = "shld $addr:m16, $src1:r16, <cl> \
        | shld $addr:m32, $src1:r32, <cl> \
        | shld $addr:m64, $src1:r64, <cl>",
    mcfmt = "66 0F A5 /r(src1, addr) o16 \
        | 0F A5 /r(src1, addr) o32 \
        | REX.W 0F A5 /r(src1, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct ShldMrf {
    pub src1: ValueId,
    pub cl: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub eflags: Eflags,
}
