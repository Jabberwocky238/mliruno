use super::*;

/// `xor`（内存、立即数）
#[mlir::op(
    "x86.xor_nf_mi",
    asmfmt = "{nf} xor $addr:m16, $imm:imm16 \
        | {nf} xor $addr:m16, $imm:imm16 \
        | {nf} xor $addr:m32, $imm:imm32 \
        | {nf} xor $addr:m32, $imm:imm32 \
        | {nf} xor $addr:m64, $imm:imm64 \
        | {nf} xor $addr:m64, $imm:imm64 \
        | {nf} xor $addr:m8, $imm:imm8",
    mcfmt = "EVEX.128.66.MAP4.W0.NF 83 /6(addr) ib(imm) disp8*1 \
        | EVEX.128.66.MAP4.W0.NF 81 /6(addr) iw(imm) disp8*1 \
        | EVEX.128.MAP4.W0.NF 83 /6(addr) ib(imm) disp8*1 \
        | EVEX.128.MAP4.W0.NF 81 /6(addr) id(imm) disp8*1 \
        | EVEX.128.MAP4.W1.NF 81 /6(addr) id(imm) disp8*1 \
        | EVEX.128.MAP4.W1.NF 83 /6(addr) ib(imm) disp8*1 \
        | EVEX.128.MAP4.W0.NF 80 /6(addr) ib(imm) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct XorNfMi {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub msize: u16,
    pub imm: i64,
    pub enc: EncVariant,
}
