use super::*;

/// `movsxd`（寄存器、内存）
#[mlir::op(
    "x86.movsxd_rm",
    asmfmt = "movsxd $dst:r64, $addr:m32",
    mcfmt = "REX.W 63 /r(dst, addr)"
)]
#[derive(PartialEq)]
pub struct MovsxdRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    #[dtype]
    pub dst: Gpr,
}
