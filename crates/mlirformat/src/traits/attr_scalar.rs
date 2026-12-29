//! 单个值的属性种类（上游 `CommonAttrConstraints.td`）：整数、浮点、布尔、字符串、类型、符号引用、字典、仿射图。

use alloc::{format, string::String};
use core::marker::PhantomData;

use mlircontext::{Attr, AttrData, FloatKind, Context, Signedness, Ty, TypeData};

use super::type_constraint::TypeConstraint;
use super::attr_constraint::AttrConstraint;

/// 整数属性的值与类型（没写类型的整数是 `i64`）
pub(super) fn int_attr(ctx: &Context, a: Attr) -> Option<(i128, Option<Ty>)> {
    match ctx.attr_data(a) {
        AttrData::Int { value, ty } => Some((i128::from(*value), *ty)),
        // 只看低 128 位
        AttrData::WideInt { words, ty } => {
            let word = |i: usize| u128::from(words.get(i).copied().unwrap_or(0));
            Some(((word(1) << 64 | word(0)) as i128, *ty))
        }
        _ => None,
    }
}

/// 存储类 `IntegerAttr`（`true` / `false` 也是）
fn is_integer(ctx: &Context, a: Attr) -> bool {
    matches!(ctx.attr_data(a), AttrData::Int { .. } | AttrData::WideInt { .. } | AttrData::Bool(_))
}

/// 整数属性的类型是 `signedness`、`width` 位的整数；没写类型的算满足（按自定义格式读入的属性不带类型，上游此时按 ODS 的种类读成该类型）
pub(super) fn int_of(ctx: &Context, a: Attr, signedness: Signedness, w: u32) -> bool {
    match int_attr(ctx, a) {
        Some((_, None)) => true,
        Some((_, Some(t))) => matches!(ctx.ty_data(t), TypeData::Integer { signedness: s, width } if *s == signedness && *width == w),
        None => false,
    }
}

/// `I<w>Attr`：`I1Attr` .. `I64Attr`（无符号性整数）
pub struct IntAttr<const W: u32>;

impl<const W: u32> AttrConstraint for IntAttr<W> {
    /// 存储类 `IntegerAttr`
    fn kind_holds(ctx: &Context, a: Attr) -> bool {
        is_integer(ctx, a)
    }

    fn holds(ctx: &Context, a: Attr) -> bool {
        // `true` / `false` 就是 `i1` 的整数属性（上游 BoolAttr 是 IntegerAttr<i1>）
        (W == 1 && matches!(ctx.attr_data(a), AttrData::Bool(_))) || int_of(ctx, a, Signedness::Signless, W)
    }

    fn summary() -> String {
        format!("{W}-bit signless integer attribute")
    }
}

pub type I1Attr = IntAttr<1>;
pub type I8Attr = IntAttr<8>;
pub type I16Attr = IntAttr<16>;
pub type I32Attr = IntAttr<32>;
pub type I64Attr = IntAttr<64>;

/// `SI<w>Attr`（有符号整数）
pub struct SIntAttr<const W: u32>;

impl<const W: u32> AttrConstraint for SIntAttr<W> {
    /// 存储类 `IntegerAttr`
    fn kind_holds(ctx: &Context, a: Attr) -> bool {
        is_integer(ctx, a)
    }

    fn holds(ctx: &Context, a: Attr) -> bool {
        int_of(ctx, a, Signedness::Signed, W)
    }

    fn summary() -> String {
        format!("{W}-bit signed integer attribute")
    }
}

pub type SI32Attr = SIntAttr<32>;
pub type SI64Attr = SIntAttr<64>;

/// `UI<w>Attr`（无符号整数）
pub struct UIntAttr<const W: u32>;

impl<const W: u32> AttrConstraint for UIntAttr<W> {
    /// 存储类 `IntegerAttr`
    fn kind_holds(ctx: &Context, a: Attr) -> bool {
        is_integer(ctx, a)
    }

    fn holds(ctx: &Context, a: Attr) -> bool {
        int_of(ctx, a, Signedness::Unsigned, W)
    }

    fn summary() -> String {
        format!("{W}-bit unsigned integer attribute")
    }
}

pub type UI32Attr = UIntAttr<32>;
pub type UI64Attr = UIntAttr<64>;

/// `IndexAttr`
pub struct IndexAttr;

impl AttrConstraint for IndexAttr {
    fn kind_holds(ctx: &Context, a: Attr) -> bool {
        matches!(ctx.attr_data(a), AttrData::Int { .. } | AttrData::WideInt { .. })
    }

