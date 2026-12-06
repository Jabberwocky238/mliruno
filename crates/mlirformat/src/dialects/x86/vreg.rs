//! 向量与 AVX-512 / AMX 寄存器类型：`!x86.xmm<n>` / `!x86.ymm<n>` / `!x86.zmm<n>`（n 为 0..32，xmm/ymm/zmm 同一单元），
//! 掩码寄存器 `!x86.k<n>`（0..8），AMX tile 寄存器 `!x86.tmm<n>`（0..8）。不带编号为尚未分配的虚拟寄存器。
//!
//! 上游 x86 向量方言的 op 与机器指令一一对应时是同一个 op（双重身份）：operand 为 `vector<..>` 时是 IR，
//! 寄存器分配把类型换成这里的寄存器类型后即可直接汇编 / 编码。VEX / EVEX 写 xmm/ymm 时清零更高位，
//! 所以三种宽度共用一个寄存器单元。

use alloc::boxed::Box;
use alloc::format;
use alloc::string::String;
use alloc::vec;

use mlircontext::{Attribute, Extended, Str, Type, TypeTrait};

use crate::Reg;

/// 向量寄存器单元的起点（通用寄存器 0..16，EFLAGS 16）
const VEC_UNIT: u32 = 32;
/// 掩码寄存器单元的起点
const K_UNIT: u32 = 64;
/// tile 寄存器单元的起点
const TMM_UNIT: u32 = 72;

/// 向量寄存器的宽度
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum VecWidth {
    /// 128 位 xmm
    #[default]
    X,
    /// 256 位 ymm
    Y,
    /// 512 位 zmm
    Z,
}

impl VecWidth {
    /// 位数
    pub const fn bits(self) -> u32 {
        128 << self as u32
    }

    const fn prefix(self) -> &'static str {
        match self {
            Self::X => "xmm",
            Self::Y => "ymm",
            Self::Z => "zmm",
        }
    }

    const fn type_name(self) -> &'static str {
        match self {
            Self::X => "x86.xmm",
            Self::Y => "x86.ymm",
            Self::Z => "x86.zmm",
        }
    }

    const ALL: [Self; 3] = [Self::X, Self::Y, Self::Z];
}

/// 寄存器类型 `!<name><n>` 的编号：`params` 里（API 构造）或 body 里（IR 文字读入：`<5>`）；没有为 `None`。
/// 不是 `name` 或编号不小于 `limit` 为 `Err`。
fn num_of(t: &Type<'_>, name: &str, limit: u8) -> Result<Option<u8>, ()> {
    let Type::Extended(e) = t else { return Err(()) };
    if &*e.name != name {
        return Err(());
    }
    let lit = match (e.params.as_slice(), e.body.as_deref()) {
        ([], None) => return Ok(None),
        ([Attribute::Int { lit, .. }], None) => &**lit,
        ([], Some(b)) => b.strip_prefix('<').and_then(|b| b.strip_suffix('>')).unwrap_or(b).trim(),
        _ => return Err(()),
    };
    let n: u8 = lit.parse().map_err(|_| ())?;
    if n >= limit {
        return Err(());
    }
    Ok(Some(n))
}

fn type_of(name: &'static str, num: Option<u8>) -> Type<'static> {
    let params = match num {
        Some(n) => vec![Attribute::Int { lit: Str::from(format!("{n}")), ty: None }],
        None => vec![],
    };
    Type::Extended(Box::new(Extended { name: Str::from(name), body: None, params }))
}

/// 汇编名 `<prefix><n>` 的编号（`n < limit`，不接受前导 0）
fn num_of_asm(s: &str, prefix: &str, limit: u8) -> Option<u8> {
    let d = s.strip_prefix(prefix)?;
    if d.is_empty() || (d.len() > 1 && d.starts_with('0')) || !d.bytes().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let n: u8 = d.parse().ok()?;
    (n < limit).then_some(n)
}

/// 向量寄存器：宽度 + 编号（`None` 为虚拟寄存器）
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Vreg {
    pub width: VecWidth,
    /// 物理编号 0..32；`None`：虚拟寄存器
    pub num: Option<u8>,
}

impl TypeTrait for Vreg {}

impl Vreg {
    /// 物理寄存器
    pub const fn new(width: VecWidth, n: u8) -> Self {
        Self { width, num: Some(n) }
    }

    /// 宽度为 `width` 的任一向量寄存器类型
    pub(super) fn of_width(t: &Type<'_>, width: VecWidth) -> Option<Self> {
        Self::from_type(t).ok().filter(|r| r.width == width)
    }
}

impl Reg for Vreg {
    fn from_type(t: &Type<'_>) -> Result<Self, ()> {
        for width in VecWidth::ALL {
            if let Ok(num) = num_of(t, width.type_name(), 32) {
                return Ok(Self { width, num });
            }
        }
        Err(())
    }

    fn to_type(self) -> Type<'static> {
        type_of(self.width.type_name(), self.num)
    }

    fn asm_name(&self) -> Option<String> {
        self.num.map(|n| format!("{}{n}", self.width.prefix()))
    }

    fn from_asm(s: &str) -> Option<Self> {
        VecWidth::ALL.into_iter().find_map(|w| num_of_asm(s, w.prefix(), 32).map(|n| Self::new(w, n)))
    }

    fn num(&self) -> Option<u32> {
        self.num.map(u32::from)
    }

    fn with_num(self, n: u32) -> Option<Self> {
        (n < 32).then(|| Self::new(self.width, n as u8))
    }

    fn unit(&self) -> u32 {
        self.num.map_or(u32::MAX, |n| VEC_UNIT + u32::from(n))
    }

    fn def_unit(&self) -> Option<u32> {
        Some(self.unit())
    }
}

