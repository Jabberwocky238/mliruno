//! 操作数 / 结果的类型约束（上游 ODS 的 `TypeConstraint`，如 `FloatLike`）：判定与报错里的名字。
//! `#[mlir::op(.., traits(FloatLike(lhs, rhs, result)))]` 的约束项由宏生成对这里的调用（SPEC 12.13）。

use alloc::format;
use alloc::string::String;

use mlircontext::{ShapedKind, Signedness, Type};

/// 一种类型约束。名字带 `Like` 的同上游：标量本身，或以它为元素的 vector / tensor（值语义容器）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TypeConstraint {
    /// `I1`：标量 `i1`
    I1,
    /// `BoolLike`：`i1`
    BoolLike,
    /// `FloatLike`：任意浮点
    FloatLike,
    /// `SignlessIntegerOrIndexLike`：无符号性的整数或 `index`
    SignlessIntegerOrIndexLike,
    /// `AnySignlessIntegerOrIndex`：标量的无符号性整数或 `index`
    SignlessIntegerOrIndex,
    /// arith 的 `Arith_SignlessIntegerOrIndexLike`：同上，但不要 `i0`
    NonZeroSignlessIntegerOrIndexLike,
    /// `SignlessFixedWidthIntegerLike`：不含 `index`、不含 `i0` 的无符号性整数
    SignlessFixedWidthIntegerLike,
    /// arith 的 `IndexCastTypeConstraint`：`NonZeroSignlessIntegerOrIndexLike`，或元素为它的 memref
    IndexCastLike,
    /// arith 的 `BitcastTypeConstraint`：`SignlessFixedWidthIntegerLike`、`FloatLike`，或元素为二者的 memref
    BitcastLike,
}

impl TypeConstraint {
    /// 报错里的名字（上游约束的 `summary`）
    pub fn summary(self) -> &'static str {
        match self {
            Self::I1 => "1-bit signless integer",
            Self::BoolLike => "bool-like",
            Self::FloatLike => "floating-point-like",
            Self::SignlessIntegerOrIndexLike => "signless-integer-like",
            Self::SignlessIntegerOrIndex => "signless integer or index",
            Self::NonZeroSignlessIntegerOrIndexLike => "signless-non-zero-bitwidth-integer-like",
            Self::SignlessFixedWidthIntegerLike => "signless-fixed-width-integer-like",
            Self::IndexCastLike => "signless-non-zero-bitwidth-integer-like or memref of signless-integer",
            Self::BitcastLike => "non-zero-bitwidth-signless-integer-or-float-like or memref of non-zero-bitwidth signless integer or float",
        }
    }

    /// `ty` 满足约束
    pub fn holds(self, ty: &Type<'_>) -> bool {
        match self {
            Self::I1 => *ty == Type::I1,
            Self::BoolLike => Self::like(ty, |t| *t == Type::I1),
            Self::FloatLike => Self::like(ty, Self::float),
            Self::SignlessIntegerOrIndexLike => Self::like(ty, |t| Self::signless(t, true) || *t == Type::Index),
            Self::SignlessIntegerOrIndex => Self::signless(ty, true) || *ty == Type::Index,
            Self::NonZeroSignlessIntegerOrIndexLike => Self::like(ty, Self::non_zero_or_index),
            Self::SignlessFixedWidthIntegerLike => Self::like(ty, |t| Self::signless(t, false)),
            Self::IndexCastLike => Self::like(ty, Self::non_zero_or_index) || Self::memref_of(ty, Self::non_zero_or_index),
            Self::BitcastLike => {
                let scalar = |t: &Type<'_>| Self::signless(t, false) || Self::float(t);
                Self::like(ty, scalar) || Self::memref_of(ty, scalar)
            }
        }
    }

    /// 第 `index` 个操作数（`what` 为 `operand`）或结果（`result`）的类型 `ty` 须满足约束；不满足时的报错同上游
    pub fn check(self, what: &str, index: usize, ty: &Type<'_>) -> Result<(), String> {
        if self.holds(ty) {
            return Ok(());
        }
        Err(format!("{what} #{index} must be {}, but got '{ty}'", self.summary()))
    }

    /// 标量本身满足 `scalar`，或是元素满足 `scalar` 的 vector / tensor
    fn like(ty: &Type<'_>, scalar: impl Fn(&Type<'_>) -> bool) -> bool {
        match ty.shaped() {
            Some(s) if s.kind != ShapedKind::MemRef => scalar(&s.elem),
            Some(_) => false,
            None => scalar(ty),
        }
    }

    /// 元素满足 `scalar` 的 memref
    fn memref_of(ty: &Type<'_>, scalar: impl Fn(&Type<'_>) -> bool) -> bool {
        ty.shaped().is_some_and(|s| s.kind == ShapedKind::MemRef && scalar(&s.elem))
    }

    fn float(t: &Type<'_>) -> bool {
        matches!(t, Type::Float(_))
    }

    /// 无符号性的整数；`zero` 时也要 `i0`
    fn signless(t: &Type<'_>, zero: bool) -> bool {
        matches!(t, Type::Integer { signedness: Signedness::Signless, width } if zero || *width != 0)
    }

    fn non_zero_or_index(t: &Type<'_>) -> bool {
        Self::signless(t, false) || *t == Type::Index
    }
}
