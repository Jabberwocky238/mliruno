//! 属性约束（上游 `CommonAttrConstraints.td`）：trait [`AttrConstraint`]、`ConfinedAttr` 与 `AnyAttrOf`。种类见 `attr_scalar.rs`、`attr_array.rs`，谓词见 `attr_predicate.rs`；名字同 ODS，summary 逐字照上游。
//!
//! `#[mlir::op(.., traits(..))]` 里的项的字段是属性 / property 时，宏生成 `<约束 as AttrConstraint>::check(&Context::new(), "ODS 名字", &self.字段)`，
//! 报错 "attribute 'm' failed to satisfy constraint: <summary>"（同上游，在操作数类型之前查）。写法：
//! - 种类：`I32Attr(m)`、`DenseI64ArrayAttr(offsets)`；
//! - 受限：`ConfinedAttr<I32Attr, IntIsOneOf<16, 32>>(m)`，多个谓词写成元组 `ConfinedAttr<I64Attr, (IntMinValue<0>, IntMaxValue<15>)>(x)`
//!   （谓词元组是"全都满足"，名字以空格相连，同 `ConfinedAttr` 的 `!foldl`）；
//! - 任一种类：`AnyAttrOf<(I32Attr, I64Attr)>(x)`（名字以 " or " 相连）。
//!
//! 字段是 `Option<Attr>` 时没有就不查（`OptionalAttr` / `DefaultValuedAttr` 同上游）。

use alloc::{format, string::String, vec::Vec};
use core::marker::PhantomData;

use mlircontext::{Attr, Context};

use crate::Printer;

/// 属性字段：取出要查的属性（没有时为 `None`，不查）
pub trait AttrField {
    fn attr(&self) -> Option<Attr>;
}

impl AttrField for Attr {
    fn attr(&self) -> Option<Attr> {
        Some(*self)
    }
}

impl AttrField for crate::SymbolName {
    fn attr(&self) -> Option<Attr> {
        Some(self.0)
    }
}

impl AttrField for Option<Attr> {
    fn attr(&self) -> Option<Attr> {
        *self
    }
}

/// 一种属性约束：判定与报错里的名字（上游约束的 `summary`）
pub trait AttrConstraint {
    fn holds(ctx: &Context, a: Attr) -> bool;

    fn summary() -> String;

    /// 属性的存储类对（上游 property 转换能成功：`IntegerAttr`、`StringAttr`、`DenseI64ArrayAttr` 等，不看位宽与取值）；
    /// 缺省同 [`holds`](Self::holds)
    fn kind_holds(ctx: &Context, a: Attr) -> bool {
        Self::holds(ctx, a)
    }

    /// 读入通用格式时查存储类；不对时报错同上游（"Invalid attribute `name` in property conversion: <属性>"，调用方加
    /// "invalid properties {..} for op <名>: " 前缀）
    fn check_kind(ctx: &Context, name: &str, field: &impl AttrField) -> Result<(), String> {
        match field.attr() {
            Some(a) if !Self::kind_holds(ctx, a) => Err(format!("Invalid attribute `{name}` in property conversion: {}", Printer::attr_text(ctx, a))),
            _ => Ok(()),
        }
    }

    /// 名为 `name` 的属性须满足约束；字段里没有属性时不查。报错同上游
    fn check(ctx: &Context, name: &str, field: &impl AttrField) -> Result<(), String> {
        match field.attr() {
            Some(a) if !Self::holds(ctx, a) => Err(format!("attribute '{name}' failed to satisfy constraint: {}", Self::summary())),
            _ => Ok(()),
        }
    }
}

