use super::*;

/// `test`（内存、立即数）
#[mlir::op(
    "x86.test_mi",
    asmfmt = "test $addr:m16, $imm:imm16 \
        | test $addr:m32, $imm:imm32 \
        | test $addr:m64, $imm:imm64 \
        | test $addr:m8, $imm:imm8",
    mcfmt = "66 F7 /0(addr) iw(imm) o16 \
        | F7 /0(addr) id(imm) o32 \
        | REX.W F7 /0(addr) id(imm) \
        | F6 /0(addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct TestMi {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub msize: u16,
    pub imm: i64,
    pub enc: EncVariant,
    #[dtype]
    pub eflags: Eflags,
}
