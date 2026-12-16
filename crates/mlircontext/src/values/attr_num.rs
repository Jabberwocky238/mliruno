//! 常量属性的数值（SPEC 12.24.3 T43）：整数 / 浮点 / 稠密数组常量存数值（[`IntBits`] / [`FloatBits`] / `Box<[i64]>`），
//! pass 层读写一律经这里的方法，不拆字面量、不自己 `format!`。

use alloc::boxed::Box;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use super::{ApFloat, ApInt, Scalar, WideFloat};
use crate::{Attribute, FloatKind, Signedness, Type};

/// 整数常量属性的值（`Attribute::Int`）：规范写法打印出的那个数。有符号 / 不带类型的存有符号值、无符号类型存无符号值；
/// 放不进 `i64` 的（以及宽于 128 位的）装箱成 [`ApInt`]，按属性的类型解释符号
#[derive(Debug, Clone, PartialEq, Eq, ::serde::Serialize, ::serde::Deserialize)]
pub enum IntBits {
    Small(i64),
    Big(Box<ApInt>),
}

impl IntBits {
    /// 数值 `v`
    pub fn of(v: i128) -> Self {
        i64::try_from(v).map_or_else(|_| IntBits::Big(Box::new(ApInt::new(128, v))), IntBits::Small)
    }

    /// 类型为 `ty` 的整数 `i` 的规范值（同 `Scalar::print`：无符号类型按无符号、其余按有符号，宽于 128 位的原样）
    pub fn of_typed(i: ApInt, ty: &Type<'_>) -> Self {
        match ty.int_width() {
            Some((w, _)) if w > 128 => IntBits::Big(Box::new(i)),
            Some((_, Signedness::Unsigned)) => match i64::try_from(i.unsigned()) {
                Ok(v) => IntBits::Small(v),
                Err(_) => IntBits::Big(Box::new(ApInt::from_bits(128, i.unsigned()))),
            },
            _ => IntBits::of(i.signed()),
        }
    }

    /// 不截断的原值（宽于 128 位为 `None`；装箱的按有符号读）
    pub fn value(&self) -> Option<i128> {
        match self {
            IntBits::Small(v) => Some(i128::from(*v)),
            IntBits::Big(a) if a.width <= 128 => Some(a.signed()),
            IntBits::Big(_) => None,
        }
    }

    /// 截成 `w` 位
    pub fn to_apint(&self, w: u32) -> ApInt {
        match self {
            IntBits::Small(v) => ApInt::new(w, i128::from(*v)),
            IntBits::Big(a) if a.width == w => **a,
            IntBits::Big(a) => ApInt::from_bits(w, a.bits()),
        }
    }

    /// 写法：十进制（类型为 `ty` 时按它的符号；宽于 128 位的按位宽）
    pub fn text(&self, ty: Option<&Type<'_>>) -> String {
        match self {
            IntBits::Small(v) => format!("{v}"),
            IntBits::Big(a) => match ty.and_then(Type::int_width) {
                Some((w, s)) if w > 128 => a.to_decimal(s != Signedness::Unsigned),
                Some((_, Signedness::Unsigned)) => format!("{}", a.unsigned()),
                _ => format!("{}", a.signed()),
            },
        }
    }
}

/// 浮点常量属性的值（`Attribute::Float`）：`f64` 及更窄的存 [`ApFloat`]；`f80` / `f128` 按种类与位型存（装箱，不经 `f64` 近似）
#[derive(Debug, Clone, PartialEq, Eq, ::serde::Serialize, ::serde::Deserialize)]
pub enum FloatBits {
    Narrow(ApFloat),
    Wide(Box<(FloatKind, u128)>),
}

impl FloatBits {
    /// 浮点标量 `s` 的值（不是浮点为 `None`）
    pub fn of_scalar(s: Scalar) -> Option<Self> {
        match s {
            Scalar::Float(f) => Some(FloatBits::Narrow(f)),
            Scalar::Wide(w) => Some(FloatBits::Wide(Box::new((w.kind, w.bits())))),
            _ => None,
        }
    }

