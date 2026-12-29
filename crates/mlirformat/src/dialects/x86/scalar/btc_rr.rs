use super::*;

/// `btc`（寄存器、寄存器）
#[mlir::op(
    "x86.btc_rr",
    asmfmt = "btc $dst:r16, $src2:r16 \
        | lock btc $dst:r16, $src2:r16 \
        | btc $dst:r32, $src2:r32 \
        | lock btc $dst:r32, $src2:r32 \
        | btc $dst:r64, $src2:r64 \
        | lock btc $dst:r64, $src2:r64",
    mcfmt = "66 0F BB /r(src2, {dst, src1}) o16 \
        | F0 66 0F BB /r(src2, {dst, src1}) o16 \
        | 0F BB /r(src2, {dst, src1}) o32 \
        | F0 0F BB /r(src2, {dst, src1}) o32 \
        | REX.W 0F BB /r(src2, {dst, src1}) \
        | F0 REX.W 0F BB /r(src2, {dst, src1})"
)]
#[derive(PartialEq)]
pub struct BtcRr {
    pub src1: ValueId,
    pub src2: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
