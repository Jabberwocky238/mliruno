use super::*;

/// `cmpsd`（串指令的内存、串指令的内存）
#[mlir::op(
    "x86.cmpsd_qq",
    asmfmt = "cmpsd srcidx32, dstidx32 \
        | rep cmpsd srcidx32, dstidx32 \
        | repne cmpsd srcidx32, dstidx32",
    mcfmt = "A7 o32 \
        | F3 A7 o32 \
        | F2 A7 o32"
)]
#[derive(PartialEq)]
pub struct CmpsdQq {
    pub edi: ValueId,
    pub esi: ValueId,
    pub seg: u8,
    pub asize: u8,
    pub enc: EncVariant,
    #[dtype]
    pub edi_out: Gpr,
    #[dtype]
    pub esi_out: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
