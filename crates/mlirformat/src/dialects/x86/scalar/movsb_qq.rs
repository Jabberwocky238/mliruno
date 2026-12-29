use super::*;

/// `movsb`（串指令的内存、串指令的内存）
#[mlir::op(
    "x86.movsb_qq",
    asmfmt = "movsb dstidx8, srcidx8 \
        | rep movsb dstidx8, srcidx8 \
        | repne movsb dstidx8, srcidx8",
    mcfmt = "A4 \
        | F3 A4 \
        | F2 A4"
)]
#[derive(PartialEq)]
pub struct MovsbQq {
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
