use super::*;

/// `cmpsb`（串指令的内存、串指令的内存）
#[mlir::op(
    "x86.cmpsb_qq",
    asmfmt = "cmpsb srcidx8, dstidx8 \
        | rep cmpsb srcidx8, dstidx8 \
        | repne cmpsb srcidx8, dstidx8",
    mcfmt = "A6 \
        | F3 A6 \
        | F2 A6"
)]
#[derive(PartialEq)]
pub struct CmpsbQq {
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
