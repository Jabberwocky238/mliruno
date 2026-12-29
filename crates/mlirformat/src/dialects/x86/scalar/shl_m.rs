use super::*;

/// `shl`（内存）
#[mlir::op(
    "x86.shl_m",
    asmfmt = "shl $addr:m16 \
        | shl $addr:m32 \
        | shl $addr:m64 \
        | shl $addr:m8",
    mcfmt = "66 D1 /4(addr) o16 \
        | D1 /4(addr) o32 \
        | REX.W D1 /4(addr) \
        | D0 /4(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct ShlM {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub msize: u16,
    pub enc: EncVariant,
    #[dtype]
    pub eflags: Eflags,
}
