//! 常量或值（上游 `OpFoldResult`，这里的常量只有整数）。

use alloc::vec::Vec;

use mlircontext::{Attribute, Dim, Str, Type, ValueId};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Ofr {
    C(i64),
    V(ValueId),
}

impl Ofr {
    /// 上游 `getMixedValues`：静态值（`Dim::DYNAMIC` 表示动态）与动态值合成一列
    pub(crate) fn mixed(statics: &[i64], dynamic: &[ValueId]) -> Vec<Ofr> {
        let mut d = dynamic.iter();
        statics.iter().map(|&s| if s == Dim::DYNAMIC { Ofr::V(*d.next().expect("动态值个数对得上")) } else { Ofr::C(s) }).collect()
    }

    /// 同 [`Ofr::mixed`]，静态值是 `array<i64: ..>` 属性
    pub(crate) fn mixed_attr(statics: &Attribute<'_>, dynamic: &[ValueId]) -> Vec<Ofr> {
        Self::mixed(&statics.dense_values().unwrap_or_default(), dynamic)
    }

    /// 上游 `dispatchIndexOpFoldResults`：拆成动态值与静态数组属性
    pub(crate) fn split(xs: &[Ofr]) -> (Vec<ValueId>, Attribute<'static>) {
        let mut dynamic = Vec::new();
        let mut statics = Vec::with_capacity(xs.len());
        for &x in xs {
            match x {
                Ofr::C(c) => statics.push(Str::from(alloc::format!("{c}"))),
                Ofr::V(v) => {
                    dynamic.push(v);
                    statics.push(Str::from(alloc::format!("{}", Dim::DYNAMIC)));
                }
            }
        }
        (dynamic, Attribute::DenseArray { ty: Type::int(64), values: statics.into_boxed_slice() })
    }
}
