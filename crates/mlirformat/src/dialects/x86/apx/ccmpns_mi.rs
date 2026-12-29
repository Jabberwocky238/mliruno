use super::*;

/// `ccmpns`（内存、立即数）
#[mlir::op(
    "x86.ccmpns_mi",
    asmfmt = "ccmpns {dfv} $addr:m16, $imm:imm16 \
        | ccmpns {dfv} $addr:m16, $imm:imm16 \
        | ccmpns {dfv} $addr:m32, $imm:imm32 \
        | ccmpns {dfv} $addr:m32, $imm:imm32 \
        | ccmpns {dfv} $addr:m64, $imm:imm64 \
        | ccmpns {dfv} $addr:m64, $imm:imm64 \
        | ccmpns {dfv} $addr:m8, $imm:imm8",
    mcfmt = "EVEX.128.66.MAP4.W0.SC9 81 /7(addr) iw(imm) disp8*1 \
        | EVEX.128.66.MAP4.W0.SC9 83 /7(addr) ib(imm) disp8*1 \
        | EVEX.128.MAP4.W0.SC9 81 /7(addr) id(imm) disp8*1 \
        | EVEX.128.MAP4.W0.SC9 83 /7(addr) ib(imm) disp8*1 \
        | EVEX.128.MAP4.W1.SC9 81 /7(addr) id(imm) disp8*1 \
        | EVEX.128.MAP4.W1.SC9 83 /7(addr) ib(imm) disp8*1 \
        | EVEX.128.MAP4.W0.SC9 80 /7(addr) ib(imm) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct CcmpnsMi {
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
