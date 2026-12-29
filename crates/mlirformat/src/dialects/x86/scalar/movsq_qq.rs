use super::*;

/// `movsq`（串指令的内存、串指令的内存）
#[mlir::op(
    "x86.movsq_qq",
    asmfmt = "movsq dstidx64, srcidx64 \
        | rep movsq dstidx64, srcidx64 \
        | repne movsq dstidx64, srcidx64",
    mcfmt = "REX.W A5 \
        | F3 REX.W A5 \
        | F2 REX.W A5"
)]
#[derive(PartialEq)]
pub struct MovsqQq {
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
