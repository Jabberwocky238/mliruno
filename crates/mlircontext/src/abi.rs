//! 调用约定：实参、返回值放在哪。[`ABI`] 是通用接口；各标准约定是实现它的结构体，放在所属目标的方言里（riscv 的
//! `RiscvPsabi`、aarch64 的 `Aapcs64` / `DarwinArm64`、x86 的 `SysV64`）。
//!
//! 只回答位置，不生成 IR：值先按寄存器类拆成部分（[`AbiClass`]，两倍寄存器宽的整数是两个部分），约定给每个部分一个
//! 位置（[`AbiLoc`]）。寄存器用硬件编号（riscv 的 `a0` 是 10、x86-64 的 `rdi` 是 7、aarch64 的 `x0` 是 0），由各目标
//! 换成自己的寄存器类型。

use alloc::vec::Vec;

/// 值的一个部分占哪类寄存器
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AbiClass {
    /// 整数 / 指针，位宽（不超过寄存器宽；两倍宽的整数拆成两个部分）
    Int(u32),
    /// 半精度（`f16` / `bf16`）
    Half,
    /// 单精度
    F32,
    /// 双精度
    F64,
    /// 向量寄存器里的向量，共多少位
    Vec(u32),
}

/// 值的一个部分放在哪
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AbiLoc {
    /// 整数寄存器（硬件编号）；浮点部分放在这里时按位放
    Gpr(u8),
    /// 浮点 / 向量寄存器（硬件编号）
    Fpr(u8),
    /// 栈上：调用时栈指针起的字节偏移
    Stack(i64),
}

/// 一次调用（或一个函数的入口）里约定要知道的事
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct AbiCall {
    /// 变参调用：固定参数的个数（下标不小于它的是变参）；`None` 是非变参
    pub fixed: Option<usize>,
    /// 第一个实参是放结果的地址（`sret`）
    pub sret: bool,
}

/// 实参的分配结果
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct AbiArgs {
    /// 各实参各部分的位置，同输入一一对应（RV32 按整数传的 `f64` 一个部分占两个位置）
    pub locs: Vec<Vec<AbiLoc>>,
    /// 用掉的整数参数寄存器个数
    pub gprs: u8,
    /// 栈上实参占的字节数
    pub stack: i64,
}

/// 调用约定
pub trait ABI: Copy + Default {
    /// 整数参数寄存器的个数
    const GPR_ARGS: u8;
    /// 窄整数的实参与返回值由产生它的一方按 `zeroext` / `signext` 扩展到 32 位（Apple arm64）；否则高位不定，
    /// 使用方自己扩展
    const EXTENDS_NARROW: bool = false;

    /// 第 `i` 个整数参数寄存器（`i` < [`Self::GPR_ARGS`]）的硬件编号
    fn gpr_arg(self, i: u8) -> u8;
    /// 各实参（`vals[i]` 是第 i 个实参的各部分）的位置；放不下为 `None`
    fn args(self, vals: &[Vec<AbiClass>], call: AbiCall) -> Option<AbiArgs>;
    /// 各返回值（同 [`Self::args`] 的分法）的位置，只用返回值寄存器；放不下为 `None`（调用方改用 `sret`）
    fn rets(self, vals: &[Vec<AbiClass>]) -> Option<Vec<Vec<AbiLoc>>>;
}

impl AbiArgs {
    /// 栈上实参区往上再放一个 `size` 字节、按 `align` 对齐的实参，返回它的偏移
    pub fn push_stack(&mut self, size: i64, align: i64) -> i64 {
        self.stack = (self.stack + align - 1) / align * align + size;
        self.stack - size
    }
}
