//! 通用寄存器类型：`!aarch64.x` / `!aarch64.w`（虚拟），`!aarch64.x<5>` / `!aarch64.w<5>`（物理）；
//! 浮点 / SIMD 寄存器类型：`!aarch64.b|h|s|d|q`，同样可带编号 `<n>`。
//!
//! 寄存器放在值的类型上（SPEC 6.7）：寄存器分配只改值的类型，op 本身不变。
//! 编号 31 的含义由 op 决定：有的 op 里是 SP，有的 op 里是零寄存器（[`R31`]）。

use alloc::boxed::Box;
use alloc::format;
use alloc::string::String;
use alloc::vec;

use mlircontext::{Attribute, Extended, Str, Type, TypeTrait};

/// 零寄存器的单元（读到时作为常量 0 的 live-in）
pub(super) const ZR_UNIT: u32 = 32;
/// 条件标志 NZCV 的单元
pub(super) const NZCV_UNIT: u32 = 33;

/// 条件标志类型名
const NZCV: &str = "aarch64.nzcv";
/// 64 位通用寄存器类型名
const X: &str = "aarch64.x";
/// 32 位通用寄存器类型名
const W: &str = "aarch64.w";

/// 通用寄存器：位宽 + 编号（`None` 为尚未分配的虚拟寄存器）。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Gpr {
    /// `true`：64 位 `x`；`false`：32 位 `w`
    pub wide: bool,
    /// 物理编号 0..=31；`None`：虚拟寄存器
    pub num: Option<u8>,
}

/// 编号 31 在某个操作数位置上的含义
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum R31 {
    /// 栈指针 `sp` / `wsp`
    Sp,
    /// 零寄存器 `xzr` / `wzr`
    Zr,
}

impl TypeTrait for Gpr {}

impl Gpr {
    /// 64 位物理寄存器 `x<n>`
    pub const fn x(n: u8) -> Self {
        Self { wide: true, num: Some(n) }
    }

    /// 32 位物理寄存器 `w<n>`
    pub const fn w(n: u8) -> Self {
        Self { wide: false, num: Some(n) }
    }

    /// 读寄存器时的单元（解析时跟踪"寄存器 → 当前值"用）：x<n> 与 w<n> 同一单元 n；
    /// 编号 31 按 `r31` 为 SP（单元 31）或零寄存器（单元 [`ZR_UNIT`]）。虚拟寄存器返回不与物理寄存器冲突的值。
    pub(super) fn unit(&self, r31: R31) -> u32 {
        match (self.num, r31) {
            (None, _) => u32::MAX,
            (Some(31), R31::Zr) => ZR_UNIT,
            (Some(n), _) => u32::from(n),
        }
    }

    /// 写寄存器时的单元：写零寄存器等于丢弃（`None`）
    pub(super) fn def_unit(&self, r31: R31) -> Option<u32> {
        match (self.num, r31) {
            (Some(31), R31::Zr) => None,
            _ => Some(self.unit(r31)),
        }
    }

    /// 汇编里的名字；编号 31 按 `r31` 解释。虚拟寄存器返回 `None`。
    pub(super) fn asm_name(&self, r31: R31) -> Option<String> {
        let n = self.num?;
        Some(match (n, r31, self.wide) {
            (31, R31::Sp, true) => String::from("sp"),
            (31, R31::Sp, false) => String::from("wsp"),
            (31, R31::Zr, true) => String::from("xzr"),
            (31, R31::Zr, false) => String::from("wzr"),
            (n, _, true) => format!("x{n}"),
            (n, _, false) => format!("w{n}"),
        })
    }

