#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

// The sparse_tensor ops of a custom form of MLIR's C++ (`SparseTensorDialect.cpp`)


// ---- from sparse_tensor.gen.rs ----

/// `sparse_tensor.extract_iteration_space`: Extracts an iteration space from a sparse tensor between certain levels
///
/// Extracts a `!sparse_tensor.iter_space` from a sparse tensor between
/// certain (consecutive) levels. For sparse levels, it is usually done by
/// loading a postion range from the underlying sparse tensor storage.
/// E.g., for a compressed level, the iteration space is extracted by
/// [pos[i], pos[i+1]) supposing the the parent iterator points at `i`.
///
/// `tensor`: the input sparse tensor that defines the iteration space.
/// `parentIter`: the iterator for the previous level, at which the iteration space
/// at the current levels will be extracted.
/// `loLvl`, `hiLvl`: the level range between [loLvl, hiLvl) in the input tensor that
/// the returned iteration space covers. `hiLvl - loLvl` defines the dimension of the
/// iteration space.
///
/// The type of returned the value is must be
/// `!sparse_tensor.iter_space<#INPUT_ENCODING, lvls = $loLvl to $hiLvl>`.
/// The returned iteration space can then be iterated over by
/// `sparse_tensor.iterate` operations to visit every stored element
/// (usually nonzeros) in the input sparse tensor.
///
/// Example:
/// ```mlir
/// // Extracts a 1-D iteration space from a COO tensor at level 1.
/// %space = sparse_tensor.iteration.extract_space %sp at %it1 lvls = 1
///   : tensor<4x8xf32, #COO>, !sparse_tensor.iterator<#COO, lvls = 0>
///  ->!sparse_tensor.iter_space<#COO, lvls = 1>
/// ```
#[mlir::op("sparse_tensor.extract_iteration_space", format = "$tensor (`at` $parentIter^)? `lvls` `=` custom<LevelRange>($loLvl, $hiLvl) attr-dict `:` type($tensor) (`,` type($parentIter)^)? `->` qualified(type($extractedSpace))", results(extracted_space), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects())]
pub struct ExtractIterSpaceOp<'a> {
    #[slot(tensor_ty)]
    pub tensor: ValueId,
    #[slot(parent_iter_ty, name = "parentIter")]
    pub parent_iter: Vec<ValueId>,
    #[attr(name = "loLvl", int = "index")]
    pub lo_lvl: Attribute<'a>,
    #[attr(name = "hiLvl", int = "index")]
    pub hi_lvl: Attribute<'a>,
    pub tensor_ty: Type<'a>,
    pub parent_iter_ty: Vec<Type<'a>>,
    #[dtype(name = "extractedSpace", strip = "sparse_tensor.iter_space")]
    pub extracted_space: Type<'a>,
}
