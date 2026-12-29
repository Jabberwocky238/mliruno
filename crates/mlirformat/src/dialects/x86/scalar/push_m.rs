use super::*;

/// `push`（内存）
#[mlir::op(
    "x86.push_m",
    asmfmt = "push $addr:m16 \
        | push $addr:m32 \
        | push $addr:m64",
    mcfmt = "w16: 66 FF /6(addr) o16 rsp=esp rsp_out=esp \
        | w32: FF /6(addr) o32 N.E. rsp=esp rsp_out=esp \
        | w64: FF /6(addr) o32 rsp=rsp rsp_out=rsp",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PushM {
    pub rsp: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub msize: u16,
    pub enc: EncVariant,
    pub width: OpWidth,
    #[dtype]
    pub rsp_out: Gpr,
}
