use super::*;

/// `out`（写死的操作数、写死的操作数）
#[mlir::op(
    "x86.out_ff",
    asmfmt = "out <dx>, <al> \
        | out <dx>, <ax> \
        | out <dx>, <eax>",
    mcfmt = "w8: EE rdx=dx rax=al \
        | w16: 66 EF o16 rdx=dx rax=ax \
        | w32: EF o32 rdx=dx rax=eax"
)]
#[derive(PartialEq)]
pub struct OutFf {
    pub rdx: ValueId,
    pub rax: ValueId,
    pub enc: EncVariant,
    pub width: OpWidth,
}
