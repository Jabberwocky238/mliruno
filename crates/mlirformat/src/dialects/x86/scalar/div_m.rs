use super::*;

/// `div`（内存）
#[mlir::op(
    "x86.div_m",
    asmfmt = "div $addr:m8 \
        | div $addr:m16 \
        | div $addr:m32 \
        | div $addr:m64",
    mcfmt = "w8: F6 /6(addr) rax=ax rax_out=ax \
        | w16: 66 F7 /6(addr) o16 rax=ax rdx=dx rax_out=ax rdx_out=dx \
        | w32: F7 /6(addr) o32 rax=eax rdx=edx rax_out=eax rdx_out=edx \
        | w64: REX.W F7 /6(addr) rax=rax rdx=rdx rax_out=rax rdx_out=rdx",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct DivM {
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
