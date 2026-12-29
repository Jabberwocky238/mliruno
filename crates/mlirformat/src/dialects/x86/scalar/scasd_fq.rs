use super::*;

/// `scasd`（写死的操作数、串指令的内存）
#[mlir::op(
    "x86.scasd_fq",
    asmfmt = "scasd <eax>, dstidx32 \
        | rep scasd <eax>, dstidx32 \
        | repne scasd <eax>, dstidx32",
    mcfmt = "AF o32 \
        | F3 AF o32 \
        | F2 AF o32"
)]
#[derive(PartialEq)]
pub struct ScasdFq {
    pub eax: ValueId,
    pub edi: ValueId,
    pub seg: u8,
    pub asize: u8,
    pub enc: EncVariant,
    #[dtype]
    pub edi_out: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
