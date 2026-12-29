use super::*;

/// `pop`（寄存器）
#[mlir::op(
    "x86.pop_r",
    asmfmt = "pop $dst:r16 \
        | pop $dst:r32",
    mcfmt = "w16: 66 58+rd({dst, src1}) o16 rsp=esp rsp_out=esp \
        | w32: 58+rd(dst) o32 N.E. rsp=esp rsp_out=esp"
)]
#[derive(PartialEq)]
pub struct PopR {
    pub src1: Option<ValueId>,
    pub rsp: ValueId,
    pub enc: EncVariant,
    pub width: OpWidth,
    #[dtype]
    pub dst: Gpr,
    #[dtype]
    pub rsp_out: Gpr,
}
