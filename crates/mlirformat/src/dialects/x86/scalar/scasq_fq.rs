use super::*;

/// `scasq`（写死的操作数、串指令的内存）
#[mlir::op(
    "x86.scasq_fq",
    asmfmt = "scasq <rax>, dstidx64 \
        | rep scasq <rax>, dstidx64 \
        | repne scasq <rax>, dstidx64",
    mcfmt = "REX.W AF \
        | F3 REX.W AF \
        | F2 REX.W AF"
)]
#[derive(PartialEq)]
pub struct ScasqFq {
    pub rax: ValueId,
    pub edi: ValueId,
    pub seg: u8,
    pub asize: u8,
    pub enc: EncVariant,
    #[dtype]
    pub edi_out: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
