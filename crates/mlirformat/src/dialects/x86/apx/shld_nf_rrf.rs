use super::*;

/// `shld`（寄存器、寄存器、写死的操作数）
#[mlir::op(
    "x86.shld_nf_rrf",
    asmfmt = "{nf} shld $dst:r16, $src2:r16, <cl> \
        | {nf} shld $dst:r32, $src2:r32, <cl> \
        | {nf} shld $dst:r64, $src2:r64, <cl>",
    mcfmt = "EVEX.128.66.MAP4.W0.NF A5 /r(src2, {dst, src1}) \
        | EVEX.128.MAP4.W0.NF A5 /r(src2, {dst, src1}) \
        | EVEX.128.MAP4.W1.NF A5 /r(src2, {dst, src1})"
)]
#[derive(PartialEq)]
pub struct ShldNfRrf {
    pub src1: ValueId,
    pub src2: ValueId,
    pub cl: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
