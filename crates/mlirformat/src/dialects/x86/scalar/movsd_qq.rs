use super::*;

/// `movsd`（串指令的内存、串指令的内存）
#[mlir::op(
    "x86.movsd_qq",
    asmfmt = "movsd dstidx32, srcidx32 \
        | rep movsd dstidx32, srcidx32 \
        | repne movsd dstidx32, srcidx32",
    mcfmt = "A5 o32 \
        | F3 A5 o32 \
        | F2 A5 o32"
)]
#[derive(PartialEq)]
pub struct MovsdQq {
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
