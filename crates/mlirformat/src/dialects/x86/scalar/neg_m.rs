use super::*;

/// `neg`（内存）
#[mlir::op(
    "x86.neg_m",
    asmfmt = "neg $addr:m16 \
        | lock neg $addr:m16 \
        | neg $addr:m32 \
        | lock neg $addr:m32 \
        | neg $addr:m64 \
        | lock neg $addr:m64 \
        | neg $addr:m8 \
        | lock neg $addr:m8",
    mcfmt = "66 F7 /3(addr) o16 \
        | F0 66 F7 /3(addr) o16 \
        | F7 /3(addr) o32 \
        | F0 F7 /3(addr) o32 \
        | REX.W F7 /3(addr) \
        | F0 REX.W F7 /3(addr) \
        | F6 /3(addr) \
        | F0 F6 /3(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct NegM {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub msize: u16,
    pub enc: EncVariant,
    #[dtype]
    pub eflags: Eflags,
}
