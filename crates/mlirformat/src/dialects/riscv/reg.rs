//! 通用寄存器类型：`!riscv.x`（虚拟），`!riscv.x<5>`（物理，即 x5 / `t0`）。
//!
//! 寄存器放在值的类型上（SPEC 6.7）：寄存器分配只改值的类型，op 本身不变。
//! 读的位宽由 op 决定：`add` 读满 XLEN，`addw` 读低 32 位，同一个值不必转换。
//! x0 恒为零：读它得到入口处的 live-in（单元 0），写它等于丢弃。

use alloc::boxed::Box;
use alloc::format;
use alloc::vec;

use mlircontext::{Attribute, Extended, Str, Type, TypeTrait};

/// 通用寄存器类型名
const X: &str = "riscv.x";

/// ABI 名，下标即编号（汇编打印用这些名字，同 llvm-mc）
const ABI: [&str; 32] = [
    "zero", "ra", "sp", "gp", "tp", "t0", "t1", "t2", "s0", "s1", "a0", "a1", "a2", "a3", "a4", "a5", "a6", "a7", "s2", "s3", "s4", "s5",
    "s6", "s7", "s8", "s9", "s10", "s11", "t3", "t4", "t5", "t6",
];

/// 通用寄存器：编号（`None` 为尚未分配的虚拟寄存器）。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Gpr {
    /// 物理编号 0..=31；`None`：虚拟寄存器
    pub num: Option<u8>,
}

impl TypeTrait for Gpr {}

impl Gpr {
    /// 物理寄存器 `x<n>`
    pub const fn x(n: u8) -> Self {
        Self { num: Some(n) }
    }

    /// 零寄存器 x0
    pub const ZERO: Self = Self::x(0);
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

impl TryFrom<&Type<'_>> for Gpr {
    type Error = ();

    fn try_from(t: &Type<'_>) -> Result<Self, ()> {
        let Type::Extended(e) = t else { return Err(()) };
        if &*e.name != X {
            return Err(());
        }
        // 编号或在 params 里（API 构造），或按原文在 body 里（IR 文字读入：`<5>`）
        let lit = match (e.params.as_slice(), e.body.as_deref()) {
            ([], None) => None,
            ([Attribute::Int { lit, .. }], None) => Some(&**lit),
            ([], Some(b)) => Some(b.strip_prefix('<').and_then(|b| b.strip_suffix('>')).unwrap_or(b).trim()),
            _ => return Err(()),
        };
        let num = match lit {
            None => None,
            Some(lit) => {
                let n: u8 = lit.parse().map_err(|_| ())?;
                if n > 31 {
                    return Err(());
                }
                Some(n)
            }
        };
        Ok(Self { num })
    }
}

impl From<Gpr> for Type<'_> {
    fn from(r: Gpr) -> Self {
        let params = match r.num {
            Some(n) => vec![Attribute::Int {
                lit: Str::from(format!("{n}")),
                ty: None,
            }],
            None => vec![],
        };
        Type::Extended(Box::new(Extended { name: Str::from(X), body: None, params }))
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
        let t: Type<'_> = Gpr::x(5).into();
        assert_eq!(format!("{t}"), "!riscv.x<5>");
        assert_eq!(Gpr::try_from(&t), Ok(Gpr::x(5)));
        let v: Type<'_> = Gpr::default().into();
        assert_eq!(format!("{v}"), "!riscv.x");
        assert_eq!(Gpr::try_from(&v), Ok(Gpr::default()));
    }
}
