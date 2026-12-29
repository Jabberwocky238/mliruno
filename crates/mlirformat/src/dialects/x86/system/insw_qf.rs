use super::*;

/// `insw`（串指令的内存、写死的操作数）
#[mlir::op(
    "x86.insw_qf",
    asmfmt = "insw dstidx16, <dx> \
        | rep insw dstidx16, <dx> \
        | repne insw dstidx16, <dx>",
    mcfmt = "66 6D o16 \
        | F3 66 6D o16 \
        | F2 66 6D o16"
)]
#[derive(PartialEq)]
pub struct InswQf {
    pub dx: ValueId,
    pub edi: ValueId,
    pub seg: u8,
    pub asize: u8,
    pub enc: EncVariant,
    #[dtype]
    pub edi_out: Gpr,
}
