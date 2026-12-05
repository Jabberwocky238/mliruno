//! `DestructurableTypeInterface`: a type made of parts, each reached by an index attribute
//! (upstream `DestructurableTypeInterface`). A type is no op of the registry's enums: the dialects
//! whose types implement it are asked in turn, each by its own types (the llvm dialect's
//! `!llvm.struct` / `!llvm.array`, the memref dialect's memref of static shape).

use super::*;

/// The index and type of each part of `ty`; `None` where it is not destructurable
/// (`getSubelementIndexMap`)
pub fn get_subelement_index_map<'a>(ty: &Type<'a>) -> Option<Vec<(Attribute<'a>, Type<'a>)>> {
    #[cfg(feature = "dialect.llvm")]
    if let Some(m) = crate::dialects::llvm_subelement_index_map(ty) {
        return Some(m);
    }
    #[cfg(feature = "dialect.memref")]
    if let Some(m) = crate::dialects::memref_subelement_index_map(ty) {
        return Some(m);
    }
    let _ = ty;
    None
}

/// The type of the part of `ty` at `index`; `None` where there is none (`getTypeAtIndex`)
pub fn get_type_at_index<'a>(ty: &Type<'a>, index: &Attribute<'a>) -> Option<Type<'a>> {
    #[cfg(feature = "dialect.llvm")]
    if let Some(t) = crate::dialects::llvm_type_at_index(ty, index) {
        return Some(t);
    }
    #[cfg(feature = "dialect.memref")]
    if let Some(t) = crate::dialects::memref_type_at_index(ty, index) {
        return Some(t);
    }
    let _ = (ty, index);
    None
}
