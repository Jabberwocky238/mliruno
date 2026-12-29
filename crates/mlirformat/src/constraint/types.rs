//! 类型约束（上游 ODS 的 `TypeConstraint`）：trait [`TypeConstraint`] 与标量的约束，名字同 ODS（`CommonTypeConstraints.td`）。
//!
//! 每个约束是一个不构造的标记类型，带参数的用泛型参数（`I<32>`、`VectorOfLengthAndType<3, I32>`），
//! ODS 的类型列表 `[A, B]` 写成元组 `(A, B)`（任一满足，同 `AnyTypeOf`）。
//! `#[mlir::op(.., traits(..))]` 里写 `约束(字段, ..)` 或 `约束<参数>(字段, ..)`，宏生成 `<约束 as TypeConstraint>::check(..)`。

#![allow(non_camel_case_types)]

use alloc::{format, string::String};
use core::marker::PhantomData;

use mlircontext::{FloatKind, Interners, ShapedKind, Signedness, Ty, TypeData};

use crate::shaped::Shaped;

/// 一种类型约束：判定与报错里的名字（上游约束的 `summary`）
pub trait TypeConstraint {
    /// `ty` 满足约束
    fn holds(itn: &Interners, ty: Ty) -> bool;

    /// 报错里的名字
    fn summary() -> String;

    /// 第 `index` 个操作数（`what` 为 `operand`）或结果（`result`）的类型 `ty` 须满足约束，`index` 按全部操作数 / 结果平铺数；
    /// `variadic` 时它属于可变个数的一组。不满足时的报错同上游
    fn check(itn: &Interners, what: &str, index: usize, variadic: bool, ty: Ty) -> Result<(), String> {
        if Self::holds(itn, ty) {
            return Ok(());
        }
        let of = if variadic { "variadic of " } else { "" };
        Err(format!("{what} #{index} must be {of}{}, but got '{}'", Self::summary(), crate::Printer::type_text(itn, ty)))
    }
}

/// `AnyTypeOf<[A, B, ..]>`：写成 `AnyTypeOf<(A, B, ..)>`，任一满足；名字是各名字以 " or " 相连。
/// 方言自己的类型约束单独用在 `traits(..)` 里时也写成 `AnyTypeOf<方言的约束>(字段)`
pub struct AnyTypeOf<T>(PhantomData<T>);

impl<T: TypeConstraint> TypeConstraint for AnyTypeOf<T> {
    fn holds(itn: &Interners, ty: Ty) -> bool {
        T::holds(itn, ty)
    }

    fn summary() -> String {
        T::summary()
    }
}

