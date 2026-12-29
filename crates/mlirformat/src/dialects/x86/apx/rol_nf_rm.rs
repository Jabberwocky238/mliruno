use super::*;

/// `rol`（寄存器、内存）
#[mlir::op(
    "x86.rol_nf_rm",
    asmfmt = "{nf} rol $dst:r8, $addr:m8 \
        | {nf} rol $dst:r16, $addr:m16 \
        | {nf} rol $dst:r32, $addr:m32 \
        | {nf} rol $dst:r64, $addr:m64",
    mcfmt = "w8: EVEX.128.MAP4.W0.ND.NF({dst, src1}) D0 /0(addr) disp8*1 \
        | w16: EVEX.128.66.MAP4.W0.ND.NF({dst, src1}) D1 /0(addr) disp8*1 \
        | w32: EVEX.128.MAP4.W0.ND.NF(dst) D1 /0(addr) disp8*1 \
        | w64: EVEX.128.MAP4.W1.ND.NF(dst) D1 /0(addr) disp8*1",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct RolNfRm {
    pub src1: Option<ValueId>,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    pub width: OpWidth,
    #[dtype]
    pub dst: Gpr,
}
