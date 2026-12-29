//! 标量整数与 `index` 的类型约束（上游 `CommonTypeConstraints.td`）。

use alloc::{format, string::String};

use mlircontext::{Interners, Signedness, Ty, TypeData};

use super::type_constraint::TypeConstraint;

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

/// 无符号性的整数；`zero` 时也要 `i0`
pub(super) fn signless(itn: &Interners, t: Ty, zero: bool) -> bool {
    matches!(itn.ty_data(t), TypeData::Integer { signedness: Signedness::Signless, width } if zero || *width != 0)
}
