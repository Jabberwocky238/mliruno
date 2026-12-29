use super::*;

/// `insb`（串指令的内存、写死的操作数）
#[mlir::op(
    "x86.insb_qf",
    asmfmt = "insb dstidx8, <dx> \
        | rep insb dstidx8, <dx> \
        | repne insb dstidx8, <dx>",
    mcfmt = "6C \
        | F3 6C \
        | F2 6C"
)]
#[derive(PartialEq)]
pub struct InsbQf {
    pub dx: ValueId,
    pub edi: ValueId,
    pub seg: u8,
    pub asize: u8,
    pub enc: EncVariant,
    #[dtype]
    pub edi_out: Gpr,
}
