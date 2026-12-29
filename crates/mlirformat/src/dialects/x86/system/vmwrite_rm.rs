use super::*;

/// `vmwrite`（寄存器、内存）
#[mlir::op(
    "x86.vmwrite_rm",
    asmfmt = "vmwrite $dst:r32, $addr:m32 \
        | vmwrite $dst:r64, $addr:m64",
    mcfmt = "0F 79 /r(dst, addr) N.E. \
        | 0F 79 /r(dst, addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct VmwriteRm {
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    #[dtype]
    pub dst: Gpr,
}
