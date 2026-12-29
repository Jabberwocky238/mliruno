use super::*;

/// `sar`（内存、立即数）
#[mlir::op(
    "x86.sar_mi",
    asmfmt = "sar $addr:m16, $imm:imm8 \
        | sar $addr:m32, $imm:imm8 \
        | sar $addr:m64, $imm:imm8 \
        | sar $addr:m8, $imm:imm8",
    mcfmt = "66 C1 /7(addr) ib(imm) o16 \
        | C1 /7(addr) ib(imm) o32 \
        | REX.W C1 /7(addr) ib(imm) \
        | C0 /7(addr) ib(imm)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct SarMi {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub msize: u16,
    pub imm: i64,
    pub enc: EncVariant,
    #[dtype]
    pub eflags: Eflags,
}
