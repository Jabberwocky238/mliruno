use super::*;

/// `fstp`（内存）
#[mlir::op(
    "x86.fstp_m",
    asmfmt = "fstp $addr:m32 \
        | fstp $addr:m64 \
        | fstp $addr:m80",
    mcfmt = "D9 /3(addr) \
        | DD /3(addr) \
        | DB /7(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct FstpM {
    pub x87: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub msize: u16,
    pub enc: EncVariant,
    #[dtype]
    pub x87_out: X87,
}
