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

use crate::{Cursor, McBits, ParseError, PropValue, Reg, Cases};
use mlircontext::Slot;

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
        let n = match (e.params.as_slice(), e.body.as_deref()) {
            ([], None) => None,
            ([a @ Attribute::Int { .. }], None) => Some(a.as_i64().and_then(|v| u8::try_from(v).ok()).ok_or(())?),
            ([], Some(b)) => Some(b.strip_prefix('<').and_then(|b| b.strip_suffix('>')).unwrap_or(b).trim().parse::<u8>().map_err(|_| ())?),
            _ => return Err(()),
        };
        let num = match n {
            None => None,
            Some(n) => {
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
            Some(n) => vec![Attribute::bare_int(i64::from(n))],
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
        // 向量寄存器 `!aarch64.v<排列>` 按 128 位的 `q` 算（访存、溢出、寄存器分配）
        let size = FP_SIZES.iter().find(|s| s.1 == &*e.name).map(|s| s.0).or_else(|| super::vreg::is_vtype_name(&e.name).then_some(FpSize::Q)).ok_or(())?;
        let n = match (e.params.as_slice(), e.body.as_deref()) {
            ([], None) => None,
            ([a @ Attribute::Int { .. }], None) => Some(a.as_i64().and_then(|v| u8::try_from(v).ok()).ok_or(())?),
            ([], Some(b)) => Some(b.strip_prefix('<').and_then(|b| b.strip_suffix('>')).unwrap_or(b).trim().parse::<u8>().map_err(|_| ())?),
            _ => return Err(()),
        };
        let num = match n {
            None => None,
            Some(n) => {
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
            Some(n) => vec![Attribute::bare_int(i64::from(n))],
            None => vec![],
        };
        Type::Extended(Box::new(Extended {
            name: Str::from(r.size.entry().1),
            body: None,
            params,
        }))
    }
}

/// 访存数据寄存器的种类：通用 `w` / `x`，或浮点 / SIMD `b` / `h` / `s` / `d` / `q`
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum DataKind {
    /// 32 位通用寄存器
    W,
    /// 64 位通用寄存器
    #[default]
    X,
    /// 浮点 / SIMD 寄存器
    Fp(FpSize),
}

impl DataKind {
    pub(super) const fn is_fp(self) -> bool {
        matches!(self, Self::Fp(_))
    }
}

/// 访存的数据寄存器：通用寄存器（编号 31 为零寄存器）或浮点 / SIMD 寄存器
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DataReg {
    Gpr(Gpr),
    Fpr(Fpr),
}

impl Default for DataReg {
    fn default() -> Self {
        Self::Gpr(Gpr::default())
    }
}

impl DataReg {
    /// 种类与宽度
    pub(super) const fn kind(&self) -> DataKind {
        match self {
            Self::Gpr(g) if g.wide => DataKind::X,
            Self::Gpr(_) => DataKind::W,
            Self::Fpr(f) => DataKind::Fp(f.size),
        }
    }

    /// 编号；`None` 为虚拟寄存器
    pub(super) const fn num(&self) -> Option<u8> {
        match self {
            Self::Gpr(g) => g.num,
            Self::Fpr(f) => f.num,
        }
    }

    /// 按 `kind` 的种类与宽度、`num` 的编号拼出
    pub(super) const fn with(kind: DataKind, num: Option<u8>) -> Self {
        match kind {
            DataKind::W => Self::Gpr(Gpr { wide: false, num }),
            DataKind::X => Self::Gpr(Gpr { wide: true, num }),
            DataKind::Fp(size) => Self::Fpr(Fpr { size, num }),
        }
    }

    pub(super) fn unit(&self) -> u32 {
        match self {
            Self::Gpr(g) => g.unit(R31::Zr),
            Self::Fpr(f) => f.unit(),
        }
    }

    pub(super) fn def_unit(&self) -> Option<u32> {
        match self {
            Self::Gpr(g) => g.def_unit(R31::Zr),
            Self::Fpr(f) => Some(f.unit()),
        }
    }

    /// 汇编名；虚拟寄存器返回 `None`
    pub(super) fn asm_name(&self) -> Option<String> {
        match self {
            Self::Gpr(g) => g.asm_name(R31::Zr),
            Self::Fpr(f) => f.asm_name(),
        }
    }

    /// 从汇编名读入：先认通用寄存器，再认浮点 / SIMD 寄存器
    pub(super) fn from_asm(s: &str) -> Option<Self> {
        Gpr::from_asm(s, R31::Zr).map(Self::Gpr).or_else(|| Fpr::from_asm(s).map(Self::Fpr))
    }
}

impl TryFrom<&Type<'_>> for DataReg {
    type Error = ();

    fn try_from(t: &Type<'_>) -> Result<Self, ()> {
        Gpr::try_from(t).map(Self::Gpr).or_else(|()| Fpr::try_from(t).map(Self::Fpr))
    }
}

