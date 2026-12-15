//! SIMD 向量寄存器：汇编写 `v<n>.<排列>`（`v0.4s`、`v3.16b`），类型 `!aarch64.v4s` / `!aarch64.v4s<3>`（排列在类型名上）。
//!
//! 排列（arrangement）= Q 位（64 / 128 位）+ 元素宽度。同一个寄存器按哪种排列读由读它的 op 决定（SPEC 6.7）：
//! op 宏 mcfmt 的绑定组（`{rd.q, rn.q, rm.q}:1`、`{rd.size, rn.size, rm.size}:2`）打印 / 编码时把 operand 的排列改成结果的，
//! 所以 operand 的值是什么类型都行（溢出后重载回来的是 `!aarch64.q`），只要是浮点 / SIMD 寄存器。
//! 寄存器单元同 [`Fpr`]：`v<n>` 与 `q<n>` / `d<n>` / `s<n>` 是同一个单元。
//!
//! 三种寄存器类型对应三类指令的排列：
//! - [`VReg`]：整数运算，`8b` `16b` `4h` `8h` `2s` `4s` `1d` `2d`（元素宽度编在 size 字段）；
//! - [`VRegF`]：浮点运算，`2s` `4s` `2d`（元素宽度编在 sz 位）；
//! - [`VBytes`]：按位运算、`ext`、`tbl`，只有 `8b` `16b`。

use alloc::boxed::Box;
use alloc::format;
use alloc::string::String;
use alloc::vec;

use mlircontext::{Attribute, Extended, Str, Type, TypeTrait};

use super::reg::{FP_UNIT, FpSize, Fpr};
use crate::{McBits, Reg};

/// 向量元素宽度（size 字段：`b` 00、`h` 01、`s` 10、`d` 11）
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum VSize {
    #[default]
    B,
    H,
    S,
    D,
}

impl VSize {
    /// 元素位数
    pub const fn bits(self) -> u32 {
        8 << self as u32
    }

    /// 由元素位数取回
    pub const fn from_bits(bits: u32) -> Option<Self> {
        match bits {
            8 => Some(Self::B),
            16 => Some(Self::H),
            32 => Some(Self::S),
            64 => Some(Self::D),
            _ => None,
        }
    }

    const fn letter(self) -> char {
        match self {
            Self::B => 'b',
            Self::H => 'h',
            Self::S => 's',
            Self::D => 'd',
        }
    }
}

impl McBits for VSize {
    const SIGNED: bool = false;

    fn to_bits(&self) -> Option<i64> {
        Some(*self as i64)
    }

    fn from_bits(v: i64) -> Option<Self> {
        match v & 3 {
            0 => Some(Self::B),
            1 => Some(Self::H),
            2 => Some(Self::S),
            _ => Some(Self::D),
        }
    }
}

/// 排列：（Q 位，元素宽度）
pub(super) fn arrangement(q: bool, size: VSize) -> String {
    format!("{}{}", (if q { 128 } else { 64 }) / size.bits(), size.letter())
}

/// 读排列 `4s`、`16b` …
pub(super) fn parse_arrangement(s: &str) -> Option<(bool, VSize)> {
    let c = s.chars().last()?;
    let n: u32 = s[..s.len() - 1].parse().ok()?;
    let size = [VSize::B, VSize::H, VSize::S, VSize::D].into_iter().find(|z| z.letter() == c)?;
    match n * size.bits() {
        64 => Some((false, size)),
        128 => Some((true, size)),
        _ => None,
    }
}

/// 类型 `!aarch64.v<排列>`（可带编号）
fn vtype(q: bool, size: VSize, num: Option<u8>) -> Type<'static> {
    let params = match num {
        Some(n) => vec![Attribute::Int { lit: Str::from(format!("{n}")), ty: None }],
        None => vec![],
    };
    Type::Extended(Box::new(Extended { name: Str::from(format!("aarch64.v{}", arrangement(q, size))), body: None, params }))
}

/// 类型里的（排列, 编号）：`!aarch64.v<排列>` 带排列；别的浮点 / SIMD 寄存器类型（`q`、`d` …）排列为 `None`，由 op 定
fn of_type(t: &Type<'_>) -> Result<(Option<(bool, VSize)>, Option<u8>), ()> {
    let f = Fpr::try_from(t)?;
    let Type::Extended(e) = t else { return Err(()) };
    let arr = e.name.strip_prefix("aarch64.v").and_then(parse_arrangement);
    Ok((arr, f.num))
}

/// 类型名是向量寄存器 `!aarch64.v<排列>`
pub(super) fn is_vtype_name(name: &str) -> bool {
    name.strip_prefix("aarch64.v").and_then(parse_arrangement).is_some()
}