// 谓词元组：全都满足，名字以空格相连（只在 `ConfinedAttr` 里用）
macro_rules! all_of_tuple {
    ($($t:ident),+) => {
        impl<$($t: AttrConstraint),+> AttrConstraint for ($($t,)+) {
            fn holds(ctx: &mlircontext::Context, a: Attr) -> bool {
                $($t::holds(ctx, a))&&+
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
    fn holds(ctx: &Context, a: Attr) -> bool {
        A::holds(ctx, a) && P::holds(ctx, a)
    }

    fn kind_holds(ctx: &Context, a: Attr) -> bool {
        A::kind_holds(ctx, a)
    }

    fn summary() -> String {
        format!("{} {}", A::summary(), P::summary())
    }
}

/// `AnyAttrOf<[A, B, ..]>`：写成 `AnyAttrOf<(A, B, ..)>`，任一满足，名字以 " or " 相连
pub struct AnyAttrOf<T>(PhantomData<T>);

/// 任一满足的元组（只在 `AnyAttrOf` 里用；裸元组是"全都满足"）
pub trait AnyOfAttrs {
    fn holds_any(ctx: &Context, a: Attr) -> bool;
    fn summaries() -> Vec<String>;
}

macro_rules! any_of_tuple {
    ($($t:ident),+) => {
        impl<$($t: AttrConstraint),+> AnyOfAttrs for ($($t,)+) {
            fn holds_any(ctx: &Context, a: Attr) -> bool {
                $($t::holds(ctx, a))||+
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
    fn holds(ctx: &Context, a: Attr) -> bool {
        T::holds_any(ctx, a)
    }

    /// 存储类是 `::mlir::Attribute`：什么都能转
    fn kind_holds(_: &Context, _: Attr) -> bool {
        true
    }

    fn summary() -> String {
        T::summaries().join(" or ")
    }
}

/// `AnyAttr`
pub struct AnyAttr;

impl AttrConstraint for AnyAttr {
    fn holds(_: &Context, _: Attr) -> bool {
        true
    }

    fn summary() -> String {
        String::from("any attribute")
    }
}

#[cfg(test)]
mod tests {
    use alloc::string::String;

    use mlircontext::{Attr, AttrData, Ty};

    use super::*;
    use crate::traits::*;

    fn int(ctx: &Context, v: i64, w: u32) -> Attr {
        ctx.attr(AttrData::int(i128::from(v), Some(ctx.int(w))))
    }

    #[test]
    fn confined_int() {
        let ctx = Context::new();
        type M = ConfinedAttr<I32Attr, IntIsOneOf<4, 16, 32>>;
        assert!(M::holds(&ctx, int(&ctx, 16, 32)));
        assert!(!M::holds(&ctx, int(&ctx, 8, 32)));
        assert!(!M::holds(&ctx, int(&ctx, 16, 64)));
        assert_eq!(M::check(&ctx, "m", &int(&ctx, 8, 32)), Err(String::from("attribute 'm' failed to satisfy constraint: 32-bit signless integer attribute whose value is one of {4, 16, 32}")));
        type R = ConfinedAttr<I64Attr, (IntMinValue<0>, IntMaxValue<15>)>;
        assert_eq!(R::summary(), "64-bit signless integer attribute whose minimum value is 0 whose maximum value is 15");
        assert!(R::holds(&ctx, int(&ctx, 15, 64)) && !R::holds(&ctx, int(&ctx, -1, 64)));
        assert_eq!(<ConfinedAttr<I32Attr, IntMinValue<{ -1 }>>>::summary(), "32-bit signless integer attribute whose minimum value is -1");
    }

    /// 同上游两层：存储类不对在读入时报 property conversion；存储类对、位宽 / 取值不对在校验时报 failed to satisfy constraint
    #[test]
    fn kind_then_constraint() {
        let ctx = Context::new();
        let s = ctx.attr(AttrData::Str { text: ctx.sym("x"), ty: None });
        assert_eq!(I64Attr::check_kind(&ctx, "alignment", &s), Err(String::from("Invalid attribute `alignment` in property conversion: \"x\"")));
        assert_eq!(I64Attr::check_kind(&ctx, "alignment", &int(&ctx, 4, 32)), Ok(()));
        assert_eq!(I64Attr::check(&ctx, "alignment", &int(&ctx, 4, 32)), Err(String::from("attribute 'alignment' failed to satisfy constraint: 64-bit signless integer attribute")));
        assert_eq!(<ConfinedAttr<I32Attr, IntIsOneOf<16, 32>>>::check_kind(&ctx, "m", &int(&ctx, 8, 32)), Ok(()));
        assert_eq!(<AnyAttrOf<(I32Attr, StrAttr)>>::check_kind(&ctx, "x", &Attr::UNIT), Ok(()));
    }

    #[test]
    fn optional_and_any_of() {
        let ctx = Context::new();
        let none: Option<Attr> = None;
        assert_eq!(I32Attr::check(&ctx, "x", &none), Ok(()));
        type A = AnyAttrOf<(I32Attr, I64Attr)>;
        assert_eq!(A::summary(), "32-bit signless integer attribute or 64-bit signless integer attribute");
        assert!(A::holds(&ctx, int(&ctx, 1, 64)));
    }

    #[test]
    fn dense_arrays() {
        let ctx = Context::new();
        let a = ctx.attr(AttrData::DenseArray { elem: Ty::I64, values: [1, 3].into() });
        assert!(<ConfinedAttr<DenseI64ArrayAttr, (DenseArrayStrictlySorted, DenseArrayNonNegative)>>::holds(&ctx, a));
        assert!(!DenseI32ArrayAttr::holds(&ctx, a));
        assert_eq!(<ConfinedAttr<DenseI64ArrayAttr, DenseArrayCount<3>>>::summary(), "i64 dense array attribute with exactly 3 elements");
    }
}
