use super::*;

/// `lzcnt`（寄存器、内存）
#[mlir::op(
    "x86.lzcnt_nf_rm",
    asmfmt = "{nf} lzcnt $dst:r16, $addr:m16 \
        | {nf} lzcnt $dst:r32, $addr:m32 \
        | {nf} lzcnt $dst:r64, $addr:m64",
    mcfmt = "w16: EVEX.128.66.MAP4.W0.NF F5 /r({dst, src1}, addr) disp8*1 \
        | w32: EVEX.128.MAP4.W0.NF F5 /r(dst, addr) disp8*1 \
        | w64: EVEX.128.MAP4.W1.NF F5 /r(dst, addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct LzcntNfRm {
    pub src1: Option<ValueId>,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    pub width: OpWidth,
    #[dtype]
    pub dst: Gpr,
}
