use super::*;

/// `ccmpg`（内存、立即数）
#[mlir::op(
    "x86.ccmpg_mi",
    asmfmt = "ccmpg {dfv} $addr:m16, $imm:imm16 \
        | ccmpg {dfv} $addr:m16, $imm:imm16 \
        | ccmpg {dfv} $addr:m32, $imm:imm32 \
        | ccmpg {dfv} $addr:m32, $imm:imm32 \
        | ccmpg {dfv} $addr:m64, $imm:imm64 \
        | ccmpg {dfv} $addr:m64, $imm:imm64 \
        | ccmpg {dfv} $addr:m8, $imm:imm8",
    mcfmt = "EVEX.128.66.MAP4.W0.SC15 81 /7(addr) iw(imm) disp8*1 \
        | EVEX.128.66.MAP4.W0.SC15 83 /7(addr) ib(imm) disp8*1 \
        | EVEX.128.MAP4.W0.SC15 81 /7(addr) id(imm) disp8*1 \
        | EVEX.128.MAP4.W0.SC15 83 /7(addr) ib(imm) disp8*1 \
        | EVEX.128.MAP4.W1.SC15 81 /7(addr) id(imm) disp8*1 \
        | EVEX.128.MAP4.W1.SC15 83 /7(addr) ib(imm) disp8*1 \
        | EVEX.128.MAP4.W0.SC15 80 /7(addr) ib(imm) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct CcmpgMi {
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
