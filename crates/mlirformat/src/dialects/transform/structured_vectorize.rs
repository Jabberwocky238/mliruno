#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Vectorize the target ops, which must be Linalg ops.
///
/// Use the optional vector sizes to specify exactly what configuration the
/// vectorizer should use. It will then use masked vectors of the specified
/// size to enforce this configuration ("masked vectorization"). If no vector
/// sizes are specified, the vectorizer will infer the shapes to use from the
/// target Linalg ops ("regular vectorization"). More specifically:
///
/// ```mlir
/// # Masked vectorization - vector sizes are specified explicitly
/// transform.structured.vectorize %target vector_sizes [1, 4] : !transform.any_op
/// # Regular vectorization - vector sizes are inferred from the target Op
/// transform.structured.vectorize %target : !transform.any_op
/// ```
///
/// The vector sizes can be either static or dynamic (SSA values). In case of
/// SSA values, the handle must be mapped to exactly one payload op with
/// exactly one index-typed result.
///
/// Note: The input vector sizes must be bigger than or equal to their
/// counterpart iteration space sizes.
///
/// Typically this operator should be applied to linalg operations that have
/// already been tiled to the appropriate sizes.
///
/// #### Return modes:
///
/// This operation produces a silenceable failure if at least one target op is
/// not a Linalg op or fails to vectorize. It produces a definite failure if
/// the dynamic vector sizes (SSA values) do not satisfy the constraints
/// mentioned above.
#[mlir::op("transform.structured.vectorize", format = "$target oilist( `vector_sizes` custom<DynamicIndexList>( $vector_sizes, $static_vector_sizes, $scalable_sizes)) attr-dict `:` type($target)(`,`type($vector_sizes)^)?")]
pub struct VectorizeOp<'a> {
    #[slot(target_ty)]
    pub target: ValueId,
    #[slot(vector_sizes_ty)]
    pub vector_sizes: Vec<ValueId>,
    #[attr(dense = "i64", default = "{}", optional)]
    pub static_vector_sizes: Option<Attribute<'a>>,
    pub vectorize_nd_extract: bool,
    pub assume_dynamic_dims_match_vec_sizes: bool,
    pub create_named_contraction: bool,
    #[attr(dense = "i1", default = "{}", optional)]
    pub scalable_sizes: Option<Attribute<'a>>,
    pub target_ty: Type<'a>,
    pub vector_sizes_ty: Vec<Type<'a>>,
}
