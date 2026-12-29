use super::*;

/// `sar`（内存）
#[mlir::op(
    "x86.sar_m",
    asmfmt = "sar $addr:m16 \
        | sar $addr:m32 \
        | sar $addr:m64 \
        | sar $addr:m8",
    mcfmt = "66 D1 /7(addr) o16 \
        | D1 /7(addr) o32 \
        | REX.W D1 /7(addr) \
        | D0 /7(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct SarM {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub msize: u16,
    pub enc: EncVariant,
    #[dtype]
    pub eflags: Eflags,
}
