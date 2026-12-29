use super::*;

/// `ror`（内存、立即数）
#[mlir::op(
    "x86.ror_mi",
    asmfmt = "ror $addr:m16, $imm:imm8 \
        | ror $addr:m32, $imm:imm8 \
        | ror $addr:m64, $imm:imm8 \
        | ror $addr:m8, $imm:imm8",
    mcfmt = "66 C1 /1(addr) ib(imm) o16 \
        | C1 /1(addr) ib(imm) o32 \
        | REX.W C1 /1(addr) ib(imm) \
        | C0 /1(addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct RorMi {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub msize: u16,
    pub imm: i64,
    pub enc: EncVariant,
    #[dtype]
    pub eflags: Eflags,
}