// 元组：ODS 的类型列表，任一满足
/// 定义一个类型约束：单元结构体 `$name` 实现 [`TypeConstraint`]（summary 与判定）。各方言 constraints.rs 里
/// 具名的类型约束都用它（op 的 `traits(..)` 按类型名引用约束，所以要生成类型，写不成普通函数）
macro_rules! type_constraint {
    ($(#[$m:meta])* $name:ident, $summary:literal, |$itn:ident, $t:ident| $holds:expr) => {
        $(#[$m])*
        #[allow(non_camel_case_types)]
        pub struct $name;

        impl $crate::TypeConstraint for $name {
            fn holds($itn: &mlircontext::Interners, $t: mlircontext::Ty) -> bool {
                $holds
            }

            fn summary() -> alloc::string::String {
                alloc::string::String::from($summary)
            }
        }
    };
    ($(#[$m:meta])* $name:ident, $summary:literal, |$t:ident| $holds:expr) => {
        $(#[$m])*
        #[allow(non_camel_case_types)]
        pub struct $name;

        impl $crate::TypeConstraint for $name {
            fn holds(itn: &mlircontext::Interners, $t: mlircontext::Ty) -> bool {
                let $t = itn.legacy_type($t);
                $holds
            }

            fn summary() -> alloc::string::String {
                alloc::string::String::from($summary)
            }
        }
    };
}
pub(crate) use type_constraint;

macro_rules! any_of_tuple {
    ($($t:ident),+) => {
        impl<$($t: TypeConstraint),+> TypeConstraint for ($($t,)+) {
            fn holds(itn: &mlircontext::Interners, ty: mlircontext::Ty) -> bool {
                $($t::holds(itn, ty))||+
            }

            fn summary() -> String {
                let names = [$($t::summary()),+];
                names.join(" or ")
            }
        }
    };
}

any_of_tuple!(A);
any_of_tuple!(A, B);
any_of_tuple!(A, B, C);
any_of_tuple!(A, B, C, D);
any_of_tuple!(A, B, C, D, E);
any_of_tuple!(A, B, C, D, E, G);
any_of_tuple!(A, B, C, D, E, G, H);
any_of_tuple!(A, B, C, D, E, G, H, J);

/// `AnyType`：除 `!llvm.token` 一类 token 外的任意类型
pub struct AnyType;

impl TypeConstraint for AnyType {
    fn holds(itn: &Interners, ty: Ty) -> bool {
        *itn.ty_data(ty) != TypeData::Token
    }

    fn summary() -> String {
        String::from("any non-token type")
    }
}

/// `I<width>`：该位宽的无符号性整数
pub struct I<const W: u32>;

impl<const W: u32> TypeConstraint for I<W> {
    fn holds(itn: &Interners, ty: Ty) -> bool {
        matches!(itn.ty_data(ty), TypeData::Integer { signedness: Signedness::Signless, width } if *width == W)
    }

    fn summary() -> String {
        format!("{W}-bit signless integer")
    }
}

pub type I1 = I<1>;
pub type I8 = I<8>;
pub type I16 = I<16>;
pub type I32 = I<32>;
pub type I64 = I<64>;
pub type I128 = I<128>;

/// `SI<width>`：该位宽的有符号整数
pub struct SI<const W: u32>;

impl<const W: u32> TypeConstraint for SI<W> {
    fn holds(itn: &Interners, ty: Ty) -> bool {
        matches!(itn.ty_data(ty), TypeData::Integer { signedness: Signedness::Signed, width } if *width == W)
    }

    fn summary() -> String {
        format!("{W}-bit signed integer")
    }
}

/// `UI<width>`：该位宽的无符号整数
pub struct UI<const W: u32>;

impl<const W: u32> TypeConstraint for UI<W> {
    fn holds(itn: &Interners, ty: Ty) -> bool {
        matches!(itn.ty_data(ty), TypeData::Integer { signedness: Signedness::Unsigned, width } if *width == W)
    }

    fn summary() -> String {
        format!("{W}-bit unsigned integer")
    }
}

/// `AnyI<width>`：该位宽的整数，不论符号性
pub struct AnyI<const W: u32>;

impl<const W: u32> TypeConstraint for AnyI<W> {
    fn holds(itn: &Interners, ty: Ty) -> bool {
        matches!(itn.ty_data(ty), TypeData::Integer { width, .. } if *width == W)
    }

    fn summary() -> String {
        format!("{W}-bit integer")
    }
}

/// `AnyInteger`
pub struct AnyInteger;

impl TypeConstraint for AnyInteger {
    fn holds(itn: &Interners, ty: Ty) -> bool {
        matches!(itn.ty_data(ty), TypeData::Integer { .. })
    }

    fn summary() -> String {
        String::from("integer")
    }
}

/// `AnySignlessInteger`
pub struct AnySignlessInteger;

impl TypeConstraint for AnySignlessInteger {
    fn holds(itn: &Interners, ty: Ty) -> bool {
        signless(itn, ty, true)
    }

    fn summary() -> String {
        String::from("signless integer")
    }
}

/// `AnySignedInteger`
pub struct AnySignedInteger;

impl TypeConstraint for AnySignedInteger {
    fn holds(itn: &Interners, ty: Ty) -> bool {
        matches!(itn.ty_data(ty), TypeData::Integer { signedness: Signedness::Signed, .. })
    }

    fn summary() -> String {
        String::from("signed integer")
    }
}

/// `AnyUnsignedInteger`
pub struct AnyUnsignedInteger;

impl TypeConstraint for AnyUnsignedInteger {
    fn holds(itn: &Interners, ty: Ty) -> bool {
        matches!(itn.ty_data(ty), TypeData::Integer { signedness: Signedness::Unsigned, .. })
    }

    fn summary() -> String {
        String::from("unsigned integer")
    }
}

/// `Index`
pub struct Index;

impl TypeConstraint for Index {
    fn holds(_: &Interners, ty: Ty) -> bool {
        ty == Ty::INDEX
    }

    fn summary() -> String {
        String::from("index")
    }
}

/// `AnySignlessIntegerOrIndex`：标量的无符号性整数或 `index`
pub struct AnySignlessIntegerOrIndex;

impl TypeConstraint for AnySignlessIntegerOrIndex {
    fn holds(itn: &Interners, ty: Ty) -> bool {
        signless(itn, ty, true) || ty == Ty::INDEX
    }

    fn summary() -> String {
        String::from("signless integer or index")
    }
}

/// `AnyFloat`：任意浮点
pub struct AnyFloat;

impl TypeConstraint for AnyFloat {
    fn holds(itn: &Interners, ty: Ty) -> bool {
        float(itn, ty)
    }

    fn summary() -> String {
        String::from("floating-point")
    }
}

/// `F<width>`：16 / 32 / 64 / 80 / 128 位的 IEEE 浮点（`f16` .. `f128`）
pub struct F<const W: u32>;

impl<const W: u32> TypeConstraint for F<W> {
    fn holds(itn: &Interners, ty: Ty) -> bool {
        let want = match W {
            16 => FloatKind::F16,
            32 => FloatKind::F32,
            64 => FloatKind::F64,
            80 => FloatKind::F80,
            128 => FloatKind::F128,
            _ => return false,
        };
        *itn.ty_data(ty) == TypeData::Float(want)
    }

    fn summary() -> String {
        format!("{W}-bit float")
    }
}

pub type F16 = F<16>;
pub type F32 = F<32>;
pub type F64 = F<64>;
pub type F80 = F<80>;
pub type F128 = F<128>;

/// `BF16`
pub struct BF16;

impl TypeConstraint for BF16 {
    fn holds(itn: &Interners, ty: Ty) -> bool {
        *itn.ty_data(ty) == TypeData::Float(FloatKind::BF16)
    }

    fn summary() -> String {
        String::from("bfloat16 type")
    }
}

/// `TF32`
pub struct TF32;

impl TypeConstraint for TF32 {
    fn holds(itn: &Interners, ty: Ty) -> bool {
        *itn.ty_data(ty) == TypeData::Float(FloatKind::TF32)
    }

    fn summary() -> String {
        String::from("tf32 type")
    }
}

/// `F8E4M3FN`
pub struct F8E4M3FN;

impl TypeConstraint for F8E4M3FN {
    fn holds(itn: &Interners, ty: Ty) -> bool {
        *itn.ty_data(ty) == TypeData::Float(FloatKind::F8E4M3FN)
    }

    fn summary() -> String {
        String::from("f8E4M3FN type")
    }
}

/// `F8E5M2`
pub struct F8E5M2;

impl TypeConstraint for F8E5M2 {
    fn holds(itn: &Interners, ty: Ty) -> bool {
        *itn.ty_data(ty) == TypeData::Float(FloatKind::F8E5M2)
    }

    fn summary() -> String {
        String::from("f8E5M2 type")
    }
}

/// `F8E4M3FNUZ`
pub struct F8E4M3FNUZ;

impl TypeConstraint for F8E4M3FNUZ {
    fn holds(itn: &Interners, ty: Ty) -> bool {
        *itn.ty_data(ty) == TypeData::Float(FloatKind::F8E4M3FNUZ)
    }

    fn summary() -> String {
        String::from("f8E4M3FNUZ type")
    }
}

/// `F8E5M2FNUZ`
pub struct F8E5M2FNUZ;

impl TypeConstraint for F8E5M2FNUZ {
    fn holds(itn: &Interners, ty: Ty) -> bool {
        *itn.ty_data(ty) == TypeData::Float(FloatKind::F8E5M2FNUZ)
    }

    fn summary() -> String {
        String::from("f8E5M2FNUZ type")
    }
}

/// `F8E8M0FNU`
pub struct F8E8M0FNU;

impl TypeConstraint for F8E8M0FNU {
    fn holds(itn: &Interners, ty: Ty) -> bool {
        *itn.ty_data(ty) == TypeData::Float(FloatKind::F8E8M0FNU)
    }

    fn summary() -> String {
        String::from("f8E8M0FNU type")
    }
}

/// `F6E2M3FN`
pub struct F6E2M3FN;

impl TypeConstraint for F6E2M3FN {
    fn holds(itn: &Interners, ty: Ty) -> bool {
        *itn.ty_data(ty) == TypeData::Float(FloatKind::F6E2M3FN)
    }

    fn summary() -> String {
        String::from("f6E2M3FN type")
    }
}

/// `F6E3M2FN`
pub struct F6E3M2FN;

impl TypeConstraint for F6E3M2FN {
    fn holds(itn: &Interners, ty: Ty) -> bool {
        *itn.ty_data(ty) == TypeData::Float(FloatKind::F6E3M2FN)
    }

    fn summary() -> String {
        String::from("f6E3M2FN type")
    }
}

/// `F4E2M1FN`
pub struct F4E2M1FN;

impl TypeConstraint for F4E2M1FN {
    fn holds(itn: &Interners, ty: Ty) -> bool {
        *itn.ty_data(ty) == TypeData::Float(FloatKind::F4E2M1FN)
    }

    fn summary() -> String {
        String::from("f4E2M1FN type")
    }
}

/// `AnyComplex`
pub struct AnyComplex;

impl TypeConstraint for AnyComplex {
    fn holds(itn: &Interners, ty: Ty) -> bool {
        matches!(itn.ty_data(ty), TypeData::Complex(_))
    }

    fn summary() -> String {
        String::from("complex-type")
    }
}

/// `Complex<T>`：元素满足 `T` 的 complex
pub struct Complex<T>(PhantomData<T>);

impl<T: TypeConstraint> TypeConstraint for Complex<T> {
    fn holds(itn: &Interners, ty: Ty) -> bool {
        matches!(itn.ty_data(ty), TypeData::Complex(e) if T::holds(itn, *e))
    }

    fn summary() -> String {
        format!("complex type with {} elements", T::summary())
    }
}

// 名字带 `Like` 的同上游：标量本身，或以它为元素的 vector / tensor（值语义容器）。

/// `BoolLike`：`i1`
pub struct BoolLike;

impl TypeConstraint for BoolLike {
    fn holds(itn: &Interners, ty: Ty) -> bool {
        like(itn, ty, |t| t == Ty::I1)
    }

    fn summary() -> String {
        String::from("bool-like")
    }
}

/// `FloatLike`：任意浮点
pub struct FloatLike;

impl TypeConstraint for FloatLike {
    fn holds(itn: &Interners, ty: Ty) -> bool {
        like(itn, ty, |t| float(itn, t))
    }

    fn summary() -> String {
        String::from("floating-point-like")
    }
}

/// `SignlessIntegerOrIndexLike`：无符号性的整数或 `index`
pub struct SignlessIntegerOrIndexLike;

impl TypeConstraint for SignlessIntegerOrIndexLike {
    fn holds(itn: &Interners, ty: Ty) -> bool {
        like(itn, ty, |t| signless(itn, t, true) || t == Ty::INDEX)
    }

    fn summary() -> String {
        String::from("signless-integer-like")
    }
}

/// arith 的 `Arith_SignlessIntegerOrIndexLike`：同上，但不要 `i0`
pub struct NonZeroSignlessIntegerOrIndexLike;

impl TypeConstraint for NonZeroSignlessIntegerOrIndexLike {
    fn holds(itn: &Interners, ty: Ty) -> bool {
        like(itn, ty, |t| non_zero_or_index(itn, t))
    }

    fn summary() -> String {
        String::from("signless-non-zero-bitwidth-integer-like")
    }
}

/// `SignlessFixedWidthIntegerLike`：不含 `index`、不含 `i0` 的无符号性整数
pub struct SignlessFixedWidthIntegerLike;

impl TypeConstraint for SignlessFixedWidthIntegerLike {
    fn holds(itn: &Interners, ty: Ty) -> bool {
        like(itn, ty, |t| signless(itn, t, false))
    }

    fn summary() -> String {
        String::from("signless-fixed-width-integer-like")
    }
}

/// arith 的 `IndexCastTypeConstraint`：`NonZeroSignlessIntegerOrIndexLike`，或元素为它的 memref
pub struct IndexCastLike;

impl TypeConstraint for IndexCastLike {
    fn holds(itn: &Interners, ty: Ty) -> bool {
        like(itn, ty, |t| non_zero_or_index(itn, t)) || memref_of(itn, ty, |t| non_zero_or_index(itn, t))
    }

    fn summary() -> String {
        String::from("signless-non-zero-bitwidth-integer-like or memref of signless-integer")
    }
}

/// arith 的 `BitcastTypeConstraint`：`SignlessFixedWidthIntegerLike`、`FloatLike`，或元素为二者的 memref
pub struct BitcastLike;

impl TypeConstraint for BitcastLike {
    fn holds(itn: &Interners, ty: Ty) -> bool {
        let scalar = |t: Ty| signless(itn, t, false) || float(itn, t);
        like(itn, ty, scalar) || memref_of(itn, ty, scalar)
    }

    fn summary() -> String {
        String::from("non-zero-bitwidth-signless-integer-or-float-like or memref of non-zero-bitwidth signless integer or float")
    }
}

/// 标量本身满足 `scalar`，或是元素满足 `scalar` 的 vector / tensor
fn like(itn: &Interners, ty: Ty, scalar: impl Fn(Ty) -> bool) -> bool {
    match Shaped::of(ty, itn) {
        Some(s) => s.kind != ShapedKind::MemRef && scalar(s.elem),
        None => scalar(ty),
    }
}

/// 元素满足 `scalar` 的 memref
fn memref_of(itn: &Interners, ty: Ty, scalar: impl Fn(Ty) -> bool) -> bool {
    Shaped::of(ty, itn).is_some_and(|s| s.kind == ShapedKind::MemRef && scalar(s.elem))
}

fn float(itn: &Interners, t: Ty) -> bool {
    matches!(itn.ty_data(t), TypeData::Float(_))
}

/// 无符号性的整数；`zero` 时也要 `i0`
fn signless(itn: &Interners, t: Ty, zero: bool) -> bool {
    matches!(itn.ty_data(t), TypeData::Integer { signedness: Signedness::Signless, width } if zero || *width != 0)
}

fn non_zero_or_index(itn: &Interners, t: Ty) -> bool {
    signless(itn, t, false) || t == Ty::INDEX
}