    /// 从汇编名读入；`sp`/`wsp` 只在 `r31` 为 [`R31::Sp`] 时接受，`xzr`/`wzr` 只在 [`R31::Zr`] 时接受。
    pub(super) fn from_asm(s: &str, r31: R31) -> Option<Self> {
        match (s, r31) {
            ("sp", R31::Sp) | ("xzr", R31::Zr) => return Some(Self::x(31)),
            ("wsp", R31::Sp) | ("wzr", R31::Zr) => return Some(Self::w(31)),
            _ => {}
        }
        let (wide, digits) = match s.as_bytes().first()? {
            b'x' => (true, &s[1..]),
            b'w' => (false, &s[1..]),
            _ => return None,
        };
        // 不接受前导零与空串
        if digits.is_empty() || (digits.len() > 1 && digits.starts_with('0')) {
            return None;
        }
        let n: u8 = digits.parse().ok()?;
        (n <= 30).then_some(Self { wide, num: Some(n) })
    }
}

impl TryFrom<&Type<'_>> for Gpr {
    type Error = ();

    fn try_from(t: &Type<'_>) -> Result<Self, ()> {
        let Type::Extended(e) = t else { return Err(()) };
        let wide = match &*e.name {
            X => true,
            W => false,
            _ => return Err(()),
        };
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
        Ok(Self { wide, num })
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
        Type::Extended(Box::new(Extended {
            name: Str::from(if r.wide { X } else { W }),
            body: None,
            params,
        }))
    }
}

/// 浮点 / SIMD 寄存器 v<n> 的单元起点：v<n> 为 `FP_UNIT + n`
pub(super) const FP_UNIT: u32 = 64;

/// 浮点 / SIMD 寄存器的访问宽度（汇编里的 `b`/`h`/`s`/`d`/`q`）
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum FpSize {
    /// 8 位 `b`
    B,
    /// 16 位 `h`
    H,
    /// 32 位 `s`
    #[default]
    S,
    /// 64 位 `d`
    D,
    /// 128 位 `q`
    Q,
}

/// 各宽度的（类型名，汇编前缀，位数）
const FP_SIZES: [(FpSize, &str, char, u32); 5] = [
    (FpSize::B, "aarch64.b", 'b', 8),
    (FpSize::H, "aarch64.h", 'h', 16),
    (FpSize::S, "aarch64.s", 's', 32),
    (FpSize::D, "aarch64.d", 'd', 64),
    (FpSize::Q, "aarch64.q", 'q', 128),
];

impl FpSize {
    fn entry(self) -> (FpSize, &'static str, char, u32) {
        FP_SIZES[self as usize]
    }

    /// 位数：8 / 16 / 32 / 64 / 128
    pub(super) fn bits(self) -> u32 {
        self.entry().3
    }

    /// 由位数取回
    pub(super) fn from_bits(bits: u32) -> Option<Self> {
        FP_SIZES.iter().find(|e| e.3 == bits).map(|e| e.0)
    }

    /// 标量浮点指令的 ftype 字段：`s` 00，`d` 01，`h` 11；其余宽度不是浮点数
    pub(super) fn ftype(self) -> Option<u32> {
        match self {
            Self::S => Some(0),
            Self::D => Some(1),
            Self::H => Some(3),
            Self::B | Self::Q => None,
        }
    }

    /// 由 ftype 字段取回
    pub(super) fn from_ftype(t: u32) -> Option<Self> {
        match t & 3 {
            0 => Some(Self::S),
            1 => Some(Self::D),
            3 => Some(Self::H),
            _ => None,
        }
    }
}

/// 浮点 / SIMD 寄存器：访问宽度 + 编号（`None` 为尚未分配的虚拟寄存器）。
///
/// 与 [`Gpr`] 一样，类型上的宽度是定义它的 op 写的宽度；读的宽度由读它的 op 决定（SPEC 6.7）。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Fpr {
    pub size: FpSize,
    /// 物理编号 0..=31；`None`：虚拟寄存器
    pub num: Option<u8>,
}

impl TypeTrait for Fpr {}

impl Fpr {
    /// 物理寄存器
    pub const fn new(size: FpSize, n: u8) -> Self {
        Self { size, num: Some(n) }
    }

    /// 单元：v<n> 的各宽度同一单元
    pub(super) fn unit(&self) -> u32 {
        self.num.map_or(u32::MAX, |n| FP_UNIT + u32::from(n))
    }

