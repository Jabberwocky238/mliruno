use super::*;

/// `lodsw`（写死的操作数、串指令的内存）
#[mlir::op(
    "x86.lodsw_fq",
    asmfmt = "lodsw <ax>, srcidx16 \
        | rep lodsw <ax>, srcidx16 \
        | repne lodsw <ax>, srcidx16",
    mcfmt = "66 AD o16 \
        | F3 66 AD o16 \
        | F2 66 AD o16"
)]
#[derive(PartialEq)]
pub struct LodswFq {
    pub esi: ValueId,
    pub seg: u8,
    pub asize: u8,
    pub enc: EncVariant,
    #[dtype]
    pub ax_out: Gpr,
    #[dtype]
    pub esi_out: Gpr,
}
