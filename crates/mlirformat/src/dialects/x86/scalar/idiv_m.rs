use super::*;

/// `idiv`（内存）
#[mlir::op(
    "x86.idiv_m",
    asmfmt = "idiv $addr:m8 \
        | idiv $addr:m16 \
        | idiv $addr:m32 \
        | idiv $addr:m64",
    mcfmt = "w8: F6 /7(addr) rax=ax rax_out=ax \
        | w16: 66 F7 /7(addr) o16 rax=ax rdx=dx rax_out=ax rdx_out=dx \
        | w32: F7 /7(addr) o32 rax=eax rdx=edx rax_out=eax rdx_out=edx \
        | w64: REX.W F7 /7(addr) rax=rax rdx=rdx rax_out=rax rdx_out=rdx",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct IdivM {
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
