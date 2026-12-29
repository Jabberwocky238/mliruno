use super::*;

/// `sar`（寄存器、内存、写死的操作数）
#[mlir::op(
    "x86.sar_nf_rmf",
    asmfmt = "{nf} sar $dst:r8, $addr:m8, <cl> \
        | {nf} sar $dst:r16, $addr:m16, <cl> \
        | {nf} sar $dst:r32, $addr:m32, <cl> \
        | {nf} sar $dst:r64, $addr:m64, <cl>",
    mcfmt = "w8: EVEX.128.MAP4.W0.ND.NF({dst, src1}) D2 /7(addr) disp8*1 rcx=cl \
        | w16: EVEX.128.66.MAP4.W0.ND.NF({dst, src1}) D3 /7(addr) disp8*1 rcx=cl \
        | w32: EVEX.128.MAP4.W0.ND.NF(dst) D3 /7(addr) disp8*1 rcx=cl \
        | w64: EVEX.128.MAP4.W1.ND.NF(dst) D3 /7(addr) disp8*1 rcx=cl",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct SarNfRmf {
    pub src1: Option<ValueId>,
    pub rcx: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    pub width: OpWidth,
    #[dtype]
    pub dst: Gpr,
}
