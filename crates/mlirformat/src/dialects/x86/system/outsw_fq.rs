use super::*;

/// `outsw`（写死的操作数、串指令的内存）
#[mlir::op(
    "x86.outsw_fq",
    asmfmt = "outsw <dx>, srcidx16 \
        | rep outsw <dx>, srcidx16 \
        | repne outsw <dx>, srcidx16",
    mcfmt = "66 6F o16 \
        | F3 66 6F o16 \
        | F2 66 6F o16"
)]
#[derive(PartialEq)]
pub struct OutswFq {
    pub dx: ValueId,
    pub esi: ValueId,
    pub seg: u8,
    pub asize: u8,
    pub enc: EncVariant,
    #[dtype]
    pub esi_out: Gpr,
}
