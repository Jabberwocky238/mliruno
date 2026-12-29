use super::*;

/// `call`（内存）
#[mlir::op(
    "x86.call_m32",
    asmfmt = "call $addr:m32 \
        | notrack call $addr:m32 \
        | {alt} call $addr:m",
    mcfmt = "FF /2(addr) o32 N.E. \
        | 3E FF /2(addr) o32 N.E. \
        | FF /3(addr) o32",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct CallM32 {
    pub esp: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    /// 隐式读（调用参数 / 返回值所在的物理寄存器）；汇编、机器码不打印
    pub implicit_uses: Vec<ValueId>,
    pub addr: Addr,
    pub msize: u16,
    pub enc: EncVariant,
    /// 隐式写（返回值所在的物理寄存器）；汇编、机器码不打印
    #[dtype]
    pub implicit_defs: Vec<Ty>,
}