    /// 没写类型的算满足（同 [`IntAttr`]：自定义格式读入的不带类型）
    fn holds(ctx: &Context, a: Attr) -> bool {
        matches!(int_attr(ctx, a), Some((_, None | Some(Ty::INDEX))))
    }

    fn summary() -> String {
        String::from("index attribute")
    }
}

/// `F16Attr` / `F32Attr` / `F64Attr`
pub struct FloatAttr<const W: u32>;

impl<const W: u32> AttrConstraint for FloatAttr<W> {
    /// 存储类 `FloatAttr`
    fn kind_holds(ctx: &Context, a: Attr) -> bool {
        matches!(ctx.attr_data(a), AttrData::Float { .. })
    }

    fn holds(ctx: &Context, a: Attr) -> bool {
        let want = match W {
            16 => FloatKind::F16,
            32 => FloatKind::F32,
            _ => FloatKind::F64,
        };
        // 没写类型的算满足（同整数）
        matches!(ctx.attr_data(a), AttrData::Float { ty, .. } if ty.is_none_or(|t| ctx.ty_data(t).float() == Some(want)))
    }

    fn summary() -> String {
        format!("{W}-bit float attribute")
    }
}

pub type F16Attr = FloatAttr<16>;
pub type F32Attr = FloatAttr<32>;
pub type F64Attr = FloatAttr<64>;

/// `BoolAttr`
pub struct BoolAttr;

impl AttrConstraint for BoolAttr {
    fn holds(ctx: &Context, a: Attr) -> bool {
        matches!(ctx.attr_data(a), AttrData::Bool(_))
    }

    fn summary() -> String {
        String::from("bool attribute")
    }
}

/// `UnitAttr`
pub struct UnitAttr;

impl AttrConstraint for UnitAttr {
    fn holds(ctx: &Context, a: Attr) -> bool {
        matches!(ctx.attr_data(a), AttrData::Unit)
    }

    fn summary() -> String {
        String::from("unit attribute")
    }
}

/// `StrAttr`
pub struct StrAttr;

impl AttrConstraint for StrAttr {
    fn holds(ctx: &Context, a: Attr) -> bool {
        matches!(ctx.attr_data(a), AttrData::Str { .. })
    }

    fn summary() -> String {
        String::from("string attribute")
    }
}

/// `TypeAttr`
pub struct TypeAttr;

impl AttrConstraint for TypeAttr {
    fn holds(ctx: &Context, a: Attr) -> bool {
        matches!(ctx.attr_data(a), AttrData::Type(_))
    }

    fn summary() -> String {
        String::from("any type attribute")
    }
}

/// `TypeAttrOf<T>`：类型满足类型约束 `T`
pub struct TypeAttrOf<T>(PhantomData<T>);

impl<T: TypeConstraint> AttrConstraint for TypeAttrOf<T> {
    fn kind_holds(ctx: &Context, a: Attr) -> bool {
        matches!(ctx.attr_data(a), AttrData::Type(_))
    }

    fn holds(ctx: &Context, a: Attr) -> bool {
        matches!(ctx.attr_data(a), AttrData::Type(t) if T::holds(ctx, *t))
    }

    fn summary() -> String {
        format!("type attribute of {}", T::summary())
    }
}

/// `SymbolRefAttr`：`@a` 或 `@a::@b`
pub struct SymbolRefAttr;

impl AttrConstraint for SymbolRefAttr {
    fn holds(ctx: &Context, a: Attr) -> bool {
        matches!(ctx.attr_data(a), AttrData::SymbolRef(_))
    }

    fn summary() -> String {
        String::from("symbol reference attribute")
    }
}

/// `FlatSymbolRefAttr`：只有一段的 `@a`
pub struct FlatSymbolRefAttr;

impl AttrConstraint for FlatSymbolRefAttr {
    fn holds(ctx: &Context, a: Attr) -> bool {
        matches!(ctx.attr_data(a), AttrData::SymbolRef(p) if p.len() == 1)
    }

    fn summary() -> String {
        String::from("flat symbol reference attribute")
    }
}

/// `DictionaryAttr`
pub struct DictionaryAttr;

impl AttrConstraint for DictionaryAttr {
    fn holds(ctx: &Context, a: Attr) -> bool {
        matches!(ctx.attr_data(a), AttrData::Dict(_))
    }

    fn summary() -> String {
        String::from("dictionary of named attribute values")
    }
}

/// `AffineMapAttr`
pub struct AffineMapAttr;

impl AttrConstraint for AffineMapAttr {
    fn holds(ctx: &Context, a: Attr) -> bool {
        matches!(ctx.attr_data(a), AttrData::Builtin { name, .. } if ctx.sym_str(*name) == "affine_map")
    }

    fn summary() -> String {
        String::from("AffineMap attribute")
    }
}
