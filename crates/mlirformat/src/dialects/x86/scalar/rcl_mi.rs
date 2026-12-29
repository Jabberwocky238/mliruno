use super::*;

/// `rcl`（内存、立即数）
#[mlir::op(
    "x86.rcl_mi",
    asmfmt = "rcl $addr:m16, $imm:imm8 \
        | rcl $addr:m32, $imm:imm8 \
        | rcl $addr:m64, $imm:imm8 \
        | rcl $addr:m8, $imm:imm8",
    mcfmt = "66 C1 /2(addr) ib(imm) o16 \
        | C1 /2(addr) ib(imm) o32 \
        | REX.W C1 /2(addr) ib(imm) \
        | C0 /2(addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct RclMi {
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
