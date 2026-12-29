use super::*;

/// `stosw`（串指令的内存、写死的操作数）
#[mlir::op(
    "x86.stosw_qf",
    asmfmt = "stosw dstidx16, <ax> \
        | rep stosw dstidx16, <ax> \
        | repne stosw dstidx16, <ax>",
    mcfmt = "66 AB o16 \
        | F3 66 AB o16 \
        | F2 66 AB o16"
)]
#[derive(PartialEq)]
pub struct StoswQf {
    pub ax: ValueId,
    pub edi: ValueId,
    pub seg: u8,
    pub asize: u8,
    pub enc: EncVariant,
    #[dtype]
    pub edi_out: Gpr,
}
