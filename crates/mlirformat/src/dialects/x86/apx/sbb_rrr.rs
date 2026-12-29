use super::*;

/// `sbb`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.sbb_rrr",
    asmfmt = "sbb $dst:r8, $src2:r8, $src3:r8 \
        | sbb $dst:r8, $src2:r8, $src3:r8 \
        | sbb $dst:r16, $src2:r16, $src3:r16 \
        | sbb $dst:r16, $src2:r16, $src3:r16 \
        | sbb $dst:r32, $src2:r32, $src3:r32 \
        | sbb $dst:r32, $src2:r32, $src3:r32 \
        | sbb $dst:r64, $src2:r64, $src3:r64 \
        | sbb $dst:r64, $src2:r64, $src3:r64",
    mcfmt = "w8: EVEX.128.MAP4.W0.ND({dst, src1}) 18 /r(src3, src2) \
        | w8: EVEX.128.MAP4.W0.ND({dst, src1}) 1A /r(src2, src3) \
        | w16: EVEX.128.66.MAP4.W0.ND({dst, src1}) 19 /r(src3, src2) \
        | w16: EVEX.128.66.MAP4.W0.ND({dst, src1}) 1B /r(src2, src3) \
        | w32: EVEX.128.MAP4.W0.ND(dst) 19 /r(src3, src2) \
        | w32: EVEX.128.MAP4.W0.ND(dst) 1B /r(src2, src3) \
        | w64: EVEX.128.MAP4.W1.ND(dst) 19 /r(src3, src2) \
        | w64: EVEX.128.MAP4.W1.ND(dst) 1B /r(src2, src3)"
)]
#[derive(PartialEq)]
pub struct SbbRrr {
    pub src1: Option<ValueId>,
    pub src2: ValueId,
    pub src3: ValueId,
    pub flags: ValueId,
    pub enc: EncVariant,
    pub width: OpWidth,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
