use super::*;

/// `inc`（内存）
#[mlir::op(
    "x86.inc_m",
    asmfmt = "inc $addr:m16 \
        | lock inc $addr:m16 \
        | inc $addr:m32 \
        | lock inc $addr:m32 \
        | inc $addr:m64 \
        | lock inc $addr:m64 \
        | inc $addr:m8 \
        | lock inc $addr:m8",
    mcfmt = "66 FF /0(addr) o16 \
        | F0 66 FF /0(addr) o16 \
        | FF /0(addr) o32 \
        | F0 FF /0(addr) o32 \
        | REX.W FF /0(addr) \
        | F0 REX.W FF /0(addr) \
        | FE /0(addr) \
        | F0 FE /0(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct IncM {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub msize: u16,
    pub enc: EncVariant,
    #[dtype]
    pub eflags: Eflags,
}
