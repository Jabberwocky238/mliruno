use super::*;

/// `ctestae`（内存、立即数）
#[mlir::op(
    "x86.ctestae_mi",
    asmfmt = "ctestae {dfv} $addr:m16, $imm:imm16 \
        | ctestae {dfv} $addr:m32, $imm:imm32 \
        | ctestae {dfv} $addr:m64, $imm:imm64 \
        | ctestae {dfv} $addr:m8, $imm:imm8",
    mcfmt = "EVEX.128.66.MAP4.W0.SC3 F7 /0(addr) iw(imm) disp8*1 \
        | EVEX.128.MAP4.W0.SC3 F7 /0(addr) id(imm) disp8*1 \
        | EVEX.128.MAP4.W1.SC3 F7 /0(addr) id(imm) disp8*1 \
        | EVEX.128.MAP4.W0.SC3 F6 /0(addr) ib(imm) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct CtestaeMi {
    pub flags: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub msize: u16,
    pub imm: i64,
    pub dfv: u8,
    pub enc: EncVariant,
    #[dtype]
    pub eflags: Eflags,
}
