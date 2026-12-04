#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.print`: Dump each payload op
///
/// Prints each payload op that is associated with the `target` operand to
/// `stdout`. It also prints the `name` string attribute. If no target is
/// specified, the top-level op is dumped.
///
/// This op is useful for printf-style debugging.
///
/// Supported printing flag attributes:
/// * `assume_verified` -- skips verification when the unit attribute is
///   specified. This improves performace but may lead to crashes and
///   unexpected behavior when the printed payload op is invalid.
/// * `use_local_scope` -- prints in local scope when the unit attribute is
///   specified. This improves performance but may not be identical to
///   printing within the full module.
/// * `skip_regions` -- does not print regions of operations when the unit
///   attribute is specified.
#[mlir::op("transform.print", format = "$target attr-dict (`:` type($target)^)?", effects(custom), ods("name" = C::Str, "assume_verified" = C::Unit, "use_local_scope" = C::Unit, "skip_regions" = C::Unit))]
pub struct PrintOp<'a> {
    #[slot(target_ty)]
    pub target: Vec<ValueId>,
    pub name: Option<Attribute<'a>>,
    pub assume_verified: bool,
    pub use_local_scope: bool,
    pub skip_regions: bool,
    pub target_ty: Vec<Type<'a>>,
}
