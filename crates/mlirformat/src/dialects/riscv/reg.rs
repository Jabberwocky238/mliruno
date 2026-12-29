//! 寄存器类型：通用寄存器 `!riscv.x`（虚拟）/ `!riscv.x<5>`（物理，即 x5 / `t0`），
//! 浮点寄存器 `!riscv.f` / `!riscv.f<10>`（即 f10 / `fa0`）。
//!
//! 寄存器放在值的类型上（SPEC 6.7）：寄存器分配只改值的类型，op 本身不变。
//! 读的位宽由 op 决定：`add` 读满 XLEN，`addw` 读低 32 位，同一个值不必转换。
//! x0 恒为零：读它得到入口处的 live-in（单元 0），写它等于丢弃。

use alloc::string::String;

use mlircontext::{Interners, Ty};

use crate::Body;

/// 通用寄存器类型名
const X: &str = "riscv.x";
/// 浮点寄存器类型名
const F: &str = "riscv.f";

/// ABI 名，下标即编号（汇编打印用这些名字，同 llvm-mc）
const ABI: [&str; 32] = [
    "zero", "ra", "sp", "gp", "tp", "t0", "t1", "t2", "s0", "s1", "a0", "a1", "a2", "a3", "a4", "a5", "a6", "a7", "s2", "s3", "s4", "s5",
    "s6", "s7", "s8", "s9", "s10", "s11", "t3", "t4", "t5", "t6",
];

/// 浮点寄存器的 ABI 名
const FABI: [&str; 32] = [
    "ft0", "ft1", "ft2", "ft3", "ft4", "ft5", "ft6", "ft7", "fs0", "fs1", "fa0", "fa1", "fa2", "fa3", "fa4", "fa5", "fa6", "fa7", "fs2", "fs3",
    "fs4", "fs5", "fs6", "fs7", "fs8", "fs9", "fs10", "fs11", "ft8", "ft9", "ft10", "ft11",
];

/// 浮点寄存器的单元从这里起（与通用寄存器不重叠）
const F_UNIT: u32 = 32;

/// 浮点舍入模式寄存器类型名
const FRM: &str = "riscv.frm";

/// 浮点舍入模式寄存器（`fcsr.frm`）的单元
const FRM_UNIT: u32 = 64;

/// 一类寄存器（通用 / 浮点）：op 的寄存器字段按类取用
pub(super) trait Reg: Copy + Default + Eq + core::fmt::Debug {
    /// 类型名（`riscv.x`）
    const TYPE: &'static str;
    /// 物理寄存器 `n`
    fn phys(n: u8) -> Self;
    fn num(&self) -> Option<u8>;
    /// 读寄存器时的单元
    fn unit(&self) -> u32;
    /// 写寄存器时的单元（`None`：丢弃）
    fn def_unit(&self) -> Option<u32>;
    /// 汇编名；虚拟寄存器返回 `None`
    fn asm_name(&self) -> Option<&'static str>;
    fn from_asm(s: &str) -> Option<Self>;
    fn ty(self, itn: &Interners) -> Ty;
    fn from_ty(itn: &Interners, t: Ty) -> Result<Self, ()>;
}

/// 通用寄存器：编号（`None` 为尚未分配的虚拟寄存器）。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Gpr {
    /// 物理编号 0..=31；`None`：虚拟寄存器
    pub num: Option<u8>,
}

impl Gpr {
    /// 物理寄存器 `x<n>`
    pub const fn x(n: u8) -> Self {
        Self { num: Some(n) }
    }

    /// 零寄存器 x0
    pub const ZERO: Self = Self::x(0);
    /// 栈指针 x2
    pub const SP: Self = Self::x(2);
    /// 返回地址 x1（`ra`）
    pub const RA: Self = Self::x(1);

    /// 读寄存器时的单元：x<n> 为 n。虚拟寄存器返回不与物理寄存器冲突的值。
    pub(super) fn unit(&self) -> u32 {
        self.num.map_or(u32::MAX, u32::from)
    }

    /// 写寄存器时的单元：写 x0 等于丢弃（`None`）
    pub(super) fn def_unit(&self) -> Option<u32> {
        match self.num {
            Some(0) => None,
            _ => Some(self.unit()),
        }
    }

