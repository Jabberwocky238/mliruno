use super::*;

/// `sar`（内存、写死的操作数）
#[mlir::op(
    "x86.sar_mf",
    asmfmt = "sar $addr:m16, <cl> \
        | sar $addr:m32, <cl> \
        | sar $addr:m64, <cl> \
        | sar $addr:m8, <cl>",
    mcfmt = "66 D3 /7(addr) o16 \
        | D3 /7(addr) o32 \
        | REX.W D3 /7(addr) \
        | D2 /7(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct SarMf {
    pub cl: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub msize: u16,
    pub enc: EncVariant,
    #[dtype]
    pub eflags: Eflags,
}
