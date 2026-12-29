use super::*;

/// `lodsq`（写死的操作数、串指令的内存）
#[mlir::op(
    "x86.lodsq_fq",
    asmfmt = "lodsq <rax>, srcidx64 \
        | rep lodsq <rax>, srcidx64 \
        | repne lodsq <rax>, srcidx64",
    mcfmt = "REX.W AD \
        | F3 REX.W AD \
        | F2 REX.W AD"
)]
#[derive(PartialEq)]
pub struct LodsqFq {
    pub esi: ValueId,
    pub seg: u8,
    pub asize: u8,
    pub enc: EncVariant,
    #[dtype]
    pub rax_out: Gpr,
    #[dtype]
    pub esi_out: Gpr,
}
