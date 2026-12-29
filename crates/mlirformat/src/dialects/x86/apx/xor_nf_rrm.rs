use super::*;

/// `xor`（寄存器、寄存器、内存）
#[mlir::op(
    "x86.xor_nf_rrm",
    asmfmt = "{nf} xor $dst:r8, $src2:r8, $addr:m8 \
        | {nf} xor $dst:r16, $src2:r16, $addr:m16 \
        | {nf} xor $dst:r32, $src2:r32, $addr:m32 \
        | {nf} xor $dst:r64, $src2:r64, $addr:m64",
    mcfmt = "w8: EVEX.128.MAP4.W0.ND.NF({dst, src1}) 32 /r(src2, addr) disp8*1 \
        | w16: EVEX.128.66.MAP4.W0.ND.NF({dst, src1}) 33 /r(src2, addr) disp8*1 \
        | w32: EVEX.128.MAP4.W0.ND.NF(dst) 33 /r(src2, addr) disp8*1 \
        | w64: EVEX.128.MAP4.W1.ND.NF(dst) 33 /r(src2, addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct XorNfRrm {
    pub src1: Option<ValueId>,
    pub src2: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    pub width: OpWidth,
    #[dtype]
    pub dst: Gpr,
}
