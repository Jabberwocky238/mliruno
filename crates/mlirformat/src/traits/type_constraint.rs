//! 类型约束的公共部分（上游 ODS 的 `TypeConstraint`）：trait [`TypeConstraint`]、具名约束的定义宏、`AnyType` 与 `AnyTypeOf`。
//!
//! 每个约束是一个不构造的标记类型，名字同 ODS，带参数的用泛型参数（`I<32>`、`VectorOfLengthAndType<3, I32>`），
//! ODS 的类型列表 `[A, B]` 写成元组 `(A, B)`（任一满足，同 `AnyTypeOf`）。
//! `#[mlir::op(.., traits(..))]` 里写 `约束(字段, ..)` 或 `约束<参数>(字段, ..)`，宏生成 `<约束 as TypeConstraint>::check(..)`。

use alloc::{format, string::String};
use core::marker::PhantomData;

use mlircontext::{Interners, Ty, TypeData};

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
