use super::*;

/// `shr`（内存）
#[mlir::op(
    "x86.shr_m",
    asmfmt = "shr $addr:m16 \
        | shr $addr:m32 \
        | shr $addr:m64 \
        | shr $addr:m8",
    mcfmt = "66 D1 /5(addr) o16 \
        | D1 /5(addr) o32 \
        | REX.W D1 /5(addr) \
        | D0 /5(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct ShrM {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub msize: u16,
    pub enc: EncVariant,
    #[dtype]
    pub eflags: Eflags,
}
