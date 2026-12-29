use super::*;

/// `scasw`（写死的操作数、串指令的内存）
#[mlir::op(
    "x86.scasw_fq",
    asmfmt = "scasw <ax>, dstidx16 \
        | rep scasw <ax>, dstidx16 \
        | repne scasw <ax>, dstidx16",
    mcfmt = "66 AF o16 \
        | F3 66 AF o16 \
        | F2 66 AF o16"
)]
#[derive(PartialEq)]
pub struct ScaswFq {
    pub ax: ValueId,
    pub edi: ValueId,
    pub seg: u8,
    pub asize: u8,
    pub enc: EncVariant,
    #[dtype]
    pub edi_out: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
