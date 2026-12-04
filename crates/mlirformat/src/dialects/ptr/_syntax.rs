#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[cfg(any())] // phase 4 2c: gated
/// `!ptr.ptr_metadata<t>`
pub(super) fn metadata_of<'a>(t: &Type<'_>) -> Option<Type<'a>> {
    crate::parse::Parser::<'_, '_, crate::parse::NoOps>::read(&alloc::format!("!ptr.ptr_metadata<{t}>"), |q| q.ty()).ok().map(|t| t.owned())
}
