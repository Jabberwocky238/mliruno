use super::*;

/// `imul`（寄存器、内存）
#[mlir::op(
    "x86.imul_evex_rm",
    asmfmt = "{evex} imul $dst:r16, $addr:m16 \
        | {evex} imul $dst:r32, $addr:m32 \
        | {evex} imul $dst:r64, $addr:m64",
    mcfmt = "EVEX.128.66.MAP4.W0 AF /r({dst, src1}, addr) disp8*1 \
        | EVEX.128.MAP4.W0 AF /r({dst, src1}, addr) disp8*1 \
        | EVEX.128.MAP4.W1 AF /r({dst, src1}, addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct ImulEvexRm {
    pub src1: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
