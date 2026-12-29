use super::*;

/// `smsw`（寄存器）
#[mlir::op(
    "x86.smsw_r",
    asmfmt = "smsw $dst:r16 \
        | smsw $dst:r32 \
        | smsw $dst:r64",
    mcfmt = "w16: 66 0F 01 /4({dst, src1}) o16 \
        | w32: 0F 01 /4(dst) o32 \
        | w64: REX.W 0F 01 /4(dst)"
)]
#[derive(PartialEq)]
pub struct SmswR {
    pub src1: Option<ValueId>,
    pub enc: EncVariant,
    pub width: OpWidth,
    #[dtype]
    pub dst: Gpr,
}
