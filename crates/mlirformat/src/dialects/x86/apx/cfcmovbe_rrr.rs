use super::*;

/// `cfcmovbe`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.cfcmovbe_rrr",
    asmfmt = "cfcmovbe $dst:r16, $src2:r16, $src3:r16 \
        | cfcmovbe $dst:r32, $src2:r32, $src3:r32 \
        | cfcmovbe $dst:r64, $src2:r64, $src3:r64",
    mcfmt = "w16: EVEX.128.66.MAP4.W0.ND.NF({dst, src1}) 46 /r(src2, src3) \
        | w32: EVEX.128.MAP4.W0.ND.NF(dst) 46 /r(src2, src3) \
        | w64: EVEX.128.MAP4.W1.ND.NF(dst) 46 /r(src2, src3)"
)]
#[derive(PartialEq)]
pub struct CfcmovbeRrr {
    pub src1: Option<ValueId>,
    pub src2: ValueId,
    pub src3: ValueId,
    pub flags: ValueId,
    pub enc: EncVariant,
    pub width: OpWidth,
    #[dtype]
    pub dst: Gpr,
}