impl From<DataReg> for Type<'_> {
    fn from(r: DataReg) -> Self {
        match r {
            DataReg::Gpr(g) => g.into(),
            DataReg::Fpr(f) => f.into(),
        }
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

/// 通用寄存器，编号 31 为栈指针 `sp` / `wsp`（SPEC 6.8.1：编号 31 的含义放在类型上）。
/// 值的类型与 [`Gpr`] 相同（`!aarch64.x<31>`），区别只在汇编名与寄存器单元。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct GprSp {
    /// `true`：64 位 `x` / `sp`；`false`：32 位 `w` / `wsp`
    pub wide: bool,
    /// 物理编号 0..=31（31 为 SP）；`None`：虚拟寄存器
    pub num: Option<u8>,
}

impl From<GprSp> for Gpr {
    fn from(r: GprSp) -> Self {
        Self { wide: r.wide, num: r.num }
    }
}

impl From<Gpr> for GprSp {
    fn from(r: Gpr) -> Self {
        Self { wide: r.wide, num: r.num }
    }
}

impl Reg for Gpr {
    fn from_type(t: &Type<'_>) -> Result<Self, ()> {
        Self::try_from(t)
    }

    fn to_type(self) -> Type<'static> {
        self.into()
    }

    fn asm_name(&self) -> Option<String> {
        Gpr::asm_name(self, R31::Zr)
    }

    fn from_asm(s: &str) -> Option<Self> {
        Gpr::from_asm(s, R31::Zr)
    }

    fn num(&self) -> Option<u32> {
        self.num.map(u32::from)
    }

    fn with_num(self, n: u32) -> Option<Self> {
        (n <= 31).then_some(Self { num: Some(n as u8), ..self })
    }

    fn unit(&self) -> u32 {
        Gpr::unit(self, R31::Zr)
    }

    fn def_unit(&self) -> Option<u32> {
        Gpr::def_unit(self, R31::Zr)
    }
}

impl Reg for GprSp {
    fn from_type(t: &Type<'_>) -> Result<Self, ()> {
        Gpr::try_from(t).map(Self::from)
    }

    fn to_type(self) -> Type<'static> {
        Gpr::from(self).into()
    }

    fn asm_name(&self) -> Option<String> {
        Gpr::from(*self).asm_name(R31::Sp)
    }

    fn from_asm(s: &str) -> Option<Self> {
        Gpr::from_asm(s, R31::Sp).map(Self::from)
    }

    fn num(&self) -> Option<u32> {
        self.num.map(u32::from)
    }

    fn with_num(self, n: u32) -> Option<Self> {
        (n <= 31).then_some(Self { num: Some(n as u8), ..self })
    }

    fn unit(&self) -> u32 {
        Gpr::from(*self).unit(R31::Sp)
    }

    fn def_unit(&self) -> Option<u32> {
        Gpr::from(*self).def_unit(R31::Sp)
    }
}

/// 按固定位宽读写的通用寄存器（编号 31 为零寄存器）：`GprW` 读成 `w<n>`、`GprX` 读成 `x<n>`，与值类型上写的宽度无关
/// （读宽由 op 决定，SPEC 6.7）。用于位宽固定的操作数，如 `smaddl` 的 Rn/Rm（W）与 Rd/Ra（X）。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct GprW {
    /// 物理编号 0..=31；`None`：虚拟寄存器
    pub num: Option<u8>,
}

/// 见 [`GprW`]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct GprX {
    /// 物理编号 0..=31；`None`：虚拟寄存器
    pub num: Option<u8>,
}

