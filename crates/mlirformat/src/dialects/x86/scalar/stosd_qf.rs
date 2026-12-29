use super::*;

/// `stosd`（串指令的内存、写死的操作数）
#[mlir::op(
    "x86.stosd_qf",
    asmfmt = "stosd dstidx32, <eax> \
        | rep stosd dstidx32, <eax> \
        | repne stosd dstidx32, <eax>",
    mcfmt = "AB o32 \
        | F3 AB o32 \
        | F2 AB o32"
)]
#[derive(PartialEq)]
pub struct StosdQf {
    pub eax: ValueId,
    pub edi: ValueId,
    pub seg: u8,
    pub asize: u8,
    pub enc: EncVariant,
    #[dtype]
    pub edi_out: Gpr,
}
