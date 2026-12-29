use super::*;

/// `cfcmovno`（寄存器、寄存器、内存）
#[mlir::op(
    "x86.cfcmovno_rrm",
    asmfmt = "cfcmovno $dst:r16, $src2:r16, $addr:m16 \
        | cfcmovno $dst:r32, $src2:r32, $addr:m32 \
        | cfcmovno $dst:r64, $src2:r64, $addr:m64",
    mcfmt = "w16: EVEX.128.66.MAP4.W0.ND.NF({dst, src1}) 41 /r(src2, addr) disp8*1 \
        | w32: EVEX.128.MAP4.W0.ND.NF(dst) 41 /r(src2, addr) disp8*1 \
        | w64: EVEX.128.MAP4.W1.ND.NF(dst) 41 /r(src2, addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct CfcmovnoRrm {
    pub src1: Option<ValueId>,
    pub src2: ValueId,
    pub flags: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    pub width: OpWidth,
    #[dtype]
    pub dst: Gpr,
}
