use super::*;

/// `scasb`（写死的操作数、串指令的内存）
#[mlir::op(
    "x86.scasb_fq",
    asmfmt = "scasb <al>, dstidx8 \
        | rep scasb <al>, dstidx8 \
        | repne scasb <al>, dstidx8",
    mcfmt = "AE \
        | F3 AE \
        | F2 AE"
)]
#[derive(PartialEq)]
pub struct ScasbFq {
    pub al: ValueId,
    pub edi: ValueId,
    pub seg: u8,
    pub asize: u8,
    pub enc: EncVariant,
    #[dtype]
    pub edi_out: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
