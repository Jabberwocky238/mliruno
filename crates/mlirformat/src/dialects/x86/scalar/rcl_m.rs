use super::*;

/// `rcl`（内存）
#[mlir::op(
    "x86.rcl_m",
    asmfmt = "rcl $addr:m16 \
        | rcl $addr:m32 \
        | rcl $addr:m64 \
        | rcl $addr:m8",
    mcfmt = "66 D1 /2(addr) o16 \
        | D1 /2(addr) o32 \
        | REX.W D1 /2(addr) \
        | D0 /2(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct RclM {
    pub flags: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub msize: u16,
    pub enc: EncVariant,
    #[dtype]
    pub eflags: Eflags,
}
