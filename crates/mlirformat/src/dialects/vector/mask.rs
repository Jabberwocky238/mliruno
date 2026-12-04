#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `vector.mask`: Predicates a maskable vector operation
///
/// The `vector.mask` is a `MaskingOpInterface` operation that predicates the
/// execution of another operation. It takes an `i1` vector mask and an
/// optional passthru vector as arguments.
///
/// A implicitly `vector.yield`-terminated region encloses the operation to be
/// masked. Values used within the region are captured from above. Only one
/// *maskable* operation can be masked with a `vector.mask` operation at a time.
/// An operation is *maskable* if it implements the `MaskableOpInterface`. The
/// terminator yields all results from the maskable operation to the result of
/// this operation. No other values are allowed to be yielded.
///
/// An empty `vector.mask` operation is currently legal to enable optimizations
/// across the `vector.mask` region. However, this might change in the future
/// once vector transformations gain better support for `vector.mask`.
/// TODO: Consider making empty `vector.mask` illegal.
///
/// The vector mask argument holds a bit for each vector lane and determines
/// which vector lanes should execute the maskable operation and which ones
/// should not. The `vector.mask` operation returns the value produced by the
/// masked execution of the nested operation, if any. The masked-off lanes in
/// the result vector are taken from the corresponding lanes of the pass-thru
/// argument, if provided, or left unmodified, otherwise. At this point, 0-D
/// vectors are not supported by `vector.mask`. They may be supported in the
/// future.
///
/// The `vector.mask` operation does not prescribe how a maskable operation
/// should be masked or how a masked operation should be lowered. Masking
/// constraints and some semantic details are provided by each maskable
/// operation through the `MaskableOpInterface`. Lowering of masked operations
/// is implementation defined. For instance, scalarizing the masked operation
/// or executing the operation for the masked-off lanes are valid lowerings as
/// long as the execution of masked-off lanes does not change the observable
/// behavior of the program.
///
/// Examples:
///
/// ```text
///   %0 = vector.mask %mask { vector.reduction <add>, %a : vector<8xi32> into i32 } : vector<8xi1> -> i32
/// ```
///
/// ```text
///   %0 = vector.mask %mask, %passthru { arith.divsi %a, %b : vector<8xi32> } : vector<8xi1> -> vector<8xi32>
/// ```
///
/// ```text
///   vector.mask %mask { vector.transfer_write %val, %t0[%idx] : vector<16xf32>, memref<?xf32> } : vector<16xi1>
/// ```
///
/// ```text
///   vector.mask %mask { vector.transfer_write %val, %t0[%idx] : vector<16xf32>, tensor<?xf32> } : vector<16xi1> -> tensor<?xf32>
/// ```
///
/// Generic form only (custom C++ syntax).
#[mlir::op("vector.mask", results(results), traits(HasRecursiveMemoryEffects, NoRegionArguments, SingleBlock, SingleBlockImplicitTerminator = YieldOp))]
pub struct MaskOp<'a> {
    #[slot(mask_ty)]
    pub mask: ValueId,
    #[slot(passthru_ty)]
    pub passthru: Vec<ValueId>,
    #[region(name = "maskRegion")]
    pub mask_region: RegionId,
    pub mask_ty: Type<'a>,
    pub passthru_ty: Vec<Type<'a>>,
    pub results: Vec<Type<'a>>,
}
