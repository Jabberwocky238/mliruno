//! 多个字段之间的类型关系（上游 `OpBase.td` 的 `AllMatchSameOperatorTrait` 一族、`TypesMatchWith`），报错文字同上游。
//!
//! `AllTypesMatch(a, b, ..)` / `AllElementTypesMatch` / `AllShapesMatch` / `AllRanksMatch`：宏取各字段的类型，调 [`TypeMatch::check`]。
//! `TypesMatchWith<X>(from, to)`：`X` 实现 [`TypesMatchWith`]（变换与报错里的说明），方言自己定义。

use alloc::{format, string::String};

use mlircontext::{Interners, Ty};

use crate::shaped::Shaped;

/// `AllTypesMatch` 一族比较的是类型的哪一部分
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TypeMatch {
    /// `AllTypesMatch`：整个类型
    Type,
    /// `AllElementTypesMatch`：元素类型（不是容器时是自身）
    ElementType,
    /// `AllShapesMatch`：形状
    Shape,
    /// `AllRanksMatch`：秩
    Rank,
}

impl TypeMatch {
    /// `names` 是各字段在 ODS 里的名字，`types` 是它们的类型；不全相同时报错同上游
    pub fn check(self, itn: &Interners, names: &str, types: &[Ty]) -> Result<(), String> {
        let Some((first, rest)) = types.split_first() else { return Ok(()) };
        let shape = |t: Ty| Shaped::of(t, itn).map(|s| s.shape);
        let rank = |t: Ty| Shaped::of(t, itn).map(|s| s.rank());
        let same = rest.iter().all(|t| match self {
            Self::Type => t == first,
            Self::ElementType => Shaped::elem_of(*t, itn) == Shaped::elem_of(*first, itn),
            Self::Shape => shape(*t) == shape(*first),
            Self::Rank => rank(*t) == rank(*first),
        });
        if same {
            return Ok(());
        }
        let what = match self {
            Self::Type => "type",
            Self::ElementType => "element type",
            Self::Shape => "shape",
            Self::Rank => "rank",
        };
        Err(format!("failed to verify that all of {{{names}}} have same {what}"))
    }
}

/// `TypesMatchWith<"说明", "from", "to", "变换">`：`to` 的类型等于 `from` 的类型经变换所得。
/// 实现者是方言里的标记类型，`traits(..)` 里写 `TypesMatchWith<X>(from, to)`
pub trait TypesMatchWith {
    /// 报错里 "failed to verify that " 之后的说明（ODS 的 summary）
    const SUMMARY: &'static str;

    /// 由 `from` 的类型得到 `to` 应有的类型；得不到时为 `None`（视为不满足）
    fn transform(itn: &Interners, from: Ty) -> Option<Ty>;

    /// 检查；报错同上游
    fn check(itn: &Interners, from: Ty, to: Ty) -> Result<(), String> {
        match Self::transform(itn, from) {
            Some(t) if t == to => Ok(()),
            _ => Err(format!("failed to verify that {}", Self::SUMMARY)),
        }
    }
}
