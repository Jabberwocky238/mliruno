use super::*;

/// `movsw`（串指令的内存、串指令的内存）
#[mlir::op(
    "x86.movsw_qq",
    asmfmt = "movsw dstidx16, srcidx16 \
        | rep movsw dstidx16, srcidx16 \
        | repne movsw dstidx16, srcidx16",
    mcfmt = "66 A5 o16 \
        | F3 66 A5 o16 \
        | F2 66 A5 o16"
)]
#[derive(PartialEq)]
pub struct MovswQq {
    pub edi: ValueId,
    pub esi: ValueId,
    pub seg: u8,
    pub asize: u8,
    pub enc: EncVariant,
    #[dtype]
    pub edi_out: Gpr,
    #[dtype]
    pub esi_out: Gpr,
}
