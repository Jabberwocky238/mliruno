use super::*;

/// `rcl`（内存、写死的操作数）
#[mlir::op(
    "x86.rcl_mf",
    asmfmt = "rcl $addr:m16, <cl> \
        | rcl $addr:m32, <cl> \
        | rcl $addr:m64, <cl> \
        | rcl $addr:m8, <cl>",
    mcfmt = "66 D3 /2(addr) o16 \
        | D3 /2(addr) o32 \
        | REX.W D3 /2(addr) \
        | D2 /2(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct RclMf {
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