/// `v<n>.<排列>` 的（编号, 排列）
fn parse_asm(s: &str) -> Option<(u8, bool, VSize)> {
    let rest = s.strip_prefix('v')?;
    let (n, arr) = rest.split_once('.')?;
    if n.is_empty() || (n.len() > 1 && n.starts_with('0')) {
        return None;
    }
    let n: u8 = n.parse().ok()?;
    let (q, size) = parse_arrangement(arr)?;
    (n <= 31).then_some((n, q, size))
}

/// 整数向量寄存器：Q 位、元素宽度、编号（`None` 为虚拟寄存器）
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct VReg {
    pub q: bool,
    pub size: VSize,
    pub num: Option<u8>,
}

impl TypeTrait for VReg {}

impl VReg {
    /// 128 位、元素 `size` 的虚拟寄存器
    pub const fn q(size: VSize) -> Self {
        Self { q: true, size, num: None }
    }
}

impl Reg for VReg {
    fn from_type(t: &Type<'_>) -> Result<Self, ()> {
        let (arr, num) = of_type(t)?;
        let (q, size) = arr.unwrap_or((true, VSize::B));
        Ok(Self { q, size, num })
    }

    fn to_type(self) -> Type<'static> {
        vtype(self.q, self.size, self.num)
    }

    fn asm_name(&self) -> Option<String> {
        Some(format!("v{}.{}", self.num?, arrangement(self.q, self.size)))
    }

    fn from_asm(s: &str) -> Option<Self> {
        let (n, q, size) = parse_asm(s)?;
        // `1d` 不是整数向量运算的排列
        (q || size != VSize::D).then_some(Self { q, size, num: Some(n) })
    }

    fn num(&self) -> Option<u32> {
        self.num.map(u32::from)
    }

    fn with_num(self, n: u32) -> Option<Self> {
        (n <= 31).then_some(Self { num: Some(n as u8), ..self })
    }

    fn unit(&self) -> u32 {
        self.num.map_or(u32::MAX, |n| FP_UNIT + u32::from(n))
    }

    fn def_unit(&self) -> Option<u32> {
        Some(self.unit())
    }
}

/// 浮点向量寄存器：Q 位、sz 位（0 单精度、1 双精度）、编号；`1d` 不存在
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct VRegF {
    pub q: bool,
    pub sz: bool,
    pub num: Option<u8>,
}

impl TypeTrait for VRegF {}

impl VRegF {
    /// 128 位虚拟寄存器：`4s`（`double` 为假）或 `2d`
    pub const fn q(double: bool) -> Self {
        Self { q: true, sz: double, num: None }
    }

    const fn size(self) -> VSize {
        if self.sz { VSize::D } else { VSize::S }
    }
}

impl Reg for VRegF {
    fn from_type(t: &Type<'_>) -> Result<Self, ()> {
        let (arr, num) = of_type(t)?;
        let (q, size) = arr.filter(|(_, z)| matches!(z, VSize::S | VSize::D)).unwrap_or((true, VSize::S));
        Ok(Self { q, sz: size == VSize::D, num })
    }

    fn to_type(self) -> Type<'static> {
        vtype(self.q, self.size(), self.num)
    }

    fn asm_name(&self) -> Option<String> {
        Some(format!("v{}.{}", self.num?, arrangement(self.q, self.size())))
    }

    fn from_asm(s: &str) -> Option<Self> {
        let (n, q, size) = parse_asm(s)?;
        match (q, size) {
            (_, VSize::S) | (true, VSize::D) => Some(Self { q, sz: size == VSize::D, num: Some(n) }),
            _ => None,
        }
    }

    fn num(&self) -> Option<u32> {
        self.num.map(u32::from)
    }

    fn with_num(self, n: u32) -> Option<Self> {
        (n <= 31).then_some(Self { num: Some(n as u8), ..self })
    }

    fn unit(&self) -> u32 {
        self.num.map_or(u32::MAX, |n| FP_UNIT + u32::from(n))
    }

    fn def_unit(&self) -> Option<u32> {
        Some(self.unit())
    }
}

/// 按字节的向量寄存器：`8b` / `16b`
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct VBytes {
    pub q: bool,
    pub num: Option<u8>,
}

impl TypeTrait for VBytes {}

impl VBytes {
    /// 128 位虚拟寄存器（`16b`）
    pub const Q: Self = Self { q: true, num: None };
}

