use super::*;

/// `rcr`（内存、立即数）
#[mlir::op(
    "x86.rcr_mi",
    asmfmt = "rcr $addr:m16, $imm:imm8 \
        | rcr $addr:m32, $imm:imm8 \
        | rcr $addr:m64, $imm:imm8 \
        | rcr $addr:m8, $imm:imm8",
    mcfmt = "66 C1 /3(addr) ib(imm) o16 \
        | C1 /3(addr) ib(imm) o32 \
        | REX.W C1 /3(addr) ib(imm) \
        | C0 /3(addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct RcrMi {
    pub flags: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub msize: u16,
    pub imm: i64,
    pub enc: EncVariant,
    #[dtype]
    pub eflags: Eflags,
}
