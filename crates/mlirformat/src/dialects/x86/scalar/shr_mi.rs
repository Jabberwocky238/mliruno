use super::*;

/// `shr`（内存、立即数）
#[mlir::op(
    "x86.shr_mi",
    asmfmt = "shr $addr:m16, $imm:imm8 \
        | shr $addr:m32, $imm:imm8 \
        | shr $addr:m64, $imm:imm8 \
        | shr $addr:m8, $imm:imm8",
    mcfmt = "66 C1 /5(addr) ib(imm) o16 \
        | C1 /5(addr) ib(imm) o32 \
        | REX.W C1 /5(addr) ib(imm) \
        | C0 /5(addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct ShrMi {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub msize: u16,
    pub imm: i64,
    pub enc: EncVariant,
    #[dtype]
    pub eflags: Eflags,
}
