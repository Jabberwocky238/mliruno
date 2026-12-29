use super::*;

/// `uwrmsr`（寄存器、寄存器）
#[mlir::op(
    "x86.uwrmsr_rr",
    asmfmt = "uwrmsr $src1:r64, $src2:r64 \
        | uwrmsr $src1:r64, $src2:r64",
    mcfmt = "F3 0F 38 F8 /r(src1, src2) \
        | EVEX.128.F3.MAP4.W0 F8 /r(src1, src2)"
)]
#[derive(PartialEq)]
pub struct UwrmsrRr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub enc: EncVariant,
}