impl From<GprX> for Gpr {
    fn from(r: GprX) -> Self {
        Self { wide: true, num: r.num }
    }
}

impl From<Gpr> for GprX {
    fn from(r: Gpr) -> Self {
        Self { num: r.num }
    }
}

impl Reg for GprW {
    fn from_type(t: &Type<'_>) -> Result<Self, ()> {
        Gpr::try_from(t).map(|g| Self { num: g.num })
    }

    fn to_type(self) -> Type<'static> {
        Gpr { wide: false, num: self.num }.into()
    }

    fn asm_name(&self) -> Option<String> {
        Gpr { wide: false, num: self.num }.asm_name(R31::Zr)
    }

    fn from_asm(s: &str) -> Option<Self> {
        Gpr::from_asm(s, R31::Zr).filter(|g| !g.wide).map(|g| Self { num: g.num })
    }

    fn num(&self) -> Option<u32> {
        self.num.map(u32::from)
    }

    fn with_num(self, n: u32) -> Option<Self> {
        (n <= 31).then_some(Self { num: Some(n as u8) })
    }

    fn unit(&self) -> u32 {
        Gpr { wide: false, num: self.num }.unit(R31::Zr)
    }

    fn def_unit(&self) -> Option<u32> {
        Gpr { wide: false, num: self.num }.def_unit(R31::Zr)
    }
}

impl Reg for GprX {
    fn from_type(t: &Type<'_>) -> Result<Self, ()> {
        Gpr::try_from(t).map(|g| Self { num: g.num })
    }

    fn to_type(self) -> Type<'static> {
        Gpr { wide: true, num: self.num }.into()
    }

    fn asm_name(&self) -> Option<String> {
        Gpr { wide: true, num: self.num }.asm_name(R31::Zr)
    }

    fn from_asm(s: &str) -> Option<Self> {
        Gpr::from_asm(s, R31::Zr).filter(|g| g.wide).map(|g| Self { num: g.num })
    }

    fn num(&self) -> Option<u32> {
        self.num.map(u32::from)
    }

    fn with_num(self, n: u32) -> Option<Self> {
        (n <= 31).then_some(Self { num: Some(n as u8) })
    }

    fn unit(&self) -> u32 {
        Gpr { wide: true, num: self.num }.unit(R31::Zr)
    }

    fn def_unit(&self) -> Option<u32> {
        Gpr { wide: true, num: self.num }.def_unit(R31::Zr)
    }
}

impl Reg for Fpr {
    fn from_type(t: &Type<'_>) -> Result<Self, ()> {
        Self::try_from(t)
    }

    fn to_type(self) -> Type<'static> {
        self.into()
    }

    fn asm_name(&self) -> Option<String> {
        Fpr::asm_name(self)
    }

    fn from_asm(s: &str) -> Option<Self> {
        Fpr::from_asm(s)
    }

    fn num(&self) -> Option<u32> {
        self.num.map(u32::from)
    }

    fn with_num(self, n: u32) -> Option<Self> {
        (n <= 31).then_some(Self { num: Some(n as u8), ..self })
    }

    fn unit(&self) -> u32 {
        Fpr::unit(self)
    }

    fn def_unit(&self) -> Option<u32> {
        Some(Fpr::unit(self))
    }
}

/// 64 位通用寄存器，编号 31 为栈指针 `sp`（同 [`GprX`]，读写宽度固定、与值类型上写的无关）：访存的基址
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct GprXSp {
    /// 物理编号 0..=31（31 为 SP）；`None`：虚拟寄存器
    pub num: Option<u8>,
}

impl From<GprXSp> for Gpr {
    fn from(r: GprXSp) -> Self {
        Self { wide: true, num: r.num }
    }
}

impl From<Gpr> for GprXSp {
    fn from(r: Gpr) -> Self {
        Self { num: r.num }
    }
}

impl Reg for GprXSp {
    fn from_type(t: &Type<'_>) -> Result<Self, ()> {
        Gpr::try_from(t).map(Self::from)
    }

