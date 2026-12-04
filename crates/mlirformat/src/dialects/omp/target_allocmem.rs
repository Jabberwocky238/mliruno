#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `omp.target_allocmem`: allocate storage on an openmp device for an object of a given type
///
/// Allocates memory on the specified OpenMP device for an object of the given
/// type. Returns an integer value representing the device pointer to the
/// allocated memory. The memory is uninitialized after allocation. Operations
/// must be paired with  `omp.target_freemem` to avoid memory leaks.
///
/// ```mlir
///   // Allocate a static 3x3 integer vector on device 0
///   %device_0 = arith.constant 0 : i32
///   %ptr_static = omp.target_allocmem %device_0 : i32, vector<3x3xi32>
///   // ... use %ptr_static ...
///   omp.target_freemem %device_0, %ptr_static : i32, i64
///
///   // Allocate a dynamic 2D Fortran array (fir.array) on device 1
///   %device_1 = arith.constant 1 : i32
///   %rows = arith.constant 10 : index
///   %cols = arith.constant 20 : index
///   %ptr_dynamic = omp.target_allocmem %device_1 : i32, !fir.array<?x?xf32>, %rows, %cols : index, index
///   // ... use %ptr_dynamic ...
///   omp.target_freemem %device_1, %ptr_dynamic : i32, i64
/// ```
///
/// The `device` is an integer ID of the OpenMP device where the memory will be
/// allocated.
///
/// The `in_type` is the type of the object for which memory is being allocated.
/// For arrays, this can be a static or dynamic array type.
///
/// The optional `uniq_name` is a unique name for the allocated memory.
///
/// The optional `bindc_name` is a name used for C interoperability.
///
/// The `typeparams` are runtime type parameters for polymorphic or
/// parameterized types. These are typically integer values that define aspects
/// of a type not fixed at compile time.
///
/// The `shape` holds runtime shape operands for dynamic arrays. Each operand is
/// an integer value representing the extent of a specific dimension.
#[mlir::op("omp.target_allocmem", format = "$device `:` type($device) `,` custom<HeapAllocClause>($in_type, $typeparams, type($typeparams), $shape, type($shape)) attr-dict", results(result), traits(AttrSizedOperandSegments), effects(alloc(op)), ods("in_type" = C::Type(None), "uniq_name" = C::Str, "bindc_name" = C::Str), kinds(results = [K::Integer]))]
pub struct TargetAllocMemOp<'a> {
    #[slot(device_ty)]
    pub device: ValueId,
    #[slot(typeparams_ty)]
    pub typeparams: Vec<ValueId>,
    #[slot(shape_ty)]
    pub shape: Vec<ValueId>,
    pub in_type: Attribute<'a>,
    pub uniq_name: Option<Attribute<'a>>,
    pub bindc_name: Option<Attribute<'a>>,
    pub device_ty: Type<'a>,
    pub typeparams_ty: Vec<Type<'a>>,
    pub shape_ty: Vec<Type<'a>>,
    #[dtype(is = i64)]
    pub result: Type<'a>,
}
