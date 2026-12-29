use super::*;

/// `div`（寄存器）
#[mlir::op(
    "x86.div_nf_r",
    asmfmt = "{nf} div $src1:r8 \
        | {nf} div $src1:r16 \
        | {nf} div $src1:r32 \
        | {nf} div $src1:r64",
    mcfmt = "w8: EVEX.128.MAP4.W0.NF F6 /6(src1) rax=ax rax_out=ax \
        | w16: EVEX.128.66.MAP4.W0.NF F7 /6(src1) rax=ax rdx=dx rax_out=ax rdx_out=dx \
        | w32: EVEX.128.MAP4.W0.NF F7 /6(src1) rax=eax rdx=edx rax_out=eax rdx_out=edx \
        | w64: EVEX.128.MAP4.W1.NF F7 /6(src1) rax=rax rdx=rdx rax_out=rax rdx_out=rdx"
)]
#[derive(PartialEq)]
pub struct DivNfR {
    pub src1: ValueId,
    pub rax: ValueId,
    pub rdx: Option<ValueId>,
    pub enc: EncVariant,
    pub width: OpWidth,
    #[dtype]
    pub rax_out: Gpr,
    #[dtype]
    pub rdx_out: Option<Ty>,
}
