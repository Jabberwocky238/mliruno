use super::*;

/// `movbe`（寄存器、寄存器）
#[mlir::op(
    "x86.movbe_rr",
    asmfmt = "movbe $dst:r16, $src2:r16 \
        | movbe $dst:r16, $src2:r16 \
        | movbe $dst:r32, $src2:r32 \
        | movbe $dst:r32, $src2:r32 \
        | movbe $dst:r64, $src2:r64 \
        | movbe $dst:r64, $src2:r64",
    mcfmt = "w16: EVEX.128.66.MAP4.W0 61 /r(src2, {dst, src1}) \
        | w16: EVEX.128.66.MAP4.W0 60 /r({dst, src1}, src2) \
        | w32: EVEX.128.MAP4.W0 61 /r(src2, dst) \
        | w32: EVEX.128.MAP4.W0 60 /r(dst, src2) \
        | w64: EVEX.128.MAP4.W1 61 /r(src2, dst) \
        | w64: EVEX.128.MAP4.W1 60 /r(dst, src2)"
)]
#[derive(PartialEq)]
pub struct MovbeRr {
    pub src1: Option<ValueId>,
    pub src2: ValueId,
    pub enc: EncVariant,
    pub width: OpWidth,
    #[dtype]
    pub dst: Gpr,
}