impl Reg for VBytes {
    fn from_type(t: &Type<'_>) -> Result<Self, ()> {
        let (arr, num) = of_type(t)?;
        Ok(Self { q: arr.is_none_or(|(q, _)| q), num })
    }

    fn to_type(self) -> Type<'static> {
        vtype(self.q, VSize::B, self.num)
    }

    fn asm_name(&self) -> Option<String> {
        Some(format!("v{}.{}", self.num?, arrangement(self.q, VSize::B)))
    }

    fn from_asm(s: &str) -> Option<Self> {
        let (n, q, size) = parse_asm(s)?;
        (size == VSize::B).then_some(Self { q, num: Some(n) })
    }

    fn num(&self) -> Option<u32> {
        self.num.map(u32::from)
    }

    fn with_num(self, n: u32) -> Option<Self> {
        (n <= 31).then_some(Self { num: Some(n as u8), ..self })
    }

    fn unit(&self) -> u32 {
        self.num.map_or(u32::MAX, |n| FP_UNIT + u32::from(n))
    }

    fn def_unit(&self) -> Option<u32> {
        Some(self.unit())
    }
}

/// `tbl` 的表寄存器：总按 `16b` 读
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct VTable {
    pub num: Option<u8>,
}

impl TypeTrait for VTable {}

impl Reg for VTable {
    fn from_type(t: &Type<'_>) -> Result<Self, ()> {
        of_type(t).map(|(_, num)| Self { num })
    }

    fn to_type(self) -> Type<'static> {
        vtype(true, VSize::B, self.num)
    }

    fn asm_name(&self) -> Option<String> {
        Some(format!("v{}.16b", self.num?))
    }

    fn from_asm(s: &str) -> Option<Self> {
        let (n, q, size) = parse_asm(s)?;
        (q && size == VSize::B).then_some(Self { num: Some(n) })
    }

    fn num(&self) -> Option<u32> {
        self.num.map(u32::from)
    }

    fn with_num(self, n: u32) -> Option<Self> {
        (n <= 31).then_some(Self { num: Some(n as u8) })
    }

    fn unit(&self) -> u32 {
        self.num.map_or(u32::MAX, |n| FP_UNIT + u32::from(n))
    }

    fn def_unit(&self) -> Option<u32> {
        Some(self.unit())
    }
}

/// 排列固定的向量寄存器：`pmull` 的 `v<n>.1q`（结果）与 `v<n>.1d`（源）。类型就是普通的 `q` / `d`
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct VOne<const Q: bool> {
    pub num: Option<u8>,
}

impl<const Q: bool> TypeTrait for VOne<Q> {}

impl<const Q: bool> VOne<Q> {
    const SUFFIX: &'static str = if Q { "1q" } else { "1d" };
}

impl<const Q: bool> Reg for VOne<Q> {
    fn from_type(t: &Type<'_>) -> Result<Self, ()> {
        Fpr::try_from(t).map(|f| Self { num: f.num })
    }

    fn to_type(self) -> Type<'static> {
        Fpr { size: if Q { FpSize::Q } else { FpSize::D }, num: self.num }.into()
    }

    fn asm_name(&self) -> Option<String> {
        Some(format!("v{}.{}", self.num?, Self::SUFFIX))
    }

    fn from_asm(s: &str) -> Option<Self> {
        let rest = s.strip_prefix('v')?;
        let (n, arr) = rest.split_once('.')?;
        if arr != Self::SUFFIX || n.is_empty() || (n.len() > 1 && n.starts_with('0')) {
            return None;
        }
        let n: u8 = n.parse().ok()?;
        (n <= 31).then_some(Self { num: Some(n) })
    }

    fn num(&self) -> Option<u32> {
        self.num.map(u32::from)
    }

    fn with_num(self, n: u32) -> Option<Self> {
        (n <= 31).then_some(Self { num: Some(n as u8) })
    }

    fn unit(&self) -> u32 {
        self.num.map_or(u32::MAX, |n| FP_UNIT + u32::from(n))
    }

    fn def_unit(&self) -> Option<u32> {
        Some(self.unit())
    }
}

/// `pmull` 的结果寄存器 `v<n>.1q`
pub type V1q = VOne<true>;
/// `pmull` 的源寄存器 `v<n>.1d`
pub type V1d = VOne<false>;

/// 排列固定的向量寄存器 `v<n>.<排列>`：`Q` 为 128 位，`S` 为元素宽度（0 b、1 h、2 s、3 d）。加宽类指令（`umull` 等）
/// 的源与结果排列不同，排列由 op 定，不看值的类型；类型就是普通的 `q` / `d`
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct VArr<const Q: bool, const S: u8> {
    pub num: Option<u8>,
}

