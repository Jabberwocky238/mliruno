use super::*;

/// `not`（内存）
#[mlir::op(
    "x86.not_m",
    asmfmt = "not $addr:m16 \
        | lock not $addr:m16 \
        | not $addr:m32 \
        | lock not $addr:m32 \
        | not $addr:m64 \
        | lock not $addr:m64 \
        | not $addr:m8 \
        | lock not $addr:m8",
    mcfmt = "66 F7 /2(addr) o16 \
        | F0 66 F7 /2(addr) o16 \
        | F7 /2(addr) o32 \
        | F0 F7 /2(addr) o32 \
        | REX.W F7 /2(addr) \
        | F0 REX.W F7 /2(addr) \
        | F6 /2(addr) \
        | F0 F6 /2(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct NotM {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub msize: u16,
    pub enc: EncVariant,
}
