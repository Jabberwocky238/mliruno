use super::*;

/// `xchg`（写死的操作数、寄存器）
#[mlir::op(
    "x86.xchg_fr",
    asmfmt = "xchg <ax>, $dst:r16 \
        | xchg <eax>, $dst:r32 \
        | xchg <rax>, $dst:r64",
    mcfmt = "w16: 66 90+rd({dst, src2}) o16 rax=ax rax_out=ax \
        | w32: 90+rd({dst, src2}) o32 rax=eax rax_out=eax \
        | w64: REX.W 90+rd({dst, src2}) rax=rax rax_out=rax"
)]
#[derive(PartialEq)]
pub struct XchgFr {
    pub src2: ValueId,
    pub rax: ValueId,
    pub enc: EncVariant,
    pub width: OpWidth,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub rax_out: Gpr,
}