    /// 种类为 `kind`、位型为 `bits` 的值
    pub fn of_bits(kind: FloatKind, bits: u128) -> Option<Self> {
        if WideFloat::wide(kind) {
            return Some(FloatBits::Wide(Box::new((kind, bits))));
        }
        ApFloat::from_bits(kind, u64::try_from(bits).ok()?).map(FloatBits::Narrow)
    }

    pub fn kind(&self) -> FloatKind {
        match self {
            FloatBits::Narrow(f) => f.kind,
            FloatBits::Wide(w) => w.0,
        }
    }

    /// 浮点标量（宽浮点经 `WideFloat`）
    pub fn to_scalar(&self) -> Option<Scalar> {
        match self {
            FloatBits::Narrow(f) => Some(Scalar::Float(*f)),
            FloatBits::Wide(w) => WideFloat::from_bits(w.0, w.1).map(Scalar::Wide),
        }
    }

    /// 按 `f64` 读的值（宽浮点为近似值）
    pub fn to_f64(&self) -> Option<f64> {
        match self {
            FloatBits::Narrow(f) => Some(f.to_f64()),
            FloatBits::Wide(w) => WideFloat::from_bits(w.0, w.1).map(|x| x.value),
        }
    }

    /// 写法：同 `Scalar::print`（窄浮点为 APFloat 写法，必要时十六进制位型）；宽浮点能由十进制还原时写十进制，否则写十六进制位型
    pub fn text(&self) -> String {
        match self {
            FloatBits::Narrow(f) => f.print(),
            FloatBits::Wide(w) => match WideFloat::from_bits(w.0, w.1) {
                Some(x) if x.bits() == w.1 => x.print(),
                _ => {
                    let digits = (w.0.bits() / 4) as usize;
                    format!("0x{:0digits$X}", w.1)
                }
            },
        }
    }
}


impl Attribute<'_> {
    /// 按类型 `ty`（整数 / `index`，位宽取自它）读出的整数值：`true` / `false`、整数字面量（十进制、`0x` 十六进制、负数）；
    /// 不是整数常量、或按 `ty` 读不出时为 `None`
    pub fn int_at(&self, ty: &Type<'_>) -> Option<ApInt> {
        let (w, _) = ty.int_width()?;
        match self {
            Attribute::Bool(b) => Some(ApInt::new(w, i128::from(*b))),
            Attribute::Int { value, .. } => Some(value.to_apint(w)),
            _ => None,
        }
    }

    /// 整数列表：`[1, 2]`（整数属性的数组，各元素按 [`Self::as_i64`]）或稠密数组 `array<i64: 1, 2>`（按元素类型读，
    /// `i1` 的 `true` 为 1）；任一元素读不出时整体为 `None`（不把读不出的元素当 0、也不丢掉它）
    pub fn ints(&self) -> Option<Vec<i64>> {
        match self {
            Attribute::Array(xs) => xs.iter().map(Attribute::as_i64).collect(),
            Attribute::DenseArray { ty, values } => ty.int_width().is_some().then(|| values.to_vec()),
            _ => None,
        }
    }

    /// 按属性自带的类型读出的整数值（`5 : i32` 按 `i32`；`true` / `false` 按 `i1`）；没有自带类型时为 `None`
    pub fn int_own(&self) -> Option<ApInt> {
        self.int_at(&self.own_type()?)
    }

    /// 按浮点类型 `ty` 读出的值：十进制 / 科学计数法 / `0x` 位型写法、`inf` / `nan`；不是浮点常量、或按 `ty` 读不出时为 `None`
    pub fn float_at(&self, ty: &Type<'_>) -> Option<ApFloat> {
        let Type::Float(kind) = ty else { return None };
        match self {
            Attribute::Int { value, .. } => ApFloat::from_f64(*kind, value.value()? as f64),
            Attribute::Float { value: FloatBits::Narrow(f), .. } if f.kind == *kind => Some(*f),
            Attribute::Float { value, .. } => ApFloat::from_f64(*kind, value.to_f64()?),
            _ => None,
        }
    }

    /// 稠密数组（`array<i32: 1, 2>`）各元素按元素类型读出的整数值；不是稠密数组、元素不是整数，或任一元素读不出时
    /// 整体为 `None`（不把读不出的元素当 0、也不丢掉它）
    pub fn dense_ints(&self) -> Option<Vec<ApInt>> {
        let Attribute::DenseArray { ty, values } = self else { return None };
        let (w, _) = ty.int_width()?;
        Some(values.iter().map(|&v| ApInt::new(w, i128::from(v))).collect())
    }

    /// 稠密数组各元素按元素类型读出的浮点值；规则同 [`Self::dense_ints`]
    pub fn dense_floats(&self) -> Option<Vec<ApFloat>> {
        let Attribute::DenseArray { ty: Type::Float(kind), values } = self else { return None };
        Some(values.iter().map(|&v| ApFloat { kind: *kind, bits: v as u64 }).collect())
    }
}

