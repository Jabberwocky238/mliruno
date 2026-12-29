use super::*;

/// `imul`（寄存器、内存）
#[mlir::op(
    "x86.imul_nf_rm",
    asmfmt = "{nf} imul $dst:r16, $addr:m16 \
        | {nf} imul $dst:r32, $addr:m32 \
        | {nf} imul $dst:r64, $addr:m64",
    mcfmt = "EVEX.128.66.MAP4.W0.NF AF /r({dst, src1}, addr) disp8*1 \
        | EVEX.128.MAP4.W0.NF AF /r({dst, src1}, addr) disp8*1 \
        | EVEX.128.MAP4.W1.NF AF /r({dst, src1}, addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct ImulNfRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
