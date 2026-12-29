use super::*;

/// `outsd`（写死的操作数、串指令的内存）
#[mlir::op(
    "x86.outsd_fq",
    asmfmt = "outsd <dx>, srcidx32 \
        | rep outsd <dx>, srcidx32 \
        | repne outsd <dx>, srcidx32",
    mcfmt = "6F o32 \
        | F3 6F o32 \
        | F2 6F o32"
)]
#[derive(PartialEq)]
pub struct OutsdFq {
    pub dx: ValueId,
    pub esi: ValueId,
    pub seg: u8,
    pub asize: u8,
    pub enc: EncVariant,
    #[dtype]
    pub esi_out: Gpr,
}