/// 掩码寄存器 k0..k7
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Kreg {
    pub num: Option<u8>,
}

impl TypeTrait for Kreg {}

impl Reg for Kreg {
    fn from_type(t: &Type<'_>) -> Result<Self, ()> {
        num_of(t, "x86.k", 8).map(|num| Self { num })
    }

    fn to_type(self) -> Type<'static> {
        type_of("x86.k", self.num)
    }

    fn asm_name(&self) -> Option<String> {
        self.num.map(|n| format!("k{n}"))
    }

    fn from_asm(s: &str) -> Option<Self> {
        num_of_asm(s, "k", 8).map(|n| Self { num: Some(n) })
    }

    fn num(&self) -> Option<u32> {
        self.num.map(u32::from)
    }

    fn with_num(self, n: u32) -> Option<Self> {
        (n < 8).then_some(Self { num: Some(n as u8) })
    }

    fn unit(&self) -> u32 {
        self.num.map_or(u32::MAX, |n| K_UNIT + u32::from(n))
    }

    fn def_unit(&self) -> Option<u32> {
        Some(self.unit())
    }
}

/// AMX tile 寄存器 tmm0..tmm7
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Tmm {
    pub num: Option<u8>,
}

impl TypeTrait for Tmm {}

impl Reg for Tmm {
    fn from_type(t: &Type<'_>) -> Result<Self, ()> {
        num_of(t, "x86.tmm", 8).map(|num| Self { num })
    }

    fn to_type(self) -> Type<'static> {
        type_of("x86.tmm", self.num)
    }

    fn asm_name(&self) -> Option<String> {
        self.num.map(|n| format!("tmm{n}"))
    }

    fn from_asm(s: &str) -> Option<Self> {
        num_of_asm(s, "tmm", 8).map(|n| Self { num: Some(n) })
    }

    fn num(&self) -> Option<u32> {
        self.num.map(u32::from)
    }

    fn with_num(self, n: u32) -> Option<Self> {
        (n < 8).then_some(Self { num: Some(n as u8) })
    }

    fn unit(&self) -> u32 {
        self.num.map_or(u32::MAX, |n| TMM_UNIT + u32::from(n))
    }

    fn def_unit(&self) -> Option<u32> {
        Some(self.unit())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names() {
        assert_eq!(Vreg::from_asm("ymm13"), Some(Vreg::new(VecWidth::Y, 13)));
        assert_eq!(Vreg::from_asm("zmm31"), Some(Vreg::new(VecWidth::Z, 31)));
        assert_eq!(Vreg::from_asm("xmm32"), None);
        assert_eq!(Vreg::from_asm("xmm01"), None);
        assert_eq!(Kreg::from_asm("k7").and_then(|k| k.num), Some(7));
        assert_eq!(Kreg::from_asm("k8"), None);
        assert_eq!(Tmm::from_asm("tmm3").and_then(|t| t.asm_name()), Some(String::from("tmm3")));
        assert_eq!(Vreg::new(VecWidth::X, 5).unit(), Vreg::new(VecWidth::Z, 5).unit());
    }

    #[test]
    fn types() {
        let t = Vreg::new(VecWidth::Y, 3).to_type();
        assert_eq!(format!("{t}"), "!x86.ymm<3>");
        assert_eq!(Vreg::from_type(&t), Ok(Vreg::new(VecWidth::Y, 3)));
        assert_eq!(Vreg::from_type(&Vreg::default().to_type()), Ok(Vreg::default()));
        assert_eq!(format!("{}", Tmm { num: Some(2) }.to_type()), "!x86.tmm<2>");
        assert_eq!(format!("{}", Kreg { num: None }.to_type()), "!x86.k");
        assert!(Kreg::from_type(&t).is_err());
    }
}
