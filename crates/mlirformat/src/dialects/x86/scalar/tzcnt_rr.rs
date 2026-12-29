use super::*;

/// `tzcnt`（寄存器、寄存器）
#[mlir::op(
    "x86.tzcnt_rr",
    asmfmt = "tzcnt $dst:r16, $src2:r16 \
        | tzcnt $dst:r32, $src2:r32 \
        | tzcnt $dst:r64, $src2:r64",
    mcfmt = "w16: 66 F3 0F BC /r({dst, src1}, src2) o16 \
        | w32: F3 0F BC /r(dst, src2) o32 \
        | w64: F3 REX.W 0F BC /r(dst, src2)"
)]
#[derive(PartialEq)]
pub struct TzcntRr {
    pub src1: Option<ValueId>,
    pub src2: ValueId,
    pub enc: EncVariant,
    pub width: OpWidth,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
