//! 属性约束（上游 `CommonAttrConstraints.td`）：trait [`AttrConstraint`] 与常用的属性种类、`ConfinedAttr` 的谓词，名字同 ODS，summary 逐字照上游。
//!
//! `#[mlir::op(.., traits(..))]` 里的项的字段是属性 / property 时，宏生成 `<约束 as AttrConstraint>::check(&Interners::default(), "ODS 名字", &self.字段)`，
//! 报错 "attribute 'm' failed to satisfy constraint: <summary>"（同上游，在操作数类型之前查）。写法：
//! - 种类：`I32Attr(m)`、`DenseI64ArrayAttr(offsets)`；
//! - 受限：`ConfinedAttr<I32Attr, IntIsOneOf<16, 32>>(m)`，多个谓词写成元组 `ConfinedAttr<I64Attr, (IntMinValue<0>, IntMaxValue<15>)>(x)`
//!   （谓词元组是"全都满足"，名字以空格相连，同 `ConfinedAttr` 的 `!foldl`）；
//! - 任一种类：`AnyAttrOf<(I32Attr, I64Attr)>(x)`（名字以 " or " 相连）。
//!
//! 字段是 `Option<Attribute>` 时没有就不查（`OptionalAttr` / `DefaultValuedAttr` 同上游）。

#![allow(non_camel_case_types)]

use alloc::{format, string::String, vec::Vec};
use core::marker::PhantomData;

use mlircontext::{Attribute, FloatKind, Interners, Signedness, Type};

/// 属性字段：取出要查的属性（没有时为 `None`，不查）
pub trait AttrField {
    fn attr(&self) -> Option<&Attribute<'_>>;
}

impl AttrField for Attribute<'_> {
    fn attr(&self) -> Option<&Attribute<'_>> {
        Some(self)
    }
}

impl AttrField for Option<Attribute<'_>> {
    fn attr(&self) -> Option<&Attribute<'_>> {
        self.as_ref()
    }
}

/// 一种属性约束：判定与报错里的名字（上游约束的 `summary`）
pub trait AttrConstraint {
    fn holds(itn: &Interners, a: &Attribute<'_>) -> bool;

    fn summary() -> String;

    /// 属性的存储类对（上游 property 转换能成功：`IntegerAttr`、`StringAttr`、`DenseI64ArrayAttr` 等，不看位宽与取值）；
    /// 缺省同 [`holds`](Self::holds)
    fn kind_holds(itn: &Interners, a: &Attribute<'_>) -> bool {
        Self::holds(itn, a)
    }

    /// 读入通用格式时查存储类；不对时报错同上游（"Invalid attribute `name` in property conversion: <属性>"，调用方加
    /// "invalid properties {..} for op <名>: " 前缀）
    fn check_kind(itn: &Interners, name: &str, field: &impl AttrField) -> Result<(), String> {
        match field.attr() {
            Some(a) if !Self::kind_holds(itn, a) => Err(format!("Invalid attribute `{name}` in property conversion: {a}")),
            _ => Ok(()),
        }
    }

    /// 名为 `name` 的属性须满足约束；字段里没有属性时不查。报错同上游
    fn check(itn: &Interners, name: &str, field: &impl AttrField) -> Result<(), String> {
        match field.attr() {
            Some(a) if !Self::holds(itn, a) => Err(format!("attribute '{name}' failed to satisfy constraint: {}", Self::summary())),
            _ => Ok(()),
        }
    }
}

// 谓词元组：全都满足，名字以空格相连（只在 `ConfinedAttr` 里用）
macro_rules! all_of_tuple {
    ($($t:ident),+) => {
        impl<$($t: AttrConstraint),+> AttrConstraint for ($($t,)+) {
            fn holds(itn: &mlircontext::Interners, a: &Attribute<'_>) -> bool {
                $($t::holds(itn, a))&&+
            }

            fn summary() -> String {
                let names = [$($t::summary()),+];
                names.join(" ")
            }
        }
    };
}

all_of_tuple!(A);
all_of_tuple!(A, B);
all_of_tuple!(A, B, C);
all_of_tuple!(A, B, C, D);

/// `ConfinedAttr<attr, [谓词, ..]>`：种类 `A` 且满足谓词 `P`；名字是 `A` 的名字后接各谓词的名字
pub struct ConfinedAttr<A, P>(PhantomData<(A, P)>);

impl<A: AttrConstraint, P: AttrConstraint> AttrConstraint for ConfinedAttr<A, P> {
    fn holds(itn: &Interners, a: &Attribute<'_>) -> bool {
        A::holds(itn, a) && P::holds(itn, a)
    }

