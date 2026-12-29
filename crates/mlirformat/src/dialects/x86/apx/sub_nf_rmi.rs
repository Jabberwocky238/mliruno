use super::*;

/// `sub`（寄存器、内存、立即数）
#[mlir::op(
    "x86.sub_nf_rmi",
    asmfmt = "{nf} sub $dst:r8, $addr:m8, $imm:imm8 \
        | {nf} sub $dst:r16, $addr:m16, $imm:imm16 \
        | {nf} sub $dst:r16, $addr:m16, $imm:imm16 \
        | {nf} sub $dst:r32, $addr:m32, $imm:imm32 \
        | {nf} sub $dst:r32, $addr:m32, $imm:imm32 \
        | {nf} sub $dst:r64, $addr:m64, $imm:imm64 \
        | {nf} sub $dst:r64, $addr:m64, $imm:imm64",
    mcfmt = "w8: EVEX.128.MAP4.W0.ND.NF({dst, src1}) 80 /5(addr) ib(imm) disp8*1 \
        | w16: EVEX.128.66.MAP4.W0.ND.NF({dst, src1}) 83 /5(addr) ib(imm) disp8*1 \
        | w16: EVEX.128.66.MAP4.W0.ND.NF({dst, src1}) 81 /5(addr) iw(imm) disp8*1 \
        | w32: EVEX.128.MAP4.W0.ND.NF(dst) 83 /5(addr) ib(imm) disp8*1 \
        | w32: EVEX.128.MAP4.W0.ND.NF(dst) 81 /5(addr) id(imm) disp8*1 \
        | w64: EVEX.128.MAP4.W1.ND.NF(dst) 81 /5(addr) id(imm) disp8*1 \
        | w64: EVEX.128.MAP4.W1.ND.NF(dst) 83 /5(addr) ib(imm) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct SubNfRmi {
    pub src1: Option<ValueId>,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub imm: i64,
    pub enc: EncVariant,
    pub width: OpWidth,
    #[dtype]
    pub dst: Gpr,
}
