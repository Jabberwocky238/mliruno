use super::*;

/// `cmovno`（寄存器、寄存器、寄存器）
#[mlir::op(
    "x86.cmovno_rrr",
    asmfmt = "cmovno $dst:r16, $src2:r16, $src3:r16 \
        | cmovno $dst:r32, $src2:r32, $src3:r32 \
        | cmovno $dst:r64, $src2:r64, $src3:r64",
    mcfmt = "w16: EVEX.128.66.MAP4.W0.ND({dst, src1}) 41 /r(src2, src3) \
        | w32: EVEX.128.MAP4.W0.ND(dst) 41 /r(src2, src3) \
        | w64: EVEX.128.MAP4.W1.ND(dst) 41 /r(src2, src3)"
)]
#[derive(PartialEq)]
pub struct CmovnoRrr {
    pub src1: Option<ValueId>,
    pub src2: ValueId,
    pub src3: ValueId,
    pub flags: ValueId,
    pub enc: EncVariant,
    pub width: OpWidth,
    #[dtype]
    pub dst: Gpr,
}
