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

    /// 整数属性的值（不按类型位宽截断：`4294967295 : i32` 为 4294967295）；不是整数属性、或超出 i128 时为 `None`
    pub fn int_value(&self) -> Option<i128> {
        self.int().ok()
    }

    /// 整数列表：`[1, 2]`（整数属性的数组，各元素按 [`Self::as_i64`]）或稠密数组 `array<i64: 1, 2>`（按元素类型读，
    /// `i1` 的 `true` 为 1）；任一元素读不出时整体为 `None`（不把读不出的元素当 0、也不丢掉它）
    pub fn ints(&self) -> Option<Vec<i64>> {
        match self {
            Attribute::Array(xs) => xs.iter().map(Attribute::as_i64).collect(),
            Attribute::DenseArray { ty, .. } => {
                let bool_like = matches!(ty.int_width(), Some((1, _)));
                self.dense_ints()?.into_iter().map(|x| if bool_like { Some(x.unsigned() as i64) } else { x.as_i64() }).collect()
            }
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
        values.iter().map(|v| Scalar::parse(v, ty)?.int()).collect()
    }

    /// 稠密数组各元素按元素类型读出的浮点值；规则同 [`Self::dense_ints`]
    pub fn dense_floats(&self) -> Option<Vec<ApFloat>> {
        let Attribute::DenseArray { ty, values } = self else { return None };
        values.iter().map(|v| Scalar::parse(v, ty)?.float()).collect()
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
