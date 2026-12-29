use super::*;

/// `in`（写死的操作数、写死的操作数）
#[mlir::op(
    "x86.in_ff",
    asmfmt = "in <al>, <dx> \
        | in <ax>, <dx> \
        | in <eax>, <dx>",
    mcfmt = "w8: EC rdx=dx rax_out=al \
        | w16: 66 ED o16 rdx=dx rax_out=ax \
        | w32: ED o32 rdx=dx rax_out=eax"
)]
#[derive(PartialEq)]
pub struct InFf {
    pub rdx: ValueId,
    pub enc: EncVariant,
    pub width: OpWidth,
    #[dtype]
    pub rax_out: Gpr,
}
