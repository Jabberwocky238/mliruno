use super::*;

/// `call`（内存）
#[mlir::op(
    "x86.call_m64",
    asmfmt = "call $addr:m64 \
        | notrack call $addr:m64",
    mcfmt = "FF /2(addr) \
        | 3E FF /2(addr)",
    traits(AttrSizedOperandSegments)
)]
#[derive(PartialEq)]
pub struct CallM64 {
    pub rsp: ValueId,
    pub base: Option<ValueId>,
    pub index: Option<ValueId>,
    /// 隐式读（调用参数 / 返回值所在的物理寄存器）；汇编、机器码不打印
    pub implicit_uses: Vec<ValueId>,
    pub addr: Addr,
    pub enc: EncVariant,
    /// 隐式写（返回值所在的物理寄存器）；汇编、机器码不打印
    #[dtype]
    pub implicit_defs: Vec<Ty>,
}
