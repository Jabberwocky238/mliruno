use super::*;

/// `ror`（内存、写死的操作数）
#[mlir::op(
    "x86.ror_mf",
    asmfmt = "ror $addr:m16, <cl> \
        | ror $addr:m32, <cl> \
        | ror $addr:m64, <cl> \
        | ror $addr:m8, <cl>",
    mcfmt = "66 D3 /1(addr) o16 \
        | D3 /1(addr) o32 \
        | REX.W D3 /1(addr) \
        | D2 /1(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct RorMf {
    pub cl: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub msize: u16,
    pub enc: EncVariant,
    #[dtype]
    pub eflags: Eflags,
}
