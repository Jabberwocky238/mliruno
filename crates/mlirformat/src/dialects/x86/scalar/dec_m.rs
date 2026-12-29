use super::*;

/// `dec`（内存）
#[mlir::op(
    "x86.dec_m",
    asmfmt = "dec $addr:m16 \
        | lock dec $addr:m16 \
        | dec $addr:m32 \
        | lock dec $addr:m32 \
        | dec $addr:m64 \
        | lock dec $addr:m64 \
        | dec $addr:m8 \
        | lock dec $addr:m8",
    mcfmt = "66 FF /1(addr) o16 \
        | F0 66 FF /1(addr) o16 \
        | FF /1(addr) o32 \
        | F0 FF /1(addr) o32 \
        | REX.W FF /1(addr) \
        | F0 REX.W FF /1(addr) \
        | FE /1(addr) \
        | F0 FE /1(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct DecM {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub msize: u16,
    pub enc: EncVariant,
    #[dtype]
    pub eflags: Eflags,
}
