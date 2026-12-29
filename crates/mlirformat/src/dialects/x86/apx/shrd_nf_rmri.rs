use super::*;

/// `shrd`（寄存器、内存、寄存器、立即数）
#[mlir::op(
    "x86.shrd_nf_rmri",
    asmfmt = "{nf} shrd $dst:r16, $addr:m16, $src3:r16, $imm:imm8 \
        | {nf} shrd $dst:r32, $addr:m32, $src3:r32, $imm:imm8 \
        | {nf} shrd $dst:r64, $addr:m64, $src3:r64, $imm:imm8",
    mcfmt = "w16: EVEX.128.66.MAP4.W0.ND.NF({dst, src1}) 2C /r(src3, addr) ib(imm) disp8*1 \
        | w32: EVEX.128.MAP4.W0.ND.NF(dst) 2C /r(src3, addr) ib(imm) disp8*1 \
        | w64: EVEX.128.MAP4.W1.ND.NF(dst) 2C /r(src3, addr) ib(imm) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct ShrdNfRmri {
    pub src1: Option<ValueId>,
    pub src3: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub imm: i64,
    pub enc: EncVariant,
    pub width: OpWidth,
    #[dtype]
    pub dst: Gpr,
}
