use super::*;

/// `fld`（内存）
#[mlir::op(
    "x86.fld_m",
    asmfmt = "fld $addr:m32 \
        | fld $addr:m64 \
        | fld $addr:m80",
    mcfmt = "D9 /0(addr) \
        | DD /0(addr) \
        | DB /5(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct FldM {
    pub x87: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub msize: u16,
    pub enc: EncVariant,
    #[dtype]
    pub x87_out: X87,
}
