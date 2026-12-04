#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.num_associations`: Returns the number of payload objects associated with the argument
///
/// Given an argument, handle or parameter, returns a new parameter associated
/// with a single 64-bit number that corresponds to the number of payload
/// objects (operations or values for a handle, attributes for a parameter)
/// associated with the argument.
///
/// Always succeeds.
#[mlir::op("transform.num_associations", format = "$handle attr-dict `:` functional-type($handle, $num)", results(num), traits(ParamProducerTransformOpTrait), effects(custom))]
pub struct NumAssociationsOp<'a> {
    #[slot(handle_ty)]
    pub handle: ValueId,
    pub handle_ty: Type<'a>,
    pub num: Type<'a>,
}
