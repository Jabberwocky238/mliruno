use super::*;

/// `shr`（内存、写死的操作数）
#[mlir::op(
    "x86.shr_mf",
    asmfmt = "shr $addr:m16, <cl> \
        | shr $addr:m32, <cl> \
        | shr $addr:m64, <cl> \
        | shr $addr:m8, <cl>",
    mcfmt = "66 D3 /5(addr) o16 \
        | D3 /5(addr) o32 \
        | REX.W D3 /5(addr) \
        | D2 /5(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct ShrMf {
    pub cl: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub msize: u16,
    pub enc: EncVariant,
    #[dtype]
    pub eflags: Eflags,
}
