use super::*;

/// `blsi`（寄存器、内存）
#[mlir::op(
    "x86.blsi_nf_rm",
    asmfmt = "{nf} blsi $dst:r32, $addr:m32 \
        | {nf} blsi $dst:r64, $addr:m64",
    mcfmt = "EVEX.128.0F38.W0.NF(dst) F3 /3(addr) disp8*1 \
        | EVEX.128.0F38.W1.NF(dst) F3 /3(addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct BlsiNfRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
