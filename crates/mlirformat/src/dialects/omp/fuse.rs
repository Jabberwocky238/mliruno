#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `omp.fuse`: OpenMP fuse operation
///
/// Represents the OpenMP fuse directive introduced in OpenMP 6.0.
///
/// The construct takes a loop sequence and merges the loops specifed by the
/// `looprange` clause and generates a loop sequence with the loops before the
/// `first` attribute untouched, the generated fused loop, and the loops after
/// the the `first` + `count` attributes untouched mantaining the orignal
/// order. If the `looprange` clause is not present all the loops in the
/// sequence are fused generating a single loop.
/// Each logical iteration of the fused loop executes a logical iteration of
/// each affected loop. The fused loop has the number of logical iterations
/// equal to the affected loop with most logical iterations.
///
/// The `first` and `count` attributes of the `looprange` clause are constant
/// and known beforehand if present.
///
/// The `looprange` clause contains a range that represent the loops affected
/// by a loop fusion. The `first` attribute is the first loop of the sequence
/// that will be affected and the `count` attribute is the number of loops that
/// are affected by the loop fusion.
#[mlir::op("omp.fuse", format = "custom<LoopTransformClis>($generatees, $applyees) oilist( `looprange` `(` `first` `=` $first `,` `count` `=` $count `)` ) attr-dict", traits(AttrSizedOperandSegments), ods("first" = C::Int { width: 64, sign: Sign::Signless, min: None, cases: None }, "count" = C::Int { width: 64, sign: Sign::Signless, min: None, cases: None }))]
pub struct FuseOp<'a> {
    #[slot(generatees_ty)]
    pub generatees: Vec<ValueId>,
    #[slot(applyees_ty)]
    pub applyees: Vec<ValueId>,
    #[attr(int = "i64")]
    pub first: Option<Attribute<'a>>,
    #[attr(int = "i64")]
    pub count: Option<Attribute<'a>>,
    #[dtype(is = "!omp.cli")]
    pub generatees_ty: Type<'a>,
    #[dtype(is = "!omp.cli")]
    pub applyees_ty: Type<'a>,
}
