use super::*;

/// `idiv`（内存）
#[mlir::op(
    "x86.idiv_evex_m",
    asmfmt = "{evex} idiv $addr:m8 \
        | {evex} idiv $addr:m16 \
        | {evex} idiv $addr:m32 \
        | {evex} idiv $addr:m64",
    mcfmt = "w8: EVEX.128.MAP4.W0 F6 /7(addr) disp8*1 rax=ax rax_out=ax \
        | w16: EVEX.128.66.MAP4.W0 F7 /7(addr) disp8*1 rax=ax rdx=dx rax_out=ax rdx_out=dx \
        | w32: EVEX.128.MAP4.W0 F7 /7(addr) disp8*1 rax=eax rdx=edx rax_out=eax rdx_out=edx \
        | w64: EVEX.128.MAP4.W1 F7 /7(addr) disp8*1 rax=rax rdx=rdx rax_out=rax rdx_out=rdx",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct IdivEvexM {
    pub rax: ValueId,
    pub rdx: Option<ValueId>,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub msize: u16,
    pub enc: EncVariant,
    pub width: OpWidth,
    #[dtype]
    pub rax_out: Gpr,
    #[dtype]
    pub rdx_out: Option<Ty>,
    #[dtype]
    pub eflags: Eflags,
}
