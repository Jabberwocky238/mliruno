use super::*;

/// `cmpsq`（串指令的内存、串指令的内存）
#[mlir::op(
    "x86.cmpsq_qq",
    asmfmt = "cmpsq srcidx64, dstidx64 \
        | rep cmpsq srcidx64, dstidx64 \
        | repne cmpsq srcidx64, dstidx64",
    mcfmt = "REX.W A7 \
        | F3 REX.W A7 \
        | F2 REX.W A7"
)]
#[derive(PartialEq)]
pub struct CmpsqQq {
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
