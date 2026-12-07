//! 归约种类（MLIR `arith::AtomicRMWKind` 中可向量化的那些）。

use mlircontext::{ApFloat, ApInt, Scalar, Type};

/// 归约种类（MLIR 的 `AtomicRMWKind` 中可向量化的那些）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    AddF,
    MulF,
    AddI,
    MulI,
    AndI,
    OrI,
    XOrI,
    MinimumF,
    MaximumF,
    MinNumF,
    MaxNumF,
    MinSI,
    MaxSI,
    MinUI,
    MaxUI,
}

impl Kind {
    pub(super) fn of(name: &str) -> Option<Self> {
        Some(match name {
            "arith.addf" => Kind::AddF,
            "arith.mulf" => Kind::MulF,
            "arith.addi" => Kind::AddI,
            "arith.muli" => Kind::MulI,
            "arith.andi" => Kind::AndI,
            "arith.ori" => Kind::OrI,
            "arith.xori" => Kind::XOrI,
            "arith.minimumf" => Kind::MinimumF,
            "arith.maximumf" => Kind::MaximumF,
            "arith.minnumf" => Kind::MinNumF,
            "arith.maxnumf" => Kind::MaxNumF,
            "arith.minsi" => Kind::MinSI,
            "arith.maxsi" => Kind::MaxSI,
            "arith.minui" => Kind::MinUI,
            "arith.maxui" => Kind::MaxUI,
            _ => return None,
        })
    }

    /// `vector.reduction` 的 `#vector.kind`
    pub(super) fn vector_kind(self) -> &'static str {
        match self {
            Kind::AddF | Kind::AddI => "add",
            Kind::MulF | Kind::MulI => "mul",
            Kind::AndI => "and",
            Kind::OrI => "or",
            Kind::XOrI => "xor",
            Kind::MinimumF => "minimumf",
            Kind::MaximumF => "maximumf",
            Kind::MinNumF => "minnumf",
            Kind::MaxNumF => "maxnumf",
            Kind::MinSI => "minsi",
            Kind::MaxSI => "maxsi",
            Kind::MinUI => "minui",
            Kind::MaxUI => "maxui",
        }
    }

    /// 单位元（MLIR `getIdentityValueAttr`）
    pub(super) fn identity(self, ty: &Type<'_>) -> Option<Scalar> {
        if let Type::Float(k) = ty {
            let f = |x: f64| ApFloat::from_f64(*k, x).map(Scalar::Float);
            return match self {
                Kind::AddF => Scalar::zero(ty),
                Kind::MulF => f(1.0),
                Kind::MaximumF => f(f64::NEG_INFINITY),
                Kind::MinimumF => f(f64::INFINITY),
                Kind::MaxNumF => f(-f64::NAN),
                Kind::MinNumF => f(f64::NAN),
                _ => None,
            };
        }
        let (w, _) = ty.int_width()?;
        let i = |v: ApInt| Some(Scalar::Int(v));
        match self {
            Kind::AddI | Kind::MaxUI | Kind::OrI | Kind::XOrI => i(ApInt::zero(w)),
            Kind::AndI | Kind::MinUI => i(ApInt::all_ones(w)),
            Kind::MaxSI => i(ApInt::signed_min(w)),
            Kind::MinSI => i(ApInt::signed_max(w)),
            Kind::MulI => i(ApInt::new(w, 1)),
            _ => None,
        }
    }
}
