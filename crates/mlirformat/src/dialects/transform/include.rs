#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `transform.include`: Includes a named transform sequence
///
/// The application of this transform operation is equivalent to applying the
/// operations contained in the named transform sequence with operands being
/// remapped to block arguments. The behavior of the operation when a
/// transformation in the included named sequence produces a silenceable error
/// is controlled by the `failure_propagation_mode` attribute. When set to
/// `propagate`, the failure of any nested transformation in the sequence
/// implies immediate failure of the entire sequence with a silenceable error,
/// and no further transformation is attempted. When set to `suppress`,
/// silenceable errors in nested operations are ignored and further
/// transformations are applied. Beware that even silenceable errors may leave
/// the payload IR in a state unsuitable for further transformations. It is the
/// responsibility of the user to ensure the following transformations are
/// robust enough when errors are suppressed. Definite errors are propagated
/// immediately regardless of the mode. The objects associated with the results
/// of this operation are the same as those associated with the operands of the
/// `transform.yield` in the referenced named sequence.
#[mlir::op("transform.include", format = "$target `failures` `(` $failure_propagation_mode `)``(` $operands `)` attr-dict `:` functional-type($operands, $results)", results(results), effects(custom), ods("target" = C::SymbolRef, "failure_propagation_mode" = C::Int { width: 32, sign: Sign::Signless, min: None, cases: Some(&[1, 2]) }))]
pub struct IncludeOp<'a> {
    #[slot(operands_ty)]
    pub operands: Vec<ValueId>,
    pub target: Attribute<'a>,
    #[attr(int = "i32")]
    pub failure_propagation_mode: FailurePropagationMode,
    pub arg_attrs: Option<Attribute<'a>>,
    pub res_attrs: Option<Attribute<'a>>,
    pub operands_ty: Vec<Type<'a>>,
    pub results: Vec<Type<'a>>,
}