    fn to_type(self) -> Type<'static> {
        Gpr::from(self).into()
    }

    fn asm_name(&self) -> Option<String> {
        Gpr::from(*self).asm_name(R31::Sp)
    }

    fn from_asm(s: &str) -> Option<Self> {
        Gpr::from_asm(s, R31::Sp).filter(|g| g.wide).map(Self::from)
    }

    fn num(&self) -> Option<u32> {
        self.num.map(u32::from)
    }

    fn with_num(self, n: u32) -> Option<Self> {
        (n <= 31).then_some(Self { num: Some(n as u8) })
    }

    fn unit(&self) -> u32 {
        Gpr::from(*self).unit(R31::Sp)
    }

    fn def_unit(&self) -> Option<u32> {
        Gpr::from(*self).def_unit(R31::Sp)
    }
}

/// 按固定宽度读写的浮点 / 向量寄存器（同 [`GprX`]）：`S` 是 [`FpSize`] 的序号（`b` 0、`h` 1、`s` 2、`d` 3、`q` 4）。
/// 用于宽度由指令定死的操作数（`addv <Bd>`、`ldp <Qt>`），机器码读回时宽度不靠类型的缺省值
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FprN<const S: u8> {
    /// 物理编号 0..=31；`None`：虚拟寄存器
    pub num: Option<u8>,
}

/// `b` 寄存器
pub type FprB = FprN<0>;
/// `h` 寄存器
pub type FprH = FprN<1>;
/// `s` 寄存器
pub type FprS = FprN<2>;
/// `d` 寄存器
pub type FprD = FprN<3>;
/// `q` 寄存器
pub type FprQ = FprN<4>;

impl<const S: u8> FprN<S> {
    /// 宽度
    pub const fn size() -> FpSize {
        match S {
            0 => FpSize::B,
            1 => FpSize::H,
            2 => FpSize::S,
            3 => FpSize::D,
            _ => FpSize::Q,
        }
    }

    const fn fpr(self) -> Fpr {
        Fpr { size: Self::size(), num: self.num }
    }
}

impl<const S: u8> From<FprN<S>> for Fpr {
    fn from(r: FprN<S>) -> Self {
        r.fpr()
    }
}

impl<const S: u8> From<Fpr> for FprN<S> {
    fn from(r: Fpr) -> Self {
        Self { num: r.num }
    }
}

impl<const S: u8> Reg for FprN<S> {
    fn from_type(t: &Type<'_>) -> Result<Self, ()> {
        Fpr::try_from(t).map(Self::from)
    }

    fn to_type(self) -> Type<'static> {
        self.fpr().into()
    }

    fn asm_name(&self) -> Option<String> {
        Fpr::asm_name(&self.fpr())
    }

    fn from_asm(s: &str) -> Option<Self> {
        Fpr::from_asm(s).filter(|f| f.size == Self::size()).map(Self::from)
    }

    fn num(&self) -> Option<u32> {
        self.num.map(u32::from)
    }

    fn with_num(self, n: u32) -> Option<Self> {
        (n <= 31).then_some(Self { num: Some(n as u8) })
    }

    fn unit(&self) -> u32 {
        Fpr::unit(&self.fpr())
    }

    fn def_unit(&self) -> Option<u32> {
        Some(Fpr::unit(&self.fpr()))
    }
}

/// 标量浮点寄存器：只有 `h` / `s` / `d` 三种宽度（标量浮点运算的操作数）；其余同 [`Fpr`]。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FloatReg {
    pub size: FpSize,
    /// 物理编号 0..=31；`None`：虚拟寄存器
    pub num: Option<u8>,
}

impl FloatReg {
    fn fpr(self) -> Fpr {
        Fpr { size: self.size, num: self.num }
    }

    fn of(r: Fpr) -> Option<Self> {
        r.size.ftype().map(|_| Self { size: r.size, num: r.num })
    }
}

impl Reg for FloatReg {
    /// 任一浮点 / SIMD 寄存器类型都行（向量的第 0 道当标量读）：`b` / `q` / 向量给个占位宽度 `s`，
    /// 读宽由读它的 op 的绑定组（`{rd.size, rn.size, ..}`）定
    fn from_type(t: &Type<'_>) -> Result<Self, ()> {
        let f = Fpr::try_from(t)?;
        Ok(Self::of(f).unwrap_or(Self { size: FpSize::S, num: f.num }))
    }

