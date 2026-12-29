use super::*;

/// `blsmsk`（寄存器、内存）
#[mlir::op(
    "x86.blsmsk_nf_rm",
    asmfmt = "{nf} blsmsk $dst:r32, $addr:m32 \
        | {nf} blsmsk $dst:r64, $addr:m64",
    mcfmt = "EVEX.128.0F38.W0.NF(dst) F3 /2(addr) disp8*1 \
        | EVEX.128.0F38.W1.NF(dst) F3 /2(addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct BlsmskNfRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
