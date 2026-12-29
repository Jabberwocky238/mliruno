use super::*;

/// `lsl`（寄存器、寄存器）
#[mlir::op(
    "x86.lsl_rr",
    asmfmt = "lsl $dst:r16, $src2:r16 \
        | lsl $dst:r32, $src2:r16 \
        | lsl $dst:r64, $src2:r16",
    mcfmt = "w16: 66 0F 03 /r({dst, src1}, src2) o16 \
        | w32: 0F 03 /r(dst, src2) o32 \
        | w64: REX.W 0F 03 /r(dst, src2)"
)]
#[derive(PartialEq)]
pub struct LslRr {
    pub src1: Option<ValueId>,
    pub src2: ValueId,
    pub enc: EncVariant,
    pub width: OpWidth,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
