use super::*;

/// `idiv`（寄存器）
#[mlir::op(
    "x86.idiv_evex_r",
    asmfmt = "{evex} idiv $src1:r8 \
        | {evex} idiv $src1:r16 \
        | {evex} idiv $src1:r32 \
        | {evex} idiv $src1:r64",
    mcfmt = "w8: EVEX.128.MAP4.W0 F6 /7(src1) rax=ax rax_out=ax \
        | w16: EVEX.128.66.MAP4.W0 F7 /7(src1) rax=ax rdx=dx rax_out=ax rdx_out=dx \
        | w32: EVEX.128.MAP4.W0 F7 /7(src1) rax=eax rdx=edx rax_out=eax rdx_out=edx \
        | w64: EVEX.128.MAP4.W1 F7 /7(src1) rax=rax rdx=rdx rax_out=rax rdx_out=rdx"
)]
#[derive(PartialEq)]
pub struct IdivEvexR {
    pub src1: ValueId,
    pub rax: ValueId,
    pub rdx: Option<ValueId>,
    pub enc: EncVariant,
    pub width: OpWidth,
    #[dtype]
    pub rax_out: Gpr,
    #[dtype]
    pub rdx_out: Option<Ty>,
    #[dtype]
    pub eflags: Eflags,
}