    /// 汇编名 `s3`、`d0` 等；虚拟寄存器返回 `None`
    pub(super) fn asm_name(&self) -> Option<String> {
        Some(format!("{}{}", self.size.entry().2, self.num?))
    }

    /// 从汇编名读入
    pub(super) fn from_asm(s: &str) -> Option<Self> {
        let c = s.chars().next()?;
        let size = FP_SIZES.iter().find(|e| e.2 == c)?.0;
        let digits = &s[1..];
        if digits.is_empty() || (digits.len() > 1 && digits.starts_with('0')) {
            return None;
        }
        let n: u8 = digits.parse().ok()?;
        (n <= 31).then_some(Self { size, num: Some(n) })
    }
}

impl TryFrom<&Type<'_>> for Fpr {
    type Error = ();

    fn try_from(t: &Type<'_>) -> Result<Self, ()> {
        let Type::Extended(e) = t else { return Err(()) };
        let size = FP_SIZES.iter().find(|s| s.1 == &*e.name).ok_or(())?.0;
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
        Ok(Self { size, num })
    }
}

impl From<Fpr> for Type<'_> {
    fn from(r: Fpr) -> Self {
        let params = match r.num {
            Some(n) => vec![Attribute::Int {
                lit: Str::from(format!("{n}")),
                ty: None,
            }],
            None => vec![],
        };
        Type::Extended(Box::new(Extended {
            name: Str::from(r.size.entry().1),
            body: None,
            params,
        }))
    }
}

/// 条件标志 NZCV：`adds`/`subs` 等产出，`b.cond`/`csel` 等读入；在 SSA 里是一个类型为 `!aarch64.nzcv` 的值。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Nzcv;

impl TypeTrait for Nzcv {}

impl TryFrom<&Type<'_>> for Nzcv {
    type Error = ();

    fn try_from(t: &Type<'_>) -> Result<Self, ()> {
        match t {
            Type::Extended(e) if &*e.name == NZCV && e.params.is_empty() => Ok(Nzcv),
            _ => Err(()),
        }
    }
}

impl From<Nzcv> for Type<'_> {
    fn from(_: Nzcv) -> Self {
        Type::Extended(Box::new(Extended {
            name: Str::from(NZCV),
            body: None,
            params: vec![],
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn type_round_trip() {
        for r in [Gpr::x(5), Gpr::w(31), Gpr { wide: true, num: None }] {
            let t: Type<'_> = r.into();
            assert_eq!(Gpr::try_from(&t), Ok(r));
        }
    }

    #[test]
    fn asm_names() {
        assert_eq!(Gpr::x(31).asm_name(R31::Sp).as_deref(), Some("sp"));
        assert_eq!(Gpr::w(31).asm_name(R31::Zr).as_deref(), Some("wzr"));
        assert_eq!(Gpr::x(7).asm_name(R31::Zr).as_deref(), Some("x7"));
        assert_eq!(Gpr { wide: true, num: None }.asm_name(R31::Sp), None);
        assert_eq!(Gpr::from_asm("wsp", R31::Sp), Some(Gpr::w(31)));
        assert_eq!(Gpr::from_asm("sp", R31::Zr), None);
        assert_eq!(Gpr::from_asm("x31", R31::Sp), None);
        assert_eq!(Gpr::from_asm("x05", R31::Sp), None);
        assert_eq!(Gpr::from_asm("w30", R31::Zr), Some(Gpr::w(30)));
    }

    #[test]
    fn fpr() {
        for r in [Fpr::new(FpSize::D, 31), Fpr::new(FpSize::H, 0), Fpr { size: FpSize::Q, num: None }] {
            let t: Type<'_> = r.into();
            assert_eq!(Fpr::try_from(&t), Ok(r));
        }
        assert_eq!(Fpr::from_asm("s7"), Some(Fpr::new(FpSize::S, 7)));
        assert_eq!(Fpr::from_asm("q31").and_then(|r| r.asm_name()).as_deref(), Some("q31"));
        assert_eq!(Fpr::from_asm("d32"), None);
        assert_eq!(Fpr::from_asm("x1"), None);
        assert_eq!(FpSize::from_ftype(2), None);
    }
}
