//! 常量或值（上游 `OpFoldResult`，这里的常量只有整数）。

use mlirformat::{Shaped, Const};
use alloc::vec::Vec;

use mlircontext::{Attr, AttrData, Dim, Ty, TypeData, ValueId, Context};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Ofr {
    C(i64),
    V(ValueId),
}

impl Ofr {
    /// 上游 `getMixedValues`：静态值（`Dim::DYNAMIC` 表示动态）与动态值合成一列
    pub(crate) fn mixed(statics: &[i64], dynamic: &[ValueId]) -> Vec<Ofr> {
        let mut d = dynamic.iter();
        statics.iter().map(|&s| if s == Shaped::DYNAMIC { Ofr::V(*d.next().expect("动态值个数对得上")) } else { Ofr::C(s) }).collect()
    }

    /// 同 [`Ofr::mixed`]，静态值是 `array<i64: ..>` 属性
    pub(crate) fn mixed_attr(ctx: &Context, statics: Attr, dynamic: &[ValueId]) -> Vec<Ofr> {
        Self::mixed(&Const::ints_of(ctx, statics).unwrap_or_default(), dynamic)
    }

    /// 上游 `dispatchIndexOpFoldResults`：拆成动态值与静态数组属性
    pub(crate) fn split(ctx: &Context, xs: &[Ofr]) -> (Vec<ValueId>, Attr) {
        let mut dynamic = Vec::new();
        let mut statics = Vec::with_capacity(xs.len());
        for &x in xs {
            match x {
                Ofr::C(c) => statics.push(c),
                Ofr::V(v) => {
                    dynamic.push(v);
                    statics.push(Shaped::DYNAMIC);
                }
            }
        }
        (dynamic, ctx.attr(AttrData::DenseArray { elem: Ty::I64, values: statics.into_boxed_slice() }))
    }
}
