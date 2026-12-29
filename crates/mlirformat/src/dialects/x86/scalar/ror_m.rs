use super::*;

/// `ror`（内存）
#[mlir::op(
    "x86.ror_m",
    asmfmt = "ror $addr:m16 \
        | ror $addr:m32 \
        | ror $addr:m64 \
        | ror $addr:m8",
    mcfmt = "66 D1 /1(addr) o16 \
        | D1 /1(addr) o32 \
        | REX.W D1 /1(addr) \
        | D0 /1(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct RorM {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub msize: u16,
    pub enc: EncVariant,
    #[dtype]
    pub eflags: Eflags,
}
