use super::*;

/// `bswap`（寄存器）
#[mlir::op(
    "x86.bswap_r",
    asmfmt = "bswap $dst:r32 \
        | bswap $dst:r64",
    mcfmt = "0F C8+rd({dst, src1}) o32 \
        | REX.W 0F C8+rd({dst, src1})"
)]
#[derive(PartialEq)]
pub struct BswapR {
    pub src1: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
