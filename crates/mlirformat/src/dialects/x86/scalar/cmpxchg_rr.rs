use super::*;

/// `cmpxchg`（寄存器、寄存器）
#[mlir::op(
    "x86.cmpxchg_rr",
    asmfmt = "cmpxchg $dst:r8, $src2:r8 \
        | lock cmpxchg $dst:r8, $src2:r8 \
        | cmpxchg $dst:r16, $src2:r16 \
        | lock cmpxchg $dst:r16, $src2:r16 \
        | cmpxchg $dst:r32, $src2:r32 \
        | lock cmpxchg $dst:r32, $src2:r32 \
        | cmpxchg $dst:r64, $src2:r64 \
        | lock cmpxchg $dst:r64, $src2:r64",
    mcfmt = "w8: 0F B0 /r(src2, {dst, src1}) rax=al rax_out=al \
        | w8: F0 0F B0 /r(src2, {dst, src1}) rax=al rax_out=al \
        | w16: 66 0F B1 /r(src2, {dst, src1}) o16 rax=ax rax_out=ax \
        | w16: F0 66 0F B1 /r(src2, {dst, src1}) o16 rax=ax rax_out=ax \
        | w32: 0F B1 /r(src2, dst) o32 rax=eax rax_out=eax \
        | w32: F0 0F B1 /r(src2, dst) o32 rax=eax rax_out=eax \
        | w64: REX.W 0F B1 /r(src2, dst) rax=rax rax_out=rax \
        | w64: F0 REX.W 0F B1 /r(src2, dst) rax=rax rax_out=rax"
)]
#[derive(PartialEq)]
pub struct CmpxchgRr {
    pub src1: Option<ValueId>,
    pub src2: ValueId,
    pub rax: ValueId,
    pub enc: EncVariant,
    pub width: OpWidth,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub rax_out: Gpr,
    #[dtype]
    pub eflags: Eflags,
}