    /// 汇编里的名字（ABI 名）。虚拟寄存器返回 `None`。
    pub(super) fn asm_name(&self) -> Option<&'static str> {
        self.num.map(|n| ABI[usize::from(n & 31)])
    }

    /// 从汇编名读入：ABI 名、`fp`（即 `s0`）或 `x<n>`
    pub(super) fn from_asm(s: &str) -> Option<Self> {
        if let Some(n) = ABI.iter().position(|a| *a == s) {
            return Some(Self::x(n as u8));
        }
        if s == "fp" {
            return Some(Self::x(8));
        }
        let digits = s.strip_prefix('x')?;
        // 不接受前导零与空串
        if digits.is_empty() || (digits.len() > 1 && digits.starts_with('0')) {
            return None;
        }
        let n: u8 = digits.parse().ok()?;
        (n <= 31).then_some(Self::x(n))
    }
}

/// `!<name>` 或 `!<name><n>` 的编号
fn num_of(itn: &Interners, t: Ty, name: &str) -> Result<Option<u8>, ()> {
    let b = Body::of_ty(itn, t, name).ok_or(())?;
    if b.is_empty() {
        return Ok(None);
    }
    b.strip_prefix('<').and_then(|b| b.strip_suffix('>')).unwrap_or(b).trim().parse::<u8>().ok().filter(|&n| n <= 31).map(Some).ok_or(())
}

/// 类型正文里的编号，下标即编号
const NUMS: [&str; 32] = [
    "<0>", "<1>", "<2>", "<3>", "<4>", "<5>", "<6>", "<7>", "<8>", "<9>", "<10>", "<11>", "<12>", "<13>", "<14>", "<15>", "<16>", "<17>",
    "<18>", "<19>", "<20>", "<21>", "<22>", "<23>", "<24>", "<25>", "<26>", "<27>", "<28>", "<29>", "<30>", "<31>",
];

/// 编号为 `num` 的 `!<name>` 类型
fn type_of(itn: &Interners, name: &str, num: Option<u8>) -> Ty {
    match num {
        None => Body::ty(itn, name, ""),
        Some(n) => match NUMS.get(usize::from(n)) {
            Some(b) => Body::ty(itn, name, b),
            None => Body::ty(itn, name, &alloc::format!("<{n}>")),
        },
    }
}

impl Reg for Gpr {
    const TYPE: &'static str = X;

    fn phys(n: u8) -> Self {
        Self::x(n)
    }

    fn num(&self) -> Option<u8> {
        self.num
    }

    fn unit(&self) -> u32 {
        Gpr::unit(self)
    }

    fn def_unit(&self) -> Option<u32> {
        Gpr::def_unit(self)
    }

    fn asm_name(&self) -> Option<&'static str> {
        Gpr::asm_name(self)
    }

    fn from_asm(s: &str) -> Option<Self> {
        Gpr::from_asm(s)
    }

    fn ty(self, itn: &Interners) -> Ty {
        type_of(itn, X, self.num)
    }

    fn from_ty(itn: &Interners, t: Ty) -> Result<Self, ()> {
        num_of(itn, t, X).map(|num| Self { num })
    }
}

/// 浮点寄存器（F / D 扩展）：编号（`None` 为虚拟寄存器）。单精度 op 读写低 32 位（NaN-boxing）。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Fpr {
    /// 物理编号 0..=31；`None`：虚拟寄存器
    pub num: Option<u8>,
}

impl Fpr {
    /// 物理寄存器 `f<n>`
    pub const fn f(n: u8) -> Self {
        Self { num: Some(n) }
    }
}

/// 任一类物理寄存器：`ret` / 调用的隐式写（返回值、调用破坏的寄存器）的类型，同 LLVM MIR 的 `implicit-def $x10`
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnyReg {
    X(Gpr),
    F(Fpr),
}

impl Reg for Fpr {
    const TYPE: &'static str = F;

    fn phys(n: u8) -> Self {
        Self::f(n)
    }

    fn num(&self) -> Option<u8> {
        self.num
    }

    fn unit(&self) -> u32 {
        self.num.map_or(u32::MAX - 1, |n| F_UNIT + u32::from(n))
    }

    fn def_unit(&self) -> Option<u32> {
        Some(Reg::unit(self))
    }