    fn to_type(self) -> Type<'static> {
        self.fpr().into()
    }

    fn asm_name(&self) -> Option<String> {
        self.fpr().asm_name()
    }

    fn from_asm(s: &str) -> Option<Self> {
        Fpr::from_asm(s).and_then(Self::of)
    }

    fn num(&self) -> Option<u32> {
        self.num.map(u32::from)
    }

    fn with_num(self, n: u32) -> Option<Self> {
        (n <= 31).then_some(Self { num: Some(n as u8), ..self })
    }

    fn unit(&self) -> u32 {
        self.fpr().unit()
    }

    fn def_unit(&self) -> Option<u32> {
        Some(self.fpr().unit())
    }
}

/// 标量浮点指令的 ftype 字段（`s` 00，`d` 01，`h` 11）
impl McBits for FpSize {
    const SIGNED: bool = false;

    fn to_bits(&self) -> Option<i64> {
        self.ftype().map(i64::from)
    }

    fn from_bits(v: i64) -> Option<Self> {
        Self::from_ftype(v as u32)
    }
}

/// IR 里写位数（`[size = 64]`）
impl PropValue for FpSize {
    fn from_attr(itn: &mlircontext::Interners, a: Option<&Attribute<'_>>, spec: &Slot) -> Result<Self, ()> {
        u32::from_attr(itn, a, spec).and_then(|b| Self::from_bits(b).ok_or(()))
    }

    fn to_attr(&self, itn: &mlircontext::Interners, spec: &Slot) -> Option<Attribute<'static>> {
        self.bits().to_attr(itn, spec)
    }

    fn parse(p: &mut Cursor<'_, '_>, spec: &Slot) -> Result<Self, ParseError> {
        let b = u32::parse(p, spec)?;
        Self::from_bits(b).map_or_else(|| p.err(format!("{b} 不是浮点宽度")), Ok)
    }

    fn print(&self, itn: &mlircontext::Interners, spec: &Slot) -> String {
        self.bits().print(itn, spec)
    }

    fn present(&self, _: &mlircontext::Interners, _: &Slot) -> bool {
        true
    }

    fn absent(_: &mlircontext::Interners, _: &Slot) -> Self {
        Self::S
    }

    fn ahead(p: &mut Cursor<'_, '_>, spec: &Slot) -> bool {
        u32::ahead(p, spec)
    }
}

impl Reg for Nzcv {
    fn from_type(t: &Type<'_>) -> Result<Self, ()> {
        Self::try_from(t)
    }

    fn to_type(self) -> Type<'static> {
        self.into()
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
        NZCV_UNIT
    }

    fn def_unit(&self) -> Option<u32> {
        Some(NZCV_UNIT)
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

/// 数据种类写成汇编里寄存器名的首字母
impl Cases for DataKind {
    const CASES: &'static [(&'static str, i64)] = &[("w", 0), ("x", 1), ("b", 2), ("h", 3), ("s", 4), ("d", 5), ("q", 6)];

    fn index(self) -> i64 {
        match self {
            Self::W => 0,
            Self::X => 1,
            Self::Fp(size) => 2 + size as i64,
        }
    }

    fn from_index(i: i64) -> Option<Self> {
        match i {
            0 => Some(Self::W),
            1 => Some(Self::X),
            _ => FP_SIZES.get(usize::try_from(i - 2).ok()?).map(|e| Self::Fp(e.0)),
        }
    }
}

impl Reg for DataReg {
    fn from_type(t: &Type<'_>) -> Result<Self, ()> {
        Self::try_from(t)
    }

    fn to_type(self) -> Type<'static> {
        self.into()
    }

    fn asm_name(&self) -> Option<String> {
        DataReg::asm_name(self)
    }

    fn from_asm(s: &str) -> Option<Self> {
        DataReg::from_asm(s)
    }

    fn num(&self) -> Option<u32> {
        DataReg::num(self).map(u32::from)
    }

    fn with_num(self, n: u32) -> Option<Self> {
        (n <= 31).then_some(Self::with(self.kind(), Some(n as u8)))
    }

    fn unit(&self) -> u32 {
        DataReg::unit(self)
    }

    fn def_unit(&self) -> Option<u32> {
        DataReg::def_unit(self)
    }
}
