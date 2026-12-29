use super::*;

/// `ljmp`（内存）
#[mlir::op(
    "x86.ljmp_m",
    asmfmt = "ljmp $addr:m \
        | ljmp $addr:m \
        | ljmp $addr:m",
    mcfmt = "66 FF /5(addr) o16 \
        | FF /5(addr) o32 \
        | REX.W FF /5(addr)",
    traits(AttrSizedOperandSegments, IsTerminator)
)]
#[derive(PartialEq)]
pub struct LjmpM {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
}
