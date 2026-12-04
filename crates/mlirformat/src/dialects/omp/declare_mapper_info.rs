#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `omp.declare_mapper.info`: declare mapper info
///
/// This Op is used to capture the map information related to it's
/// parent DeclareMapperOp.
///
/// The optional `map_vars` maps data from the current task's data environment
/// to the device data environment.
///
/// The optional `map_iterated` holds iterator-produced handles (from
/// `omp.iterator`) whose bodies create `omp.map.info` ops, specifying
/// map entries expanded at runtime via an iterator modifier.
#[mlir::op("omp.declare_mapper.info", format = "oilist( `map_entries` `(` $map_vars `:` type($map_vars) `)` | `map_iterated` `(` $map_iterated `:` type($map_iterated) `)` ) attr-dict", traits(AttrSizedOperandSegments, HasParent = [DeclareMapperOp], IsTerminator))]
pub struct DeclareMapperInfoOp<'a> {
    #[slot(map_vars_ty)]
    pub map_vars: Vec<ValueId>,
    #[slot(map_iterated_ty)]
    pub map_iterated: Vec<ValueId>,
    pub map_vars_ty: Vec<Type<'a>>,
    pub map_iterated_ty: Vec<Type<'a>>,
}
