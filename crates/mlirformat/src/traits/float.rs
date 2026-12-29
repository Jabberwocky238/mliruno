//! 标量浮点的类型约束（上游 `CommonTypeConstraints.td`）。

use alloc::{format, string::String};

use mlircontext::{FloatKind, Interners, Ty, TypeData};

use super::type_constraint::TypeConstraint;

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

pub(super) fn float(itn: &Interners, t: Ty) -> bool {
    matches!(itn.ty_data(t), TypeData::Float(_))
}
