//! 行为"组合运算"：可归约的二元组合运算（`arith.addf`、`arith.maxsi` ..，MLIR 的 `arith::AtomicRMWKind` 里除 `assign` 外的那些）
//! 共有的性质——从 op 名 / 原子读改写种类认出、单位元（MLIR `arith::getIdentityValueAttr`）。
//! 用到的地方：affine-super-vectorize、lower-affine 的 `affine.parallel` 归约、shard-partition 的 linalg 归约。

use mlircontext::{ApFloat, ApInt, Attribute, IntoStatic, Scalar, Type};

/// 组合运算的种类
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Combiner {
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

impl Combiner {
    pub(crate) fn of(name: &str) -> Option<Self> {
        Some(match name {
            "arith.addf" => Combiner::AddF,
            "arith.mulf" => Combiner::MulF,
            "arith.addi" => Combiner::AddI,
            "arith.muli" => Combiner::MulI,
            "arith.andi" => Combiner::AndI,
            "arith.ori" => Combiner::OrI,
            "arith.xori" => Combiner::XOrI,
            "arith.minimumf" => Combiner::MinimumF,
            "arith.maximumf" => Combiner::MaximumF,
            "arith.minnumf" => Combiner::MinNumF,
            "arith.maxnumf" => Combiner::MaxNumF,
            "arith.minsi" => Combiner::MinSI,
            "arith.maxsi" => Combiner::MaxSI,
            "arith.minui" => Combiner::MinUI,
            "arith.maxui" => Combiner::MaxUI,
            _ => return None,
        })
    }

    /// `arith::AtomicRMWKind` 的编号 `k` 对应的组合运算（`assign` 没有）
    pub(crate) fn of_atomic_rmw(k: i64) -> Option<Self> {
        use mlirformat::dialects::memref::AtomicRMWKind as K;
        use mlirformat::Cases;
        Some(match K::from_index(k)? {
            K::addf => Combiner::AddF,
            K::addi => Combiner::AddI,
            K::andi => Combiner::AndI,
            K::maximumf => Combiner::MaximumF,
            K::maxnumf => Combiner::MaxNumF,
            K::maxs => Combiner::MaxSI,
            K::maxu => Combiner::MaxUI,
            K::minimumf => Combiner::MinimumF,
            K::minnumf => Combiner::MinNumF,
            K::mins => Combiner::MinSI,
            K::minu => Combiner::MinUI,
            K::mulf => Combiner::MulF,
            K::muli => Combiner::MulI,
            K::ori => Combiner::OrI,
            K::xori => Combiner::XOrI,
            K::assign => return None,
        })
    }

    /// 单位元做成类型为 `ty` 的标量常量属性；没有时为 `None`
    pub(crate) fn identity_attr(self, ty: &Type<'_>) -> Option<Attribute<'static>> {
        Some(self.identity(ty)?.into_attr(ty.clone()).into_static())
    }

    /// `vector.reduction` 的 `#vector.kind`
    pub(crate) fn vector_kind(self) -> &'static str {
        match self {
            Combiner::AddF | Combiner::AddI => "add",
            Combiner::MulF | Combiner::MulI => "mul",
            Combiner::AndI => "and",
            Combiner::OrI => "or",
            Combiner::XOrI => "xor",
            Combiner::MinimumF => "minimumf",
            Combiner::MaximumF => "maximumf",
            Combiner::MinNumF => "minnumf",
            Combiner::MaxNumF => "maxnumf",
            Combiner::MinSI => "minsi",
            Combiner::MaxSI => "maxsi",
            Combiner::MinUI => "minui",
            Combiner::MaxUI => "maxui",
        }
    }

    /// 单位元（MLIR `getIdentityValueAttr`）
    pub(crate) fn identity(self, ty: &Type<'_>) -> Option<Scalar> {
        if let Type::Float(k) = ty {
            let f = |x: f64| ApFloat::from_f64(*k, x).map(Scalar::Float);
            return match self {
                Combiner::AddF => Scalar::zero(ty),
                Combiner::MulF => f(1.0),
                Combiner::MaximumF => f(f64::NEG_INFINITY),
                Combiner::MinimumF => f(f64::INFINITY),
                Combiner::MaxNumF => f(-f64::NAN),
                Combiner::MinNumF => f(f64::NAN),
                _ => None,
            };
        }
        let (w, _) = ty.int_width()?;
        let i = |v: ApInt| Some(Scalar::Int(v));
        match self {
            Combiner::AddI | Combiner::MaxUI | Combiner::OrI | Combiner::XOrI => i(ApInt::zero(w)),
            Combiner::AndI | Combiner::MinUI => i(ApInt::all_ones(w)),
            Combiner::MaxSI => i(ApInt::signed_min(w)),
            Combiner::MinSI => i(ApInt::signed_max(w)),
            Combiner::MulI => i(ApInt::new(w, 1)),
            _ => None,
        }
    }
}
