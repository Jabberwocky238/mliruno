#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.annotate`: Annotates the target operation with an attribute by name
///
/// Adds an attribute with the given `name` to the `target` operation. An
/// optional `param` handle can be provided to give the attribute a specific
/// value, else a UnitAttr is added. A single attribute will be broadcasted to
/// all target operations, otherwise the attributes will be mapped 1:1 based on
/// the order within the handles.
///
/// Produces a silenceable failure if the length of the parameter payload does
/// not match the length of the target payload. Does not consume the provided
/// handles.
#[mlir::op("transform.annotate", format = "$target $name attr-dict (`=` $param^)?`:` type($target) (`,` type($param)^)?", effects(custom), ods("name" = C::Str))]
pub struct AnnotateOp<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    #[slot(param_ty)]
    pub param: Vec<ValueId>,
    pub name: Attribute<'a>,
    pub target_ty: Type<'a>,
    pub param_ty: Vec<Type<'a>>,
}
