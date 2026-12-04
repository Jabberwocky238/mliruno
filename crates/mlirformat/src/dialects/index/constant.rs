use super::*;
use alloc::format;
use alloc::vec;
use crate::{AsmNamed, Operation};

#[mlir::op(
    "index.constant",
    asm_names = names,
    format = "attr-dict $value",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        ConstantLike
    ),
    effects(),
    ods("value" = C::Index),
    kinds(results = [K::Index]),
    types("result" = Tp::Index)
)]
pub struct ConstantOp<'a> {
    #[attr(int = "index")]
    pub value: i64,
    #[dtype(is = index)]
    pub result: Type<'a>,
}

/// MLIR's `index::ConstantOp::getAsmResultNames`: `%idx<value>`
fn names<'a, O: crate::Registry<'a>>(op: &ConstantOp<'a>, ssa: &mlircontext::SSA<'a, O>, id: mlircontext::OpId) -> AsmNamed {
    vec![Some(format!("idx{}", crate::Op::prop(op, "value").as_ref().and_then(|v| crate::asm_int(v, 64)).unwrap_or_default()))]
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept constant_accept_0 {
            input: r#"func.func @test_materialize_failure() -> i64 {
  %const = index.constant 1234
  %u = index.castu %const : index to i64
  return %u: i64
}
"#,
            custom: r#"module {
  func.func @test_materialize_failure() -> i64 {
    %idx1234 = index.constant 1234
    %0 = index.castu %idx1234 : index to i64
    return %0 : i64
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> i64, sym_name = "test_materialize_failure"}> ({
    %0 = "index.constant"() <{value = 1234 : index}> : () -> index
    %1 = "index.castu"(%0) : (index) -> i64
    "func.return"(%1) : (i64) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept constant_accept_1 {
            input: r#"func.func @vec_non_scalar_type() {
  %idx0 = index.constant 0
  %alloc_82 = memref.alloc() : memref<1xi64>
  affine.for %arg0 = 0 to 78 {
    %dim_191 = memref.dim %alloc_82, %idx0 : memref<1xi64>
  }
  return
}
"#,
            custom: r#"module {
  func.func @vec_non_scalar_type() {
    %idx0 = index.constant 0
    %alloc = memref.alloc() : memref<1xi64>
    affine.for %arg0 = 0 to 78 {
      %dim = memref.dim %alloc, %idx0 : memref<1xi64>
    }
    return
  }
}

"#,
            generic: r#"#map = affine_map<() -> (0)>
#map1 = affine_map<() -> (78)>
"builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "vec_non_scalar_type"}> ({
    %0 = "index.constant"() <{value = 0 : index}> : () -> index
    %1 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<1xi64>
    "affine.for"() <{lowerBoundMap = #map, operandSegmentSizes = array<i32: 0, 0, 0>, step = 1 : index, upperBoundMap = #map1}> ({
    ^bb0(%arg0: index):
      %2 = "memref.dim"(%1, %0) : (memref<1xi64>, index) -> index
      "affine.yield"() : () -> ()
    }) : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept constant_accept_2 {
            input: r#"func.func private @ub_negative_alloc_size() -> memref<?x?x?xi1> {
  %idx1 = index.constant 1
  %c-2 = arith.constant -2 : index
  %c15 = arith.constant 15 : index
  %alloc = memref.alloc(%c15, %c-2, %idx1) : memref<?x?x?xi1>
  return %alloc : memref<?x?x?xi1>
}
"#,
            custom: r#"module {
  func.func private @ub_negative_alloc_size() -> memref<?x?x?xi1> {
    %idx1 = index.constant 1
    %c-2 = arith.constant -2 : index
    %c15 = arith.constant 15 : index
    %alloc = memref.alloc(%c15, %c-2, %idx1) : memref<?x?x?xi1>
    return %alloc : memref<?x?x?xi1>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> memref<?x?x?xi1>, sym_name = "ub_negative_alloc_size", sym_visibility = "private"}> ({
    %0 = "index.constant"() <{value = 1 : index}> : () -> index
    %1 = "arith.constant"() <{value = -2 : index}> : () -> index
    %2 = "arith.constant"() <{value = 15 : index}> : () -> index
    %3 = "memref.alloc"(%2, %1, %0) <{operandSegmentSizes = array<i32: 3, 0>}> : (index, index, index) -> memref<?x?x?xi1>
    "func.return"(%3) : (memref<?x?x?xi1>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
