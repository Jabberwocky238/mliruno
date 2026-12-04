#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `llvm.insertelement`: Insert an element into an LLVM vector.
#[mlir::op(
    "llvm.insertelement",
    format = "$value `,` $vector `[` $position `:` type($position) `]` attr-dict `:` type($vector)",
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    kinds(
        operands = [
            K::Vector,
            K::Any,
            K::Integer
        ],
        results = [K::Vector]
    ),
    types("position" = Tp::Int(
        None,
        Some(Sign::Signless)
    )),
    matches(
        "argument type matches vector element type" = With(
            "vector",
            "value",
            Xf::Elem
        ),
        "all of {res, vector} have same type" = Same(
            What::Type,
            &[
                "res",
                "vector"
            ]
        )
    )
)]
pub struct InsertElementOp<'a> {
    #[slot(res)]
    pub vector: ValueId,
    #[slot(value_ty)]
    pub value: ValueId,
    #[slot(position_ty)]
    pub position: ValueId,
    #[dtype(el = res)]
    pub value_ty: Type<'a>,
    pub position_ty: Type<'a>,
    pub res: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept insertelement_accept_0 {
            input: r#"func.func @transfer_write_scalable(%arg0: memref<?xf32, strided<[?], offset: ?>>, %arg1: f32) {
  %0 = llvm.mlir.constant(0 : i32) : i32
  %c0 = arith.constant 0 : index
  %dim = memref.dim %arg0, %c0 : memref<?xf32, strided<[?], offset: ?>>
  %1 = llvm.intr.stepvector : vector<[16]xi32>
  %2 = arith.index_cast %dim : index to i32
  %3 = llvm.mlir.undef : vector<[16]xi32>
  %4 = llvm.insertelement %2, %3[%0 : i32] : vector<[16]xi32>
  %5 = llvm.shufflevector %4, %3 [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0] : vector<[16]xi32>
  %6 = arith.cmpi slt, %1, %5 : vector<[16]xi32>
  %7 = llvm.mlir.undef : vector<[16]xf32>
  %8 = llvm.insertelement %arg1, %7[%0 : i32] : vector<[16]xf32>
  %9 = llvm.shufflevector %8, %7 [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0] : vector<[16]xf32>
  vector.transfer_write %9, %arg0[%c0], %6 {in_bounds = [true]} : vector<[16]xf32>, memref<?xf32, strided<[?], offset: ?>>
  return
}
"#,
            custom: r#"module {
  func.func @transfer_write_scalable(%arg0: memref<?xf32, strided<[?], offset: ?>>, %arg1: f32) {
    %0 = llvm.mlir.constant(0 : i32) : i32
    %c0 = arith.constant 0 : index
    %dim = memref.dim %arg0, %c0 : memref<?xf32, strided<[?], offset: ?>>
    %1 = llvm.intr.stepvector : vector<[16]xi32>
    %2 = arith.index_cast %dim : index to i32
    %3 = llvm.mlir.undef : vector<[16]xi32>
    %4 = llvm.insertelement %2, %3[%0 : i32] : vector<[16]xi32>
    %5 = llvm.shufflevector %4, %3 [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0] : vector<[16]xi32> 
    %6 = arith.cmpi slt, %1, %5 : vector<[16]xi32>
    %7 = llvm.mlir.undef : vector<[16]xf32>
    %8 = llvm.insertelement %arg1, %7[%0 : i32] : vector<[16]xf32>
    %9 = llvm.shufflevector %8, %7 [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0] : vector<[16]xf32> 
    vector.transfer_write %9, %arg0[%c0], %6 {in_bounds = [true]} : vector<[16]xf32>, memref<?xf32, strided<[?], offset: ?>>
    return
  }
}

"#,
            generic: r#"#map = affine_map<(d0) -> (d0)>
"builtin.module"() ({
  "func.func"() <{function_type = (memref<?xf32, strided<[?], offset: ?>>, f32) -> (), sym_name = "transfer_write_scalable"}> ({
  ^bb0(%arg0: memref<?xf32, strided<[?], offset: ?>>, %arg1: f32):
    %0 = "llvm.mlir.constant"() <{value = 0 : i32}> : () -> i32
    %1 = "arith.constant"() <{value = 0 : index}> : () -> index
    %2 = "memref.dim"(%arg0, %1) : (memref<?xf32, strided<[?], offset: ?>>, index) -> index
    %3 = "llvm.intr.stepvector"() : () -> vector<[16]xi32>
    %4 = "arith.index_cast"(%2) : (index) -> i32
    %5 = "llvm.mlir.undef"() : () -> vector<[16]xi32>
    %6 = "llvm.insertelement"(%5, %4, %0) : (vector<[16]xi32>, i32, i32) -> vector<[16]xi32>
    %7 = "llvm.shufflevector"(%6, %5) <{mask = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0>}> : (vector<[16]xi32>, vector<[16]xi32>) -> vector<[16]xi32>
    %8 = "arith.cmpi"(%3, %7) <{predicate = 2 : i64}> : (vector<[16]xi32>, vector<[16]xi32>) -> vector<[16]xi1>
    %9 = "llvm.mlir.undef"() : () -> vector<[16]xf32>
    %10 = "llvm.insertelement"(%9, %arg1, %0) : (vector<[16]xf32>, f32, i32) -> vector<[16]xf32>
    %11 = "llvm.shufflevector"(%10, %9) <{mask = array<i32: 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0>}> : (vector<[16]xf32>, vector<[16]xf32>) -> vector<[16]xf32>
    "vector.transfer_write"(%11, %arg0, %1, %8) <{in_bounds = [true], operandSegmentSizes = array<i32: 1, 1, 1, 1>, permutation_map = #map}> : (vector<[16]xf32>, memref<?xf32, strided<[?], offset: ?>>, index, vector<[16]xi1>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
