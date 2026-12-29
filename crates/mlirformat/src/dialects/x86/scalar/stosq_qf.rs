use super::*;

/// `stosq`（串指令的内存、写死的操作数）
#[mlir::op(
    "x86.stosq_qf",
    asmfmt = "stosq dstidx64, <rax> \
        | rep stosq dstidx64, <rax> \
        | repne stosq dstidx64, <rax>",
    mcfmt = "REX.W AB \
        | F3 REX.W AB \
        | F2 REX.W AB"
)]
#[derive(PartialEq)]
pub struct StosqQf {
    pub rax: ValueId,
    pub rdi: ValueId,
    pub seg: u8,
    pub asize: u8,
    pub enc: EncVariant,
    #[dtype]
    pub rdi_out: Gpr,
}
