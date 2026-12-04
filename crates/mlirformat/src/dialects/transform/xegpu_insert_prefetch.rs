#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.xegpu.insert_prefetch`: Adds xegpu prefetch ops to a load op.
///
/// Inserts `xegpu.prefetch_nd` operations for the given `xegpu.load_nd` op.
/// The load op must reside within the `scf.for` loop. Number of prefetch steps
/// is set by the `nb_prefetch` argument (default value is 1). Returns a handle
/// to the created `xegpu.create_nd_desc` op.
#[mlir::op("transform.xegpu.insert_prefetch", format = "$target `nb_prefetch` `=` ($dynamic_nb_prefetch^):($static_nb_prefetch)? attr-dict `:` functional-type($target $dynamic_nb_prefetch, $desc_op)", results(desc_op))]
pub struct InsertPrefetchOp<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    #[slot(dynamic_nb_prefetch_ty)]
    pub dynamic_nb_prefetch: Vec<ValueId>,
    #[attr(int = "i64", default = "1", optional)]
    pub static_nb_prefetch: Option<Attribute<'a>>,
    pub target_ty: Type<'a>,
    pub dynamic_nb_prefetch_ty: Vec<Type<'a>>,
    pub desc_op: Type<'a>,
}
