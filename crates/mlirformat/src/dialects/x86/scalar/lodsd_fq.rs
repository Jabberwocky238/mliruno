use super::*;

/// `lodsd`（写死的操作数、串指令的内存）
#[mlir::op(
    "x86.lodsd_fq",
    asmfmt = "lodsd <eax>, srcidx32 \
        | rep lodsd <eax>, srcidx32 \
        | repne lodsd <eax>, srcidx32",
    mcfmt = "AD o32 \
        | F3 AD o32 \
        | F2 AD o32"
)]
#[derive(PartialEq)]
pub struct LodsdFq {
    pub esi: ValueId,
    pub seg: u8,
    pub asize: u8,
    pub enc: EncVariant,
    #[dtype]
    pub eax_out: Gpr,
    #[dtype]
    pub esi_out: Gpr,
}
