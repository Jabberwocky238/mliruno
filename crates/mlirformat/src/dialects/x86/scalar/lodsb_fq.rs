use super::*;

/// `lodsb`（写死的操作数、串指令的内存）
#[mlir::op(
    "x86.lodsb_fq",
    asmfmt = "lodsb <al>, srcidx8 \
        | rep lodsb <al>, srcidx8 \
        | repne lodsb <al>, srcidx8",
    mcfmt = "AC \
        | F3 AC \
        | F2 AC"
)]
#[derive(PartialEq)]
pub struct LodsbFq {
    pub esi: ValueId,
    pub seg: u8,
    pub asize: u8,
    pub enc: EncVariant,
    #[dtype]
    pub al_out: Gpr,
    #[dtype]
    pub esi_out: Gpr,
}
