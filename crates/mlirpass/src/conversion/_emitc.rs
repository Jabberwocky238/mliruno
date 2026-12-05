//! What the conversions to emitc share (upstream `EmitC/Transforms/TypeConversions.cpp` and the
//! helpers of `ArithToEmitC.cpp`): the type conversion (types emitc supports kept, `index` as
//! `size_t`, static memrefs as arrays or pointers) and the integer types arithmetic goes through

use alloc::vec;
use alloc::vec::Vec;
use mlircontext::{Attribute, Shaped, ShapedKind, Signedness, Str, Type};
use mlirformat::emitc::EmitcType;

use crate::analysis::MemrefLayout;
use crate::rewrite::TypeConversion;

/// Whether memref `s` becomes an array: static, positive sizes, identity layout
pub(crate) fn memref_legal(s: &Shaped<'_>) -> bool {
    let dims = s.dims().unwrap_or_default();
    s.kind == ShapedKind::MemRef && s.shape.is_some() && dims.iter().all(|d| *d > 0) && s.identity_layout()
}

/// emitc's types: the memref conversions over a converter keeping the types emitc supports and,
/// with `SIZE_T`, `index` as `size_t` (upstream `populateEmitCSizeTTypeConversions`)
/// (`MEMREF`: with the memref conversions)
pub(crate) struct EmitcTypes<const SIZE_T: bool, const MEMREF: bool>;

impl<const SIZE_T: bool, const MEMREF: bool> TypeConversion for EmitcTypes<SIZE_T, MEMREF> {
    fn convert<'a>(t: &Type<'a>) -> Option<Vec<Type<'a>>> {
        match t {
            Type::Index if SIZE_T => Some(vec![EmitcType::size_t()]),
            Type::Shaped(s) if MEMREF && s.kind == ShapedKind::MemRef && memref_legal(s) => {
                let elem = Self::convert_one(&s.elem)?;
                let dims = s.dims().unwrap_or_default();
                Some(vec![if dims.is_empty() { EmitcType::ptr(&elem) } else { EmitcType::array(&dims, &elem) }])
            }
            t if EmitcType::supported(t) => Some(vec![t.clone()]),
            _ => None,
        }
    }
}

pub(crate) fn i1(t: &Type<'_>) -> bool {
    matches!(t, Type::Integer { width: 1, .. })
}

/// `t` signed or unsigned (`size_t` / `ptrdiff_t` for the pointer-wide ones)
pub(crate) fn signedness<'a>(t: &Type<'a>, unsigned: bool) -> Type<'a> {
    match t {
        Type::Integer { signedness, width } if (*signedness == Signedness::Unsigned) != unsigned => Type::Integer { signedness: if unsigned { Signedness::Unsigned } else { Signedness::Signed }, width: *width },
        t if EmitcType::pointer_wide(t) && (EmitcType::kind(t) == Some("size_t")) != unsigned => {
            if unsigned {
                EmitcType::size_t()
            } else {
                EmitcType::ptrdiff_t()
            }
        }
        t => t.clone(),
    }
}

pub(crate) fn unsigned<'a>(width: u32) -> Type<'a> {
    Type::Integer { signedness: Signedness::Unsigned, width }
}

pub(crate) fn width(t: &Type<'_>) -> u32 {
    match t {
        Type::Integer { width, .. } => *width,
        _ => 0,
    }
}

/// The integer attribute `v` of type `ty`
pub(crate) fn int<'a>(v: i64, ty: Type<'a>) -> Attribute<'a> {
    Attribute::Int { lit: Str::Owned(alloc::format!("{v}")), ty: Some(ty) }
}
