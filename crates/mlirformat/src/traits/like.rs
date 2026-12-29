//! 名字带 `Like` 的类型约束，同上游：标量本身，或以它为元素的 vector / tensor（值语义容器）。

use alloc::string::String;

use mlircontext::{Interners, ShapedKind, Ty};

use super::type_constraint::TypeConstraint;
use super::integer::signless;
use super::float::float;
use crate::shaped::Shaped;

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

fn non_zero_or_index(itn: &Interners, t: Ty) -> bool {
    signless(itn, t, false) || t == Ty::INDEX
}
