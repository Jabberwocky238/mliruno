use super::*;

/// `pswapd`（寄存器、内存）
#[mlir::op(
    "x86.pswapd_rm",
    asmfmt = "pswapd $dst:mm1, $addr:m64",
    mcfmt = "0F 0F /r(dst, addr) BB",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct PswapdRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Mmx,
}