    fn kind_holds(itn: &Interners, a: &Attribute<'_>) -> bool {
        A::kind_holds(itn, a)
    }

    fn summary() -> String {
        format!("{} {}", A::summary(), P::summary())
    }
}

/// `AnyAttrOf<[A, B, ..]>`：写成 `AnyAttrOf<(A, B, ..)>`，任一满足，名字以 " or " 相连
pub struct AnyAttrOf<T>(PhantomData<T>);

/// 任一满足的元组（只在 `AnyAttrOf` 里用；裸元组是"全都满足"）
pub trait AnyOfAttrs {
    fn holds_any(itn: &Interners, a: &Attribute<'_>) -> bool;
    fn summaries() -> Vec<String>;
}

macro_rules! any_of_tuple {
    ($($t:ident),+) => {
        impl<$($t: AttrConstraint),+> AnyOfAttrs for ($($t,)+) {
            fn holds_any(itn: &Interners, a: &Attribute<'_>) -> bool {
                $($t::holds(itn, a))||+
            }

            fn summaries() -> Vec<String> {
                alloc::vec![$($t::summary()),+]
            }
        }
    };
}

any_of_tuple!(A);
any_of_tuple!(A, B);
any_of_tuple!(A, B, C);
any_of_tuple!(A, B, C, D);
any_of_tuple!(A, B, C, D, E);

impl<T: AnyOfAttrs> AttrConstraint for AnyAttrOf<T> {
    fn holds(itn: &Interners, a: &Attribute<'_>) -> bool {
        T::holds_any(itn, a)
    }

    /// 存储类是 `::mlir::Attribute`：什么都能转
    fn kind_holds(_: &Interners, _: &Attribute<'_>) -> bool {
        true
    }

    fn summary() -> String {
        T::summaries().join(" or ")
    }
}

// ---- 种类 ----

/// 整数属性的值与类型（没写类型的整数是 `i64`）
fn int_attr<'t>(a: &'t Attribute<'_>) -> Option<(i128, Option<&'t Type<'t>>)> {
    let Attribute::Int { ty, .. } = a else { return None };
    Some((a.int_at(&mlircontext::Type::int(128)).map(mlircontext::ApInt::signed)?, ty.as_ref()))
}

/// 整数属性的类型是 `signedness`、`width` 位的整数；没写类型的算满足（按自定义格式读入的属性不带类型，上游此时按 ODS 的种类读成该类型）
fn int_of(a: &Attribute<'_>, signedness: Signedness, w: u32) -> bool {
    match int_attr(a) {
        Some((_, None)) => true,
        Some((_, Some(Type::Integer { signedness: s, width }))) => *s == signedness && *width == w,
        _ => false,
    }
}

/// `I<w>Attr`：`I1Attr` .. `I64Attr`（无符号性整数）
pub struct IntAttr<const W: u32>;

impl<const W: u32> AttrConstraint for IntAttr<W> {
    /// 存储类 `IntegerAttr`
    fn kind_holds(_: &Interners, a: &Attribute<'_>) -> bool {
        matches!(a, Attribute::Int { .. } | Attribute::Bool(_))
    }

