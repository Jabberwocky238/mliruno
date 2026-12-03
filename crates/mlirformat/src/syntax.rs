use crate::common::{Elem, Error};
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

crate::mlir::syntax! {
    DynamicIndexList($values, $integers) = "[" zip($integers, $values) "]";
}

/// Whether `custom<name>` is a directive of Rust code of its own
#[inline]
pub fn native(name: &str) -> bool {
    crate::directives::find(name).is_some()
}