impl Attribute<'_> {
    /// 稠密数组元素类型为 `ty` 时，元素原文 `lit`（`5`、`-1`、`0x10`、`true`、`1.5`）存成的数值；读不出为 `None`
    pub fn dense_elem_of(ty: &Type<'_>, lit: &str) -> Option<i64> {
        match (Scalar::parse(lit, ty)?, ty) {
            (Scalar::Int(i), Type::Integer { signedness: crate::Signedness::Unsigned, .. }) => Some(i.unsigned() as i64),
            (Scalar::Int(i), Type::Integer { width: 1, .. }) => Some(i.unsigned() as i64),
            (Scalar::Int(i), _) => i.as_i64(),
            (Scalar::Float(f), _) => Some(f.bits as i64),
            _ => None,
        }
    }

    /// 稠密数组元素类型为 `ty`、数值为 `v` 的元素的写法（`i1` 写 `true` / `false`，浮点同常量的写法）
    pub fn dense_elem(ty: &Type<'_>, v: i64) -> String {
        match ty {
            Type::Integer { width: 1, .. } => String::from(if v != 0 { "true" } else { "false" }),
            Type::Integer { signedness: crate::Signedness::Unsigned, .. } => format!("{}", v as u64),
            Type::Float(kind) => Scalar::Float(ApFloat { kind: *kind, bits: v as u64 }).print(ty),
            _ => format!("{v}"),
        }
    }
}

impl Attribute<'_> {
    /// 不带类型的整数（`[1, 2]` 的元素、寄存器编号、布局里的偏移等本来就不写类型处；有类型的用 [`Self::of_int`] / [`Self::from_int`]）
    pub fn bare_int(v: i64) -> Attribute<'static> {
        Attribute::Int { value: IntBits::Small(v), ty: None }
    }
}

impl<'a> Attribute<'a> {
    /// 类型为 `ty` 的整数常量属性（`i1` 写成 `true` / `false`；同 `Scalar::Int(v).into_attr(ty)`）
    pub fn from_int(v: ApInt, ty: Type<'a>) -> Attribute<'a> {
        Scalar::Int(v).into_attr(ty)
    }

    /// 类型为 `ty` 的浮点常量属性（同 `Scalar::Float(v).into_attr(ty)`）
    pub fn from_float(v: ApFloat, ty: Type<'a>) -> Attribute<'a> {
        Scalar::Float(v).into_attr(ty)
    }

    /// 浮点类型 `ty`、位型为 `bits` 的常量属性（`f80` / `f128` 也精确）；`ty` 不是浮点、或位型放不进时为 `None`
    pub fn float_bits(bits: u128, ty: Type<'a>) -> Option<Attribute<'a>> {
        let Type::Float(kind) = ty else { return None };
        Some(Attribute::Float { value: FloatBits::of_bits(kind, bits)?, ty: Some(ty) })
    }
}