    fn holds(_: &Interners, a: &Attribute<'_>) -> bool {
        // `true` / `false` 就是 `i1` 的整数属性（上游 BoolAttr 是 IntegerAttr<i1>）
        (W == 1 && matches!(a, Attribute::Bool(_))) || int_of(a, Signedness::Signless, W)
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
    fn kind_holds(_: &Interners, a: &Attribute<'_>) -> bool {
        matches!(a, Attribute::Int { .. } | Attribute::Bool(_))
    }

    fn holds(_: &Interners, a: &Attribute<'_>) -> bool {
        int_of(a, Signedness::Signed, W)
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
    fn kind_holds(_: &Interners, a: &Attribute<'_>) -> bool {
        matches!(a, Attribute::Int { .. } | Attribute::Bool(_))
    }

    fn holds(_: &Interners, a: &Attribute<'_>) -> bool {
        int_of(a, Signedness::Unsigned, W)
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
    fn kind_holds(_: &Interners, a: &Attribute<'_>) -> bool {
        matches!(a, Attribute::Int { .. })
    }

    /// 没写类型的算满足（同 [`IntAttr`]：自定义格式读入的不带类型）
    fn holds(_: &Interners, a: &Attribute<'_>) -> bool {
        matches!(int_attr(a), Some((_, None | Some(Type::Index))))
    }

    fn summary() -> String {
        String::from("index attribute")
    }
}

/// `F16Attr` / `F32Attr` / `F64Attr`
pub struct FloatAttr<const W: u32>;

impl<const W: u32> AttrConstraint for FloatAttr<W> {
    /// 存储类 `FloatAttr`
    fn kind_holds(_: &Interners, a: &Attribute<'_>) -> bool {
        matches!(a, Attribute::Float { .. })
    }

    fn holds(_: &Interners, a: &Attribute<'_>) -> bool {
        let want = match W {
            16 => FloatKind::F16,
            32 => FloatKind::F32,
            _ => FloatKind::F64,
        };
        // 没写类型的算满足（同整数）
        matches!(a, Attribute::Float { ty: Some(Type::Float(k)), .. } if *k == want) || matches!(a, Attribute::Float { ty: None, .. })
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
    fn holds(_: &Interners, a: &Attribute<'_>) -> bool {
        matches!(a, Attribute::Bool(_))
    }

    fn summary() -> String {
        String::from("bool attribute")
    }
}

/// `UnitAttr`
pub struct UnitAttr;

impl AttrConstraint for UnitAttr {
    fn holds(_: &Interners, a: &Attribute<'_>) -> bool {
        matches!(a, Attribute::Unit)
    }

    fn summary() -> String {
        String::from("unit attribute")
    }
}

/// `StrAttr`
pub struct StrAttr;

impl AttrConstraint for StrAttr {
    fn holds(_: &Interners, a: &Attribute<'_>) -> bool {
        matches!(a, Attribute::Str { .. })
    }

    fn summary() -> String {
        String::from("string attribute")
    }
}

/// `TypeAttr`
pub struct TypeAttr;

impl AttrConstraint for TypeAttr {
    fn holds(_: &Interners, a: &Attribute<'_>) -> bool {
        matches!(a, Attribute::Type(_))
    }

    fn summary() -> String {
        String::from("any type attribute")
    }
}

/// `TypeAttrOf<T>`：类型满足类型约束 `T`
pub struct TypeAttrOf<T>(PhantomData<T>);

impl<T: super::TypeConstraint> AttrConstraint for TypeAttrOf<T> {
    fn kind_holds(_: &Interners, a: &Attribute<'_>) -> bool {
        matches!(a, Attribute::Type(_))
    }

    fn holds(itn: &Interners, a: &Attribute<'_>) -> bool {
        matches!(a, Attribute::Type(t) if T::holds(itn, itn.legacy_ty(t)))
    }

    fn summary() -> String {
        format!("type attribute of {}", T::summary())
    }
}

/// `ArrayAttr`
pub struct ArrayAttr;

impl AttrConstraint for ArrayAttr {
    fn holds(_: &Interners, a: &Attribute<'_>) -> bool {
        matches!(a, Attribute::Array(_))
    }

    fn summary() -> String {
        String::from("array attribute")
    }
}

/// `I32ArrayAttr` / `I64ArrayAttr`：元素都是该位宽整数属性的数组
pub struct IntArrayAttr<const W: u32>;

impl<const W: u32> AttrConstraint for IntArrayAttr<W> {
    /// 存储类 `ArrayAttr`
    fn kind_holds(_: &Interners, a: &Attribute<'_>) -> bool {
        matches!(a, Attribute::Array(_))
    }

    fn holds(_: &Interners, a: &Attribute<'_>) -> bool {
        matches!(a, Attribute::Array(xs) if xs.iter().all(|x| int_of(x, Signedness::Signless, W)))
    }

    fn summary() -> String {
        format!("{W}-bit integer array attribute")
    }
}

pub type I32ArrayAttr = IntArrayAttr<32>;
pub type I64ArrayAttr = IntArrayAttr<64>;

/// `DenseI<w>ArrayAttr`（`DenseBoolArrayAttr` 即 `DenseIntArrayAttr<1>`）
pub struct DenseIntArrayAttr<const W: u32>;

impl<const W: u32> AttrConstraint for DenseIntArrayAttr<W> {
    fn holds(_: &Interners, a: &Attribute<'_>) -> bool {
        matches!(a, Attribute::DenseArray { ty: Type::Integer { width, .. }, .. } if *width == W)
    }

    fn summary() -> String {
        format!("i{W} dense array attribute")
    }
}

pub type DenseBoolArrayAttr = DenseIntArrayAttr<1>;
pub type DenseI8ArrayAttr = DenseIntArrayAttr<8>;
pub type DenseI16ArrayAttr = DenseIntArrayAttr<16>;
pub type DenseI32ArrayAttr = DenseIntArrayAttr<32>;
pub type DenseI64ArrayAttr = DenseIntArrayAttr<64>;

/// `AnyAttr`
pub struct AnyAttr;

impl AttrConstraint for AnyAttr {
    fn holds(_: &Interners, _: &Attribute<'_>) -> bool {
        true
    }

    fn summary() -> String {
        String::from("any attribute")
    }
}

/// `SymbolRefAttr`：`@a` 或 `@a::@b`
pub struct SymbolRefAttr;

impl AttrConstraint for SymbolRefAttr {
    fn holds(_: &Interners, a: &Attribute<'_>) -> bool {
        matches!(a, Attribute::SymbolRef(_))
    }

    fn summary() -> String {
        String::from("symbol reference attribute")
    }
}

/// `FlatSymbolRefAttr`：只有一段的 `@a`
pub struct FlatSymbolRefAttr;

impl AttrConstraint for FlatSymbolRefAttr {
    fn holds(_: &Interners, a: &Attribute<'_>) -> bool {
        matches!(a, Attribute::SymbolRef(p) if p.len() == 1)
    }

    fn summary() -> String {
        String::from("flat symbol reference attribute")
    }
}

/// `DictionaryAttr`
pub struct DictionaryAttr;

impl AttrConstraint for DictionaryAttr {
    fn holds(_: &Interners, a: &Attribute<'_>) -> bool {
        matches!(a, Attribute::Dict(_))
    }

    fn summary() -> String {
        String::from("dictionary of named attribute values")
    }
}

/// `AffineMapAttr`
pub struct AffineMapAttr;

impl AttrConstraint for AffineMapAttr {
    fn holds(_: &Interners, a: &Attribute<'_>) -> bool {
        matches!(a, Attribute::Builtin { name, .. } if name == "affine_map")
    }

    fn summary() -> String {
        String::from("AffineMap attribute")
    }
}

/// `TypedArrayAttrBase<元素, "名字">` 一族：元素都满足 `E` 的数组；`N` 选名字（见各别名）
pub struct TypedArrayAttr<E, const N: u8>(PhantomData<E>);

impl<E: AttrConstraint, const N: u8> AttrConstraint for TypedArrayAttr<E, N> {
    /// 存储类 `ArrayAttr`
    fn kind_holds(_: &Interners, a: &Attribute<'_>) -> bool {
        matches!(a, Attribute::Array(_))
    }

    fn holds(itn: &Interners, a: &Attribute<'_>) -> bool {
        matches!(a, Attribute::Array(xs) if xs.iter().all(|x| E::holds(itn, x)))
    }

    fn summary() -> String {
        String::from(match N {
            0 => "string array attribute",
            1 => "type array attribute",
            2 => "symbol ref array attribute",
            3 => "flat symbol ref array attribute",
            4 => "1-bit boolean array attribute",
            5 => "AffineMap array attribute",
            6 => "Array of dictionary attributes",
            _ => "Array of 64-bit integer array attributes",
        })
    }
}

pub type StrArrayAttr = TypedArrayAttr<StrAttr, 0>;
pub type TypeArrayAttr = TypedArrayAttr<TypeAttr, 1>;
pub type SymbolRefArrayAttr = TypedArrayAttr<SymbolRefAttr, 2>;
pub type FlatSymbolRefArrayAttr = TypedArrayAttr<FlatSymbolRefAttr, 3>;
pub type BoolArrayAttr = TypedArrayAttr<BoolAttr, 4>;
pub type AffineMapArrayAttr = TypedArrayAttr<AffineMapAttr, 5>;
pub type DictArrayAttr = TypedArrayAttr<DictionaryAttr, 6>;
pub type IndexListArrayAttr = TypedArrayAttr<I64ArrayAttr, 7>;

// ---- ConfinedAttr 的谓词 ----

fn int_value(a: &Attribute<'_>) -> Option<i128> {
    int_attr(a).map(|(v, _)| v)
}

/// `IntMinValue<n>`
pub struct IntMinValue<const N: i64>;

impl<const N: i64> AttrConstraint for IntMinValue<N> {
    fn holds(_: &Interners, a: &Attribute<'_>) -> bool {
        int_value(a).is_some_and(|v| v >= i128::from(N))
    }

    fn summary() -> String {
        format!("whose minimum value is {N}")
    }
}

/// `IntMaxValue<n>`
pub struct IntMaxValue<const N: i64>;

impl<const N: i64> AttrConstraint for IntMaxValue<N> {
    fn holds(_: &Interners, a: &Attribute<'_>) -> bool {
        int_value(a).is_some_and(|v| v <= i128::from(N))
    }

    fn summary() -> String {
        format!("whose maximum value is {N}")
    }
}

/// `IntNEQValue<n>`
pub struct IntNEQValue<const N: i64>;

impl<const N: i64> AttrConstraint for IntNEQValue<N> {
    fn holds(_: &Interners, a: &Attribute<'_>) -> bool {
        int_value(a).is_some_and(|v| v != i128::from(N))
    }

    fn summary() -> String {
        format!("whose value is not {N}")
    }
}

/// `IntNonNegative`
pub struct IntNonNegative;

impl AttrConstraint for IntNonNegative {
    fn holds(_: &Interners, a: &Attribute<'_>) -> bool {
        int_value(a).is_some_and(|v| v >= 0)
    }

    fn summary() -> String {
        String::from("whose value is non-negative")
    }
}

/// `IntPositive`
pub struct IntPositive;

impl AttrConstraint for IntPositive {
    fn holds(_: &Interners, a: &Attribute<'_>) -> bool {
        int_value(a).is_some_and(|v| v > 0)
    }

    fn summary() -> String {
        String::from("whose value is positive")
    }
}

/// `IntPowerOf2`
pub struct IntPowerOf2;

impl AttrConstraint for IntPowerOf2 {
    fn holds(_: &Interners, a: &Attribute<'_>) -> bool {
        int_value(a).is_some_and(|v| v > 0 && v & (v - 1) == 0)
    }

    fn summary() -> String {
        String::from("whose value is a power of two > 0")
    }
}

/// `IntPositivePowerOf2`（`AllAttrOf<[IntPositive, IntPowerOf2]>`，名字以 " and " 相连）
pub struct IntPositivePowerOf2;

impl AttrConstraint for IntPositivePowerOf2 {
    fn holds(itn: &Interners, a: &Attribute<'_>) -> bool {
        IntPositive::holds(itn, a) && IntPowerOf2::holds(itn, a)
    }

    fn summary() -> String {
        format!("{} and {}", IntPositive::summary(), IntPowerOf2::summary())
    }
}

/// 未用的 `IntIsOneOf` 参数位（`i64::MIN`）
const NONE: i64 = i64::MIN;

/// `IntIsOneOf<[a, b, ..]>`：写成 `IntIsOneOf<a, b, ..>`（至多 8 个）
pub struct IntIsOneOf<
    const A: i64,
    const B: i64 = { i64::MIN },
    const C: i64 = { i64::MIN },
    const D: i64 = { i64::MIN },
    const E: i64 = { i64::MIN },
    const F: i64 = { i64::MIN },
    const G: i64 = { i64::MIN },
    const H: i64 = { i64::MIN },
>;

impl<const A: i64, const B: i64, const C: i64, const D: i64, const E: i64, const F: i64, const G: i64, const H: i64> AttrConstraint for IntIsOneOf<A, B, C, D, E, F, G, H> {
    fn holds(_: &Interners, a: &Attribute<'_>) -> bool {
        int_value(a).is_some_and(|v| [A, B, C, D, E, F, G, H].iter().any(|x| *x != NONE && i128::from(*x) == v))
    }

    fn summary() -> String {
        let vals: Vec<String> = [A, B, C, D, E, F, G, H].iter().filter(|x| **x != NONE).map(|x| format!("{x}")).collect();
        format!("whose value is one of {{{}}}", vals.join(", "))
    }
}

/// 数组属性的项数（`Array` 或稠密数组）
fn count(a: &Attribute<'_>) -> Option<usize> {
    match a {
        Attribute::Array(xs) => Some(xs.len()),
        Attribute::DenseArray { values, .. } => Some(values.len()),
        _ => None,
    }
}

/// `ArrayCount<n>` / `DenseArrayCount<n>`
pub struct ArrayCount<const N: usize>;

impl<const N: usize> AttrConstraint for ArrayCount<N> {
    fn holds(_: &Interners, a: &Attribute<'_>) -> bool {
        count(a) == Some(N)
    }

    fn summary() -> String {
        format!("with exactly {N} elements")
    }
}

pub type DenseArrayCount<const N: usize> = ArrayCount<N>;

/// `ArrayMinCount<n>` / `DenseArrayMinCt<n>`
pub struct ArrayMinCount<const N: usize>;

impl<const N: usize> AttrConstraint for ArrayMinCount<N> {
    fn holds(_: &Interners, a: &Attribute<'_>) -> bool {
        count(a).is_some_and(|c| c >= N)
    }

    fn summary() -> String {
        format!("with at least {N} elements")
    }
}

pub type DenseArrayMinCt<const N: usize> = ArrayMinCount<N>;

/// `ArrayMaxCount<n>` / `DenseArrayMaxCt<n>`
pub struct ArrayMaxCount<const N: usize>;

impl<const N: usize> AttrConstraint for ArrayMaxCount<N> {
    fn holds(_: &Interners, a: &Attribute<'_>) -> bool {
        count(a).is_some_and(|c| c <= N)
    }

    fn summary() -> String {
        format!("with at most {N} elements")
    }
}

pub type DenseArrayMaxCt<const N: usize> = ArrayMaxCount<N>;

/// 稠密数组的值（不是稠密数组时为 `None`）
fn dense(a: &Attribute<'_>) -> Option<Vec<i64>> {
    matches!(a, Attribute::DenseArray { .. }).then(|| a.ints()).flatten()
}

/// `DenseArrayStrictlyPositive<..>`（不带参数：数组种类由字段的种类约束查）
pub struct DenseArrayStrictlyPositive;

impl AttrConstraint for DenseArrayStrictlyPositive {
    fn holds(_: &Interners, a: &Attribute<'_>) -> bool {
        dense(a).is_some_and(|v| v.iter().all(|x| *x > 0))
    }

    fn summary() -> String {
        String::from("whose value is positive")
    }
}

/// `DenseArrayNonNegative<..>`
pub struct DenseArrayNonNegative;

impl AttrConstraint for DenseArrayNonNegative {
    fn holds(_: &Interners, a: &Attribute<'_>) -> bool {
        dense(a).is_some_and(|v| v.iter().all(|x| *x >= 0))
    }

    fn summary() -> String {
        String::from("whose value is non-negative")
    }
}

/// `DenseArraySorted<..>`
pub struct DenseArraySorted;

impl AttrConstraint for DenseArraySorted {
    fn holds(_: &Interners, a: &Attribute<'_>) -> bool {
        dense(a).is_some_and(|v| v.windows(2).all(|w| w[0] <= w[1]))
    }

    fn summary() -> String {
        String::from("should be in non-decreasing order")
    }
}

/// `DenseArrayStrictlySorted<..>`
pub struct DenseArrayStrictlySorted;

impl AttrConstraint for DenseArrayStrictlySorted {
    fn holds(_: &Interners, a: &Attribute<'_>) -> bool {
        dense(a).is_some_and(|v| v.windows(2).all(|w| w[0] < w[1]))
    }

    fn summary() -> String {
        String::from("should be in increasing order")
    }
}

#[cfg(test)]
mod tests {
    use alloc::string::String;

    use mlircontext::{Attribute, Str, Type};

    use super::*;

    fn int(v: i64, w: u32) -> Attribute<'static> {
        Attribute::of_int(i128::from(v), Type::int(w))
    }

    #[test]
    fn confined_int() {
        type M = ConfinedAttr<I32Attr, IntIsOneOf<4, 16, 32>>;
        assert!(M::holds(&Interners::default(), &int(16, 32)));
        assert!(!M::holds(&Interners::default(), &int(8, 32)));
        assert!(!M::holds(&Interners::default(), &int(16, 64)));
        assert_eq!(M::check(&Interners::default(), "m", &int(8, 32)), Err(String::from("attribute 'm' failed to satisfy constraint: 32-bit signless integer attribute whose value is one of {4, 16, 32}")));
        type R = ConfinedAttr<I64Attr, (IntMinValue<0>, IntMaxValue<15>)>;
        assert_eq!(R::summary(), "64-bit signless integer attribute whose minimum value is 0 whose maximum value is 15");
        assert!(R::holds(&Interners::default(), &int(15, 64)) && !R::holds(&Interners::default(), &int(-1, 64)));
        assert_eq!(<ConfinedAttr<I32Attr, IntMinValue<{ -1 }>>>::summary(), "32-bit signless integer attribute whose minimum value is -1");
    }

    /// 同上游两层：存储类不对在读入时报 property conversion；存储类对、位宽 / 取值不对在校验时报 failed to satisfy constraint
    #[test]
    fn kind_then_constraint() {
        let s = Attribute::Str { lit: Str::from("x"), ty: None };
        assert_eq!(I64Attr::check_kind(&Interners::default(), "alignment", &s), Err(String::from("Invalid attribute `alignment` in property conversion: \"x\"")));
        assert_eq!(I64Attr::check_kind(&Interners::default(), "alignment", &int(4, 32)), Ok(()));
        assert_eq!(I64Attr::check(&Interners::default(), "alignment", &int(4, 32)), Err(String::from("attribute 'alignment' failed to satisfy constraint: 64-bit signless integer attribute")));
        assert_eq!(<ConfinedAttr<I32Attr, IntIsOneOf<16, 32>>>::check_kind(&Interners::default(), "m", &int(8, 32)), Ok(()));
        assert_eq!(<AnyAttrOf<(I32Attr, StrAttr)>>::check_kind(&Interners::default(), "x", &Attribute::Unit), Ok(()));
    }

    #[test]
    fn optional_and_any_of() {
        let none: Option<Attribute<'static>> = None;
        assert_eq!(I32Attr::check(&Interners::default(), "x", &none), Ok(()));
        type A = AnyAttrOf<(I32Attr, I64Attr)>;
        assert_eq!(A::summary(), "32-bit signless integer attribute or 64-bit signless integer attribute");
        assert!(A::holds(&Interners::default(), &int(1, 64)));
    }

    #[test]
    fn dense_arrays() {
        let a = Attribute::dense_array(64, &[1, 3]);
        assert!(<ConfinedAttr<DenseI64ArrayAttr, (DenseArrayStrictlySorted, DenseArrayNonNegative)>>::holds(&Interners::default(), &a));
        assert!(!DenseI32ArrayAttr::holds(&Interners::default(), &a));
        assert_eq!(<ConfinedAttr<DenseI64ArrayAttr, DenseArrayCount<3>>>::summary(), "i64 dense array attribute with exactly 3 elements");
    }
}