    fn asm_name(&self) -> Option<&'static str> {
        self.num.map(|n| FABI[usize::from(n & 31)])
    }

    /// ABI 名或 `f<n>`
    fn from_asm(s: &str) -> Option<Self> {
        if let Some(n) = FABI.iter().position(|a| *a == s) {
            return Some(Self::f(n as u8));
        }
        let digits = s.strip_prefix('f')?;
        if digits.is_empty() || (digits.len() > 1 && digits.starts_with('0')) {
            return None;
        }
        let n: u8 = digits.parse().ok()?;
        (n <= 31).then_some(Self::f(n))
    }

    fn ty(self, itn: &Interners) -> Ty {
        type_of(itn, F, self.num)
    }

    fn from_ty(itn: &Interners, t: Ty) -> Result<Self, ()> {
        num_of(itn, t, F).map(|num| Self { num })
    }
}

/// op 宏 `asmfmt` / `mcfmt` 用的寄存器 trait（SPEC 6.8.1）
impl crate::Reg for Gpr {
    fn from_type(itn: &Interners, t: Ty) -> Result<Self, ()> {
        Reg::from_ty(itn, t)
    }

    fn ty(self, itn: &Interners) -> Ty {
        Reg::ty(self, itn)
    }

    fn asm_name(&self) -> Option<String> {
        Gpr::asm_name(self).map(String::from)
    }

    fn from_asm(s: &str) -> Option<Self> {
        Gpr::from_asm(s)
    }

    fn num(&self) -> Option<u32> {
        self.num.map(u32::from)
    }

    fn with_num(self, n: u32) -> Option<Self> {
        (n < 32).then(|| Self::x(n as u8))
    }

    fn unit(&self) -> u32 {
        Gpr::unit(self)
    }

    fn def_unit(&self) -> Option<u32> {
        Gpr::def_unit(self)
    }
}

impl crate::Reg for Fpr {
    fn from_type(itn: &Interners, t: Ty) -> Result<Self, ()> {
        Reg::from_ty(itn, t)
    }

    fn ty(self, itn: &Interners) -> Ty {
        Reg::ty(self, itn)
    }

    fn asm_name(&self) -> Option<String> {
        Reg::asm_name(self).map(String::from)
    }

    fn from_asm(s: &str) -> Option<Self> {
        <Self as Reg>::from_asm(s)
    }

    fn num(&self) -> Option<u32> {
        self.num.map(u32::from)
    }

    fn with_num(self, n: u32) -> Option<Self> {
        (n < 32).then(|| Self::f(n as u8))
    }

    fn unit(&self) -> u32 {
        Reg::unit(self)
    }

    fn def_unit(&self) -> Option<u32> {
        Reg::def_unit(self)
    }
}

/// 浮点舍入模式寄存器 `!riscv.frm`（`fcsr` 的 frm 字段）：`rm = dyn` 的浮点 op 隐式读它，
/// 写 `frm` / `fcsr` 的 Zicsr op 隐式写它（同 LLVM 的 `FRM` 隐式 operand）。`fflags` 不建模，同 LLVM。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Frm;

impl crate::Reg for Frm {
    fn from_type(itn: &Interners, t: Ty) -> Result<Self, ()> {
        Body::of_ty(itn, t, FRM).map(|_| Self).ok_or(())
    }

    fn ty(self, itn: &Interners) -> Ty {
        Body::ty(itn, FRM, "")
    }

    fn asm_name(&self) -> Option<String> {
        None
    }

    fn from_asm(_: &str) -> Option<Self> {
        None
    }

    fn num(&self) -> Option<u32> {
        None
    }

    fn with_num(self, _: u32) -> Option<Self> {
        None
    }

    fn unit(&self) -> u32 {
        FRM_UNIT
    }

    fn def_unit(&self) -> Option<u32> {
        Some(FRM_UNIT)
    }
}

/// 固定是 `ra` 的寄存器结果（`call` 等总写它）：类型只能是 `!riscv.x<1>`
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Ra;

impl crate::Reg for Ra {
    fn from_type(itn: &Interners, t: Ty) -> Result<Self, ()> {
        if Gpr::from_ty(itn, t)? == Gpr::RA { Ok(Self) } else { Err(()) }
    }

    fn ty(self, itn: &Interners) -> Ty {
        Reg::ty(Gpr::RA, itn)
    }

    fn asm_name(&self) -> Option<String> {
        crate::Reg::asm_name(&Gpr::RA)
    }

    fn from_asm(s: &str) -> Option<Self> {
        (<Gpr as crate::Reg>::from_asm(s)? == Gpr::RA).then_some(Self)
    }

