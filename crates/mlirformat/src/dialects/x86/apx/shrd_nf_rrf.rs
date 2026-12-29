use super::*;

/// `shrd`（寄存器、寄存器、写死的操作数）
#[mlir::op(
    "x86.shrd_nf_rrf",
    asmfmt = "{nf} shrd $dst:r16, $src2:r16, <cl> \
        | {nf} shrd $dst:r32, $src2:r32, <cl> \
        | {nf} shrd $dst:r64, $src2:r64, <cl>",
    mcfmt = "EVEX.128.66.MAP4.W0.NF AD /r(src2, {dst, src1}) \
        | EVEX.128.MAP4.W0.NF AD /r(src2, {dst, src1}) \
        | EVEX.128.MAP4.W1.NF AD /r(src2, {dst, src1})"
)]
#[derive(PartialEq)]
pub struct ShrdNfRrf {
    pub src1: ValueId,
    pub src2: ValueId,
    pub cl: ValueId,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
