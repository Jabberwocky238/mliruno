use super::*;

/// `rcr`（内存）
#[mlir::op(
    "x86.rcr_m",
    asmfmt = "rcr $addr:m16 \
        | rcr $addr:m32 \
        | rcr $addr:m64 \
        | rcr $addr:m8",
    mcfmt = "66 D1 /3(addr) o16 \
        | D1 /3(addr) o32 \
        | REX.W D1 /3(addr) \
        | D0 /3(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct RcrM {
    pub flags: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub msize: u16,
    pub enc: EncVariant,
    #[dtype]
    pub eflags: Eflags,
}
