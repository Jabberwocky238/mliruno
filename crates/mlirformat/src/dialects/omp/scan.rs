#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `omp.scan`: scan directive
///
/// The scan directive allows to specify scan reductions. It should be
/// enclosed within a parent directive along with which a reduction clause
/// with `inscan` modifier must be specified. The scan directive allows to
/// split code blocks into input phase and scan phase in the region
/// enclosed by the parent.
///
/// The inclusive clause is used on a separating directive that separates a
/// structured block into two structured block sequences. If it is specified,
/// the input phase includes the preceding structured block sequence and the
/// scan phase includes the following structured block sequence.
///
/// The `inclusive_vars` is a variadic list of operands that specifies the
/// scan-reduction accumulator symbols.
///
/// The exclusive clause is used on a separating directive that separates a
/// structured block into two structured block sequences. If it
/// is specified, the input phase excludes the preceding structured block
/// sequence and instead includes the following structured block sequence,
/// while the scan phase includes the preceding structured block sequence.
///
/// The `exclusive_vars` is a variadic list of operands that specifies the
/// scan-reduction accumulator symbols.
#[mlir::op("omp.scan", format = "oilist( `inclusive` `(` $inclusive_vars `:` type($inclusive_vars) `)` | `exclusive` `(` $exclusive_vars `:` type($exclusive_vars) `)` ) attr-dict", traits(AttrSizedOperandSegments), effects(write(op)))]
pub struct ScanOp<'a> {
    #[slot(inclusive_vars_ty)]
    pub inclusive_vars: Vec<ValueId>,
    #[slot(exclusive_vars_ty)]
    pub exclusive_vars: Vec<ValueId>,
    pub inclusive_vars_ty: Vec<Type<'a>>,
    pub exclusive_vars_ty: Vec<Type<'a>>,
}
