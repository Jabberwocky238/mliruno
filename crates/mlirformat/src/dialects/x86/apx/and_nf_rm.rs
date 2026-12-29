use super::*;

/// `and`（寄存器、内存）
#[mlir::op(
    "x86.and_nf_rm",
    asmfmt = "{nf} and $dst:r16, $addr:m16 \
        | {nf} and $dst:r32, $addr:m32 \
        | {nf} and $dst:r64, $addr:m64 \
        | {nf} and $dst:r8, $addr:m8",
    mcfmt = "EVEX.128.66.MAP4.W0.NF 23 /r({dst, src1}, addr) disp8*1 \
        | EVEX.128.MAP4.W0.NF 23 /r({dst, src1}, addr) disp8*1 \
        | EVEX.128.MAP4.W1.NF 23 /r({dst, src1}, addr) disp8*1 \
        | EVEX.128.MAP4.W0.NF 22 /r({dst, src1}, addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct AndNfRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
