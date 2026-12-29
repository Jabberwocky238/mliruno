use super::*;

/// `insd`（串指令的内存、写死的操作数）
#[mlir::op(
    "x86.insd_qf",
    asmfmt = "insd dstidx32, <dx> \
        | rep insd dstidx32, <dx> \
        | repne insd dstidx32, <dx>",
    mcfmt = "6D o32 \
        | F3 6D o32 \
        | F2 6D o32"
)]
#[derive(PartialEq)]
pub struct InsdQf {
    pub dx: ValueId,
    pub edi: ValueId,
    pub seg: u8,
    pub asize: u8,
    pub enc: EncVariant,
    #[dtype]
    pub edi_out: Gpr,
}
