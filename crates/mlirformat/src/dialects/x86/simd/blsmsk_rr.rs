use super::*;

/// `blsmsk`（寄存器、寄存器）
#[mlir::op(
    "x86.blsmsk_rr",
    asmfmt = "blsmsk $dst:r32, $src1:r32 \
        | blsmsk $dst:r64, $src1:r64 \
        | blsmsk $dst:r32, $src1:r32 \
        | blsmsk $dst:r64, $src1:r64",
    mcfmt = "VEX.128.0F38.W0(dst) F3 /2(src1) \
        | VEX.128.0F38.W1(dst) F3 /2(src1) \
        | EVEX.128.0F38.W0(dst) F3 /2(src1) \
        | EVEX.128.0F38.W1(dst) F3 /2(src1)"
)]
#[derive(PartialEq)]
pub struct BlsmskRr {
    pub src1: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
