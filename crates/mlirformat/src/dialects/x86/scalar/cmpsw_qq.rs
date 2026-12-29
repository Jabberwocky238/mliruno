use super::*;

/// `cmpsw`（串指令的内存、串指令的内存）
#[mlir::op(
    "x86.cmpsw_qq",
    asmfmt = "cmpsw srcidx16, dstidx16 \
        | rep cmpsw srcidx16, dstidx16 \
        | repne cmpsw srcidx16, dstidx16",
    mcfmt = "66 A7 o16 \
        | F3 66 A7 o16 \
        | F2 66 A7 o16"
)]
#[derive(PartialEq)]
pub struct CmpswQq {
    pub edi: ValueId,
    pub esi: ValueId,
    pub seg: u8,
    pub asize: u8,
    pub enc: EncVariant,
    #[dtype]
    pub edi_out: Gpr,
    #[dtype]
    pub esi_out: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
