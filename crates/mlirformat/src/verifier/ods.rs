//! The ODS constraints checked of an op: its inherent attributes' ([`C`]) and its operands' and
//! results' kinds ([`K`]). Upstream ops' come from ODS (`ods.gen.rs`); a plugin's dialect gives
//! its own ops' through [`DialectRules`](super::DialectRules).

use crate::{Attribute, Signedness, Type};

#[path = "ods.gen.rs"]
mod table;

/// The signedness an integer constraint takes
#[derive(Debug, Clone, Copy)]
pub enum Sign {
    Signless,
    Signed,
    Unsigned,
    Any,
}

/// The element type of an array or elements constraint
#[derive(Debug, Clone, Copy)]
pub enum Elem {
    Int(u32),
    AnyInt(u32),
    Float(u32),
    Index,
}

/// The order of a dense array's values
#[derive(Debug, Clone, Copy)]
pub enum Order {
    Increasing,
    NonDecreasing,
}

/// What a type attribute must hold
#[derive(Debug, Clone, Copy)]
pub enum TypeOf {
    LlvmFunction,
    Function,
}

/// The ODS constraint of an attribute
#[derive(Debug, Clone, Copy)]
pub enum C<'s> {
    Int { width: u32, sign: Sign, min: Option<i64>, cases: Option<&'s [i64]> },
    AnyInt,
    Index,
    Float(u32),
    Bool,
    Str,
    Unit,
    Type(Option<TypeOf>),
    TypeArray,
    FlatSymbolRef,
    SymbolRef,
    DenseArray { elem: Elem, order: Option<Order>, min: Option<i64> },
    Elements { elem: Elem, shape: Option<&'s [i64]> },
    AnyOf(&'s [C<'s>]),
    Dialect(&'s str),
    DialectCases(&'s str, Pick<'s>),
}

/// The cases of a dialect enum attribute that are admitted
#[derive(Debug, Clone, Copy)]
pub enum Pick<'s> {
    OneOf(&'s [&'s str]),
    NoneOf(&'s [&'s str]),
}

impl Pick<'_> {
    fn admits(self, case: &str) -> bool {
        match self {
            Pick::OneOf(cs) => cs.contains(&case),
            Pick::NoneOf(cs) => !cs.contains(&case),
        }
    }
}

/// The kind of type an operand or result must be
#[derive(Debug, Clone, Copy)]
pub enum K {
    Any,
    Integer,
    Index,
    Float,
    Vector,
    Tensor,
    MemRef,
    Bool,
    BoolLike,
}

impl K {
    pub fn admits(self, t: &Type<'_>) -> bool {
        let shaped = |k: crate::ShapedKind| matches!(t, Type::Shaped(s) if s.kind == k);
        match (self, t) {
            (K::Any, _) => true,
            (_, Type::Extended(e)) if !e.name.contains('.') => true,
            (K::Integer, Type::Integer { .. }) | (K::Index, Type::Index) | (K::Float, Type::Float(_)) => true,
            (K::Vector, _) => shaped(crate::ShapedKind::Vector),
            (K::Tensor, _) => shaped(crate::ShapedKind::Tensor),
            (K::MemRef, _) => shaped(crate::ShapedKind::MemRef),
            (K::Bool, _) => *t == Type::I1,
            (K::BoolLike, Type::Shaped(s)) => s.kind == crate::ShapedKind::Vector && *s.elem == Type::I1 && s.shape.as_deref().is_some_and(|d| matches!(d, [crate::Dim::Static(2 | 3 | 4 | 8 | 16)])),
            (K::BoolLike, _) => *t == Type::I1,
            _ => false,
        }
    }

    pub(super) fn of_op(name: &str) -> (Option<&'static [K]>, Option<&'static [K]>) {
        table::KINDS.binary_search_by(|(n, _, _)| (*n).cmp(name)).map_or((None, None), |i| (table::KINDS[i].1, table::KINDS[i].2))
    }
}

fn value(lit: &str) -> Option<i128> {
    let (neg, digits) = lit.strip_prefix('-').map_or((false, lit), |d| (true, d));
    let v = match digits.strip_prefix("0x") {
        Some(h) => i128::from_str_radix(h, 16).ok()?,
        None => digits.parse().ok()?,
    };
    Some(if neg { -v } else { v })
}

impl Elem {
    fn admits(self, t: &Type<'_>) -> bool {
        match (self, t) {
            (Elem::Int(w), Type::Integer { signedness: Signedness::Signless, width }) | (Elem::AnyInt(w), Type::Integer { width, .. }) => *width == w,
            (Elem::Float(w), Type::Float(_)) => t.bit_width() == Some(w),
            (Elem::Index, Type::Index) => true,
            _ => false,
        }
    }
}

