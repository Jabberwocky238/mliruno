use super::*;

/// `pop`（内存）
#[mlir::op(
    "x86.pop_m",
    asmfmt = "pop $addr:m16 \
        | pop $addr:m32 \
        | pop $addr:m64",
    mcfmt = "w16: 66 8F /0(addr) o16 rsp=esp rsp_out=esp \
        | w32: 8F /0(addr) o32 N.E. rsp=esp rsp_out=esp \
        | w64: 8F /0(addr) o32 rsp=rsp rsp_out=rsp",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PopM {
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
