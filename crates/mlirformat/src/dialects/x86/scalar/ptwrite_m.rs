use super::*;

/// `ptwrite`（内存）
#[mlir::op(
    "x86.ptwrite_m",
    asmfmt = "ptwrite $addr:m64 \
        | ptwrite $addr:m32",
    mcfmt = "F3 REX.W 0F AE /4(addr) \
        | F3 0F AE /4(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PtwriteM {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub msize: u16,
    pub enc: EncVariant,
}
