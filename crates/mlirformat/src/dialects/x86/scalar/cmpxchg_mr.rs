use super::*;

/// `cmpxchg`（内存、寄存器）
#[mlir::op(
    "x86.cmpxchg_mr",
    asmfmt = "cmpxchg $addr:m8, $src2:r8 \
        | lock cmpxchg $addr:m8, $src2:r8 \
        | cmpxchg $addr:m16, $src2:r16 \
        | lock cmpxchg $addr:m16, $src2:r16 \
        | cmpxchg $addr:m32, $src2:r32 \
        | lock cmpxchg $addr:m32, $src2:r32 \
        | cmpxchg $addr:m64, $src2:r64 \
        | lock cmpxchg $addr:m64, $src2:r64",
    mcfmt = "w8: 0F B0 /r(src2, addr) rax=al rax_out=al \
        | w8: F0 0F B0 /r(src2, addr) rax=al rax_out=al \
        | w16: 66 0F B1 /r(src2, addr) o16 rax=ax rax_out=ax \
        | w16: F0 66 0F B1 /r(src2, addr) o16 rax=ax rax_out=ax \
        | w32: 0F B1 /r(src2, addr) o32 rax=eax rax_out=eax \
        | w32: F0 0F B1 /r(src2, addr) o32 rax=eax rax_out=eax \
        | w64: REX.W 0F B1 /r(src2, addr) rax=rax rax_out=rax \
        | w64: F0 REX.W 0F B1 /r(src2, addr) rax=rax rax_out=rax",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct CmpxchgMr {
    pub src2: ValueId,
    pub rax: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    pub width: OpWidth,
    #[dtype]
    pub rax_out: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
