use super::*;

/// `bt`（内存、立即数）
#[mlir::op(
    "x86.bt_mi",
    asmfmt = "bt $addr:m16, $imm:imm8 \
        | bt $addr:m32, $imm:imm8 \
        | bt $addr:m64, $imm:imm8",
    mcfmt = "66 0F BA /4(addr) ib(imm) o16 \
        | 0F BA /4(addr) ib(imm) o32 \
        | REX.W 0F BA /4(addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct BtMi {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub msize: u16,
    pub imm: i64,
    pub enc: EncVariant,
    #[dtype]
    pub eflags: Eflags,
}