impl<const Q: bool, const S: u8> TypeTrait for VArr<Q, S> {}

impl<const Q: bool, const S: u8> VArr<Q, S> {
    const SUFFIX: &'static str = match (Q, S) {
        (false, 0) => "8b",
        (true, 0) => "16b",
        (false, 1) => "4h",
        (true, 1) => "8h",
        (false, 2) => "2s",
        (true, 2) => "4s",
        (false, _) => "1d",
        (true, _) => "2d",
    };
}

impl<const Q: bool, const S: u8> Reg for VArr<Q, S> {
    fn from_type(t: &Type<'_>) -> Result<Self, ()> {
        Fpr::try_from(t).map(|f| Self { num: f.num })
    }

    fn to_type(self) -> Type<'static> {
        Fpr { size: if Q { FpSize::Q } else { FpSize::D }, num: self.num }.into()
    }

    fn asm_name(&self) -> Option<String> {
        Some(format!("v{}.{}", self.num?, Self::SUFFIX))
    }

    fn from_asm(s: &str) -> Option<Self> {
        let rest = s.strip_prefix('v')?;
        let (n, arr) = rest.split_once('.')?;
        if arr != Self::SUFFIX || n.is_empty() || (n.len() > 1 && n.starts_with('0')) {
            return None;
        }
        let n: u8 = n.parse().ok()?;
        (n <= 31).then_some(Self { num: Some(n) })
    }

    fn num(&self) -> Option<u32> {
        self.num.map(u32::from)
    }

    fn with_num(self, n: u32) -> Option<Self> {
        (n <= 31).then_some(Self { num: Some(n as u8) })
    }

    fn unit(&self) -> u32 {
        self.num.map_or(u32::MAX, |n| FP_UNIT + u32::from(n))
    }

    fn def_unit(&self) -> Option<u32> {
        Some(self.unit())
    }
}

/// 向量寄存器的一个元素 `v<n>.<b|h|s|d>`（`S` 为元素宽度：0 b、1 h、2 s、3 d；下标在 op 上）：`dup`（element）的源。
/// 类型就是普通的 `q` / `d` / `s` …（读哪一道由 op 定）
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct VLane<const S: u8> {
    pub num: Option<u8>,
}

impl<const S: u8> TypeTrait for VLane<S> {}

impl<const S: u8> VLane<S> {
    const LETTER: char = match S {
        0 => 'b',
        1 => 'h',
        2 => 's',
        _ => 'd',
    };
}

impl<const S: u8> Reg for VLane<S> {
    fn from_type(t: &Type<'_>) -> Result<Self, ()> {
        Fpr::try_from(t).map(|f| Self { num: f.num })
    }

    fn to_type(self) -> Type<'static> {
        Fpr { size: FpSize::Q, num: self.num }.into()
    }

    fn asm_name(&self) -> Option<String> {
        Some(format!("v{}.{}", self.num?, Self::LETTER))
    }

    fn from_asm(s: &str) -> Option<Self> {
        let rest = s.strip_prefix('v')?;
        let (n, l) = rest.split_once('.')?;
        if l.len() != 1 || !l.starts_with(Self::LETTER) || n.is_empty() || (n.len() > 1 && n.starts_with('0')) {
            return None;
        }
        let n: u8 = n.parse().ok()?;
        (n <= 31).then_some(Self { num: Some(n) })
    }

    fn num(&self) -> Option<u32> {
        self.num.map(u32::from)
    }

    fn with_num(self, n: u32) -> Option<Self> {
        (n <= 31).then_some(Self { num: Some(n as u8) })
    }

    fn unit(&self) -> u32 {
        self.num.map_or(u32::MAX, |n| FP_UNIT + u32::from(n))
    }

    fn def_unit(&self) -> Option<u32> {
        Some(self.unit())
    }
}

/// `v<n>.b`
pub type VLaneB = VLane<0>;
/// `v<n>.h`
pub type VLaneH = VLane<1>;
/// `v<n>.s`
pub type VLaneS = VLane<2>;
/// `v<n>.d`
pub type VLaneD = VLane<3>;

/// `v<n>.8b`
pub type V8b = VArr<false, 0>;
/// `v<n>.16b`
pub type V16b = VArr<true, 0>;
/// `v<n>.8h`
pub type V8h = VArr<true, 1>;
/// `v<n>.4h`
pub type V4h = VArr<false, 1>;
/// `v<n>.2s`
pub type V2s = VArr<false, 2>;
/// `v<n>.4s`
pub type V4s = VArr<true, 2>;
/// `v<n>.2d`
pub type V2d = VArr<true, 3>;