    fn num(&self) -> Option<u32> {
        crate::Reg::num(&Gpr::RA)
    }

    fn with_num(self, n: u32) -> Option<Self> {
        (Some(n) == crate::Reg::num(&self)).then_some(self)
    }

    fn unit(&self) -> u32 {
        crate::Reg::unit(&Gpr::RA)
    }

    fn def_unit(&self) -> Option<u32> {
        crate::Reg::def_unit(&Gpr::RA)
    }
}

impl Default for AnyReg {
    fn default() -> Self {
        Self::X(Gpr::default())
    }
}

/// 隐式写的结果类型：只收物理寄存器
impl crate::Reg for AnyReg {
    fn from_type(itn: &Interners, t: Ty) -> Result<Self, ()> {
        Gpr::from_ty(itn, t).map(Self::X).or_else(|()| Fpr::from_ty(itn, t).map(Self::F)).ok().filter(|r| crate::Reg::num(r).is_some()).ok_or(())
    }

    fn ty(self, itn: &Interners) -> Ty {
        match self {
            Self::X(g) => Reg::ty(g, itn),
            Self::F(f) => Reg::ty(f, itn),
        }
    }

    fn asm_name(&self) -> Option<String> {
        match self {
            Self::X(g) => crate::Reg::asm_name(g),
            Self::F(f) => crate::Reg::asm_name(f),
        }
    }

    fn from_asm(s: &str) -> Option<Self> {
        <Gpr as crate::Reg>::from_asm(s).map(Self::X).or_else(|| <Fpr as crate::Reg>::from_asm(s).map(Self::F))
    }

    fn num(&self) -> Option<u32> {
        match self {
            Self::X(g) => crate::Reg::num(g),
            Self::F(f) => crate::Reg::num(f),
        }
    }

    fn with_num(self, n: u32) -> Option<Self> {
        match self {
            Self::X(g) => crate::Reg::with_num(g, n).map(Self::X),
            Self::F(f) => crate::Reg::with_num(f, n).map(Self::F),
        }
    }

    fn unit(&self) -> u32 {
        match self {
            Self::X(g) => crate::Reg::unit(g),
            Self::F(f) => crate::Reg::unit(f),
        }
    }

    fn def_unit(&self) -> Option<u32> {
        match self {
            Self::X(g) => crate::Reg::def_unit(g),
            Self::F(f) => crate::Reg::def_unit(f),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names() {
        assert_eq!(Gpr::from_asm("a0"), Some(Gpr::x(10)));
        assert_eq!(Gpr::from_asm("x10"), Some(Gpr::x(10)));
        assert_eq!(Gpr::from_asm("fp"), Some(Gpr::x(8)));
        assert_eq!(Gpr::from_asm("x32"), None);
        assert_eq!(Gpr::from_asm("x05"), None);
        assert_eq!(Gpr::x(8).asm_name(), Some("s0"));
        assert_eq!(Gpr::default().asm_name(), None);
    }

    #[test]
    fn types() {
        let itn = Interners::default();
        let text = |t| crate::Printer::type_text(&itn, t);
        let t = Gpr::x(5).ty(&itn);
        assert_eq!(text(t), "!riscv.x<5>");
        assert_eq!(Gpr::from_ty(&itn, t), Ok(Gpr::x(5)));
        let v = Gpr::default().ty(&itn);
        assert_eq!(text(v), "!riscv.x");
        assert_eq!(Gpr::from_ty(&itn, v), Ok(Gpr::default()));
        let f = Fpr::f(10).ty(&itn);
        assert_eq!(text(f), "!riscv.f<10>");
        assert_eq!(Fpr::from_ty(&itn, f), Ok(Fpr::f(10)));
        assert_eq!(Gpr::from_ty(&itn, f), Err(()));
    }

    #[test]
    fn fp_names() {
        assert_eq!(Fpr::from_asm("fa0"), Some(Fpr::f(10)));
        assert_eq!(Fpr::from_asm("f31"), Some(Fpr::f(31)));
        assert_eq!(Fpr::from_asm("fs11"), Some(Fpr::f(27)));
        assert_eq!(Fpr::from_asm("a0"), None);
        assert_eq!(Fpr::f(8).asm_name(), Some("fs0"));
        assert_ne!(Reg::unit(&Fpr::f(0)), Gpr::ZERO.unit());
    }
}
