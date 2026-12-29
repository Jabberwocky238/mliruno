use super::*;

/// `shl`（内存、写死的操作数）
#[mlir::op(
    "x86.shl_mf",
    asmfmt = "shl $addr:m16, <cl> \
        | shl $addr:m32, <cl> \
        | shl $addr:m64, <cl> \
        | shl $addr:m8, <cl>",
    mcfmt = "66 D3 /4(addr) o16 \
        | D3 /4(addr) o32 \
        | REX.W D3 /4(addr) \
        | D2 /4(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct ShlMf {
    pub cl: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub msize: u16,
    pub enc: EncVariant,
    #[dtype]
    pub eflags: Eflags,
}
