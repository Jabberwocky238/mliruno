use super::*;

/// `stosb`（串指令的内存、写死的操作数）
#[mlir::op(
    "x86.stosb_qf",
    asmfmt = "stosb dstidx8, <al> \
        | rep stosb dstidx8, <al> \
        | repne stosb dstidx8, <al>",
    mcfmt = "AA \
        | F3 AA \
        | F2 AA"
)]
#[derive(PartialEq)]
pub struct StosbQf {
    pub al: ValueId,
    pub edi: ValueId,
    pub seg: u8,
    pub asize: u8,
    pub enc: EncVariant,
    #[dtype]
    pub edi_out: Gpr,
}
