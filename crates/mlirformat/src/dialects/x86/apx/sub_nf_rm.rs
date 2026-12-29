use super::*;

/// `sub`（寄存器、内存）
#[mlir::op(
    "x86.sub_nf_rm",
    asmfmt = "{nf} sub $dst:r16, $addr:m16 \
        | {nf} sub $dst:r32, $addr:m32 \
        | {nf} sub $dst:r64, $addr:m64 \
        | {nf} sub $dst:r8, $addr:m8",
    mcfmt = "EVEX.128.66.MAP4.W0.NF 2B /r({dst, src1}, addr) disp8*1 \
        | EVEX.128.MAP4.W0.NF 2B /r({dst, src1}, addr) disp8*1 \
        | EVEX.128.MAP4.W1.NF 2B /r({dst, src1}, addr) disp8*1 \
        | EVEX.128.MAP4.W0.NF 2A /r({dst, src1}, addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct SubNfRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
