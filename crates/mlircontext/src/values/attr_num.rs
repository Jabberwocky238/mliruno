//! 常量属性的数值读写（SPEC 12.24.3 T43 第 0 步）：pass 层读写整数 / 浮点 / 稠密数组常量一律经这里，不直接拆
//! `Attribute::Int { lit, .. }`、不自己 `format!` 字面量。现在属性里存的还是文本，这些方法按文本实现；之后属性改存数值
//! （第 4 步），只改这里与解析 / 打印，调用方不动。

use alloc::vec::Vec;

use super::{ApFloat, ApInt, Scalar};
use crate::{Attribute, Type};

impl Attribute<'_> {
    /// 按类型 `ty`（整数 / `index`，位宽取自它）读出的整数值：`true` / `false`、整数字面量（十进制、`0x` 十六进制、负数）；
    /// 不是整数常量、或按 `ty` 读不出时为 `None`
    pub fn int_at(&self, ty: &Type<'_>) -> Option<ApInt> {
        let (w, _) = ty.int_width()?;
        match self {
            Attribute::Bool(b) => Some(ApInt::new(w, i128::from(*b))),
            Attribute::Int { lit, .. } => Scalar::parse(lit, ty)?.int(),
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
        match self {
            Attribute::Int { lit, .. } | Attribute::Float { lit, .. } => Scalar::parse(lit, ty)?.float(),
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
        Attribute::Int { lit: crate::Str::Owned(alloc::format!("{v}")), ty: None }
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
}
