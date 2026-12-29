use super::*;

/// `cmp`（内存、立即数）
#[mlir::op(
    "x86.cmp_mi",
    asmfmt = "cmp $addr:m16, $imm:imm16 \
        | cmp $addr:m16, $imm:imm16 \
        | cmp $addr:m32, $imm:imm32 \
        | cmp $addr:m32, $imm:imm32 \
        | cmp $addr:m64, $imm:imm64 \
        | cmp $addr:m64, $imm:imm64 \
        | cmp $addr:m8, $imm:imm8 \
        | cmp $addr:m8, $imm:imm8",
    mcfmt = "66 81 /7(addr) iw(imm) o16 \
        | 66 83 /7(addr) ib(imm) o16 \
        | 81 /7(addr) id(imm) o32 \
        | 83 /7(addr) ib(imm) o32 \
        | REX.W 81 /7(addr) id(imm) \
        | REX.W 83 /7(addr) ib(imm) \
        | 80 /7(addr) ib(imm) \
        | 82 /7(addr) ib(imm) N.E.",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct CmpMi {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub msize: u16,
    pub imm: i64,
    pub enc: EncVariant,
    #[dtype]
    pub eflags: Eflags,
}
