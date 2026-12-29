use super::*;

/// `outsb`（写死的操作数、串指令的内存）
#[mlir::op(
    "x86.outsb_fq",
    asmfmt = "outsb <dx>, srcidx8 \
        | rep outsb <dx>, srcidx8 \
        | repne outsb <dx>, srcidx8",
    mcfmt = "6E \
        | F3 6E \
        | F2 6E"
)]
#[derive(PartialEq)]
pub struct OutsbFq {
    pub dx: ValueId,
    pub esi: ValueId,
    pub seg: u8,
    pub asize: u8,
    pub enc: EncVariant,
    #[dtype]
    pub esi_out: Gpr,
}
