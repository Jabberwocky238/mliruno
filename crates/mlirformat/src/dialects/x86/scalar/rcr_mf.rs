use super::*;

/// `rcr`（内存、写死的操作数）
#[mlir::op(
    "x86.rcr_mf",
    asmfmt = "rcr $addr:m16, <cl> \
        | rcr $addr:m32, <cl> \
        | rcr $addr:m64, <cl> \
        | rcr $addr:m8, <cl>",
    mcfmt = "66 D3 /3(addr) o16 \
        | D3 /3(addr) o32 \
        | REX.W D3 /3(addr) \
        | D2 /3(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct RcrMf {
    pub cl: ValueId,
    pub flags: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub msize: u16,
    pub enc: EncVariant,
    #[dtype]
    pub eflags: Eflags,
}
