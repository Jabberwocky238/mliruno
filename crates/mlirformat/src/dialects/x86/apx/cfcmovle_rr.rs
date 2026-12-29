use super::*;

/// `cfcmovle`（寄存器、寄存器）
#[mlir::op(
    "x86.cfcmovle_rr",
    asmfmt = "cfcmovle $dst:r16, $src2:r16 \
        | cfcmovle $dst:r16, $src2:r16 \
        | cfcmovle $dst:r32, $src2:r32 \
        | cfcmovle $dst:r32, $src2:r32 \
        | cfcmovle $dst:r64, $src2:r64 \
        | cfcmovle $dst:r64, $src2:r64",
    mcfmt = "w16: EVEX.128.66.MAP4.W0.NF 4E /r(src2, {dst, src1}) \
        | w16: EVEX.128.66.MAP4.W0 4E /r({dst, src1}, src2) \
        | w32: EVEX.128.MAP4.W0.NF 4E /r(src2, dst) \
        | w32: EVEX.128.MAP4.W0 4E /r(dst, src2) \
        | w64: EVEX.128.MAP4.W1.NF 4E /r(src2, dst) \
        | w64: EVEX.128.MAP4.W1 4E /r(dst, src2)"
)]
#[derive(PartialEq)]
pub struct CfcmovleRr {
    pub src1: Option<ValueId>,
    pub src2: ValueId,
    pub flags: ValueId,
    pub enc: EncVariant,
    pub width: OpWidth,
    #[dtype]
    pub dst: Gpr,
}