impl Sign {
    #[inline]
    fn admits(self, s: Signedness) -> bool {
        matches!((self, s), (Sign::Any, _) | (Sign::Signless, Signedness::Signless) | (Sign::Signed, Signedness::Signed) | (Sign::Unsigned, Signedness::Unsigned))
    }
}

impl C<'_> {
    pub fn admits(&self, a: Option<&Attribute<'_>>) -> bool {
        let a = match a {
            None | Some(Attribute::Unit) => return matches!(self, C::Unit | C::AnyOf(_)) && self.admits_unit(),
            Some(a) => a,
        };
        match (self, a) {
            (C::Int { width, sign, min, cases }, Attribute::Int { lit, ty }) => {
                let (s, w) = match ty {
                    None => (Signedness::Signless, 64),
                    Some(Type::Integer { signedness, width }) => (*signedness, *width),
                    Some(_) => return false,
                };
                let Some(v) = value(lit) else { return true };
                let bits = |x: i128| if *width >= 128 { x } else { x & ((1i128 << width) - 1) };
                sign.admits(s) && w == *width && min.is_none_or(|m| v >= i128::from(m)) && cases.is_none_or(|cs| cs.iter().any(|c| bits(i128::from(*c)) == bits(v)))
            }
            (C::Int { width: 1, .. }, Attribute::Bool(_)) | (C::Bool, Attribute::Bool(_)) => true,
            (C::Index, Attribute::Int { ty: Some(Type::Index), .. }) => true,
            (C::AnyInt, Attribute::Int { ty: None | Some(Type::Integer { .. } | Type::Index), .. }) => true,
            (C::Float(w), Attribute::Float { ty, .. }) => ty.as_ref().map_or(Some(64), Type::bit_width) == Some(*w),
            (C::Str, Attribute::Str { ty: None, .. }) => true,
            (C::Type(None), Attribute::Type(_)) => true,
            (C::Type(Some(TypeOf::LlvmFunction)), Attribute::Type(Type::Extended(e))) => e.name == "llvm.func",
            (C::Type(Some(TypeOf::Function)), Attribute::Type(Type::Function(_))) => true,
            (C::TypeArray, Attribute::Array(xs)) => xs.iter().all(|x| matches!(x, Attribute::Type(_))),
            (C::FlatSymbolRef, Attribute::SymbolRef(s)) => s.len() == 1,
            (C::SymbolRef, Attribute::SymbolRef(_)) => true,
            (C::DenseArray { elem, order, min }, Attribute::DenseArray { ty, values }) => {
                let vs: Option<alloc::vec::Vec<i128>> = values.iter().map(|v| value(v)).collect();
                elem.admits(ty)
                    && vs.is_none_or(|vs| {
                        min.is_none_or(|m| vs.iter().all(|v| *v >= i128::from(m)))
                            && match order {
                                Some(Order::Increasing) => vs.windows(2).all(|p| p[0] < p[1]),
                                Some(Order::NonDecreasing) => vs.windows(2).all(|p| p[0] <= p[1]),
                                None => true,
                            }
                    })
            }
            (C::Elements { elem, shape }, Attribute::Builtin { name, ty: Some(t @ Type::Shaped(s)), .. }) if matches!(&**name, "dense" | "dense_resource" | "sparse") => {
                let dims = s.shape.as_ref().map(|d| d.iter().map(|d| if let crate::Dim::Static(n) = d { *n } else { -1 }).collect::<alloc::vec::Vec<i64>>());
                elem.admits(t.element_type()) && shape.is_none_or(|want| dims.as_deref() == Some(want))
            }
            (C::AnyOf(cs), a) => cs.iter().any(|c| c.admits(Some(a))),
            (C::Dialect(name), Attribute::Extended { ext, .. }) => ext.name == *name || !ext.name.contains('.'),
            (C::DialectCases(name, pick), Attribute::Extended { ext, .. }) => {
                !ext.name.contains('.') || (ext.name == *name && ext.body.as_deref().map(|b| b.trim_start_matches('<').trim_end_matches('>').trim()).is_some_and(|c| pick.admits(c)))
            }
            (_, Attribute::Extended { .. }) => true,
            _ => false,
        }
    }

    fn admits_unit(&self) -> bool {
        match self {
            C::Unit => true,
            C::AnyOf(cs) => cs.iter().any(|c| c.admits_unit()),
            _ => false,
        }
    }

    pub(super) fn of_op(name: &str) -> &'static [(&'static str, C<'static>)] {
        table::OPS.binary_search_by(|(n, _)| (*n).cmp(name)).map_or(&[], |i| table::OPS[i].1)
    }
}
