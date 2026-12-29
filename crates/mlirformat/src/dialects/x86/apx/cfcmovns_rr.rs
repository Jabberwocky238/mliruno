use super::*;

/// `cfcmovns`（寄存器、寄存器）
#[mlir::op(
    "x86.cfcmovns_rr",
    asmfmt = "cfcmovns $dst:r16, $src2:r16 \
        | cfcmovns $dst:r16, $src2:r16 \
        | cfcmovns $dst:r32, $src2:r32 \
        | cfcmovns $dst:r32, $src2:r32 \
        | cfcmovns $dst:r64, $src2:r64 \
        | cfcmovns $dst:r64, $src2:r64",
    mcfmt = "w16: EVEX.128.66.MAP4.W0.NF 49 /r(src2, {dst, src1}) \
        | w16: EVEX.128.66.MAP4.W0 49 /r({dst, src1}, src2) \
        | w32: EVEX.128.MAP4.W0.NF 49 /r(src2, dst) \
        | w32: EVEX.128.MAP4.W0 49 /r(dst, src2) \
        | w64: EVEX.128.MAP4.W1.NF 49 /r(src2, dst) \
        | w64: EVEX.128.MAP4.W1 49 /r(dst, src2)"
)]
#[derive(PartialEq)]
pub struct CfcmovnsRr {
    pub src1: Option<ValueId>,
    pub src2: ValueId,
    pub flags: ValueId,
    pub enc: EncVariant,
    pub width: OpWidth,
    #[dtype]
    pub dst: Gpr,
}
