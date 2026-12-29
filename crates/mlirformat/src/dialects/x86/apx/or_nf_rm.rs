use super::*;

/// `or`（寄存器、内存）
#[mlir::op(
    "x86.or_nf_rm",
    asmfmt = "{nf} or $dst:r16, $addr:m16 \
        | {nf} or $dst:r32, $addr:m32 \
        | {nf} or $dst:r64, $addr:m64 \
        | {nf} or $dst:r8, $addr:m8",
    mcfmt = "EVEX.128.66.MAP4.W0.NF 0B /r({dst, src1}, addr) disp8*1 \
        | EVEX.128.MAP4.W0.NF 0B /r({dst, src1}, addr) disp8*1 \
        | EVEX.128.MAP4.W1.NF 0B /r({dst, src1}, addr) disp8*1 \
        | EVEX.128.MAP4.W0.NF 0A /r({dst, src1}, addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct OrNfRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
