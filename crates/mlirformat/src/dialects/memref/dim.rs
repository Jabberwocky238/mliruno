#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `memref.dim`: dimension index operation
///
/// The `dim` operation takes a memref and a dimension operand of type `index`.
/// It returns the size of the requested dimension of the given memref.
/// If the dimension index is out of bounds the behavior is undefined.
///
/// The specified memref type is that of the first operand.
///
/// Example:
///
/// ```mlir
/// // Always returns 4, can be constant folded:
/// %c0 = arith.constant 0 : index
/// %x = memref.dim %A, %c0 : memref<4 x ? x f32>
///
/// // Returns the dynamic dimension of %A.
/// %c1 = arith.constant 1 : index
/// %y = memref.dim %A, %c1 : memref<4 x ? x f32>
///
/// // Equivalent generic form:
/// %x = "memref.dim"(%A, %c0) : (memref<4 x ? x f32>, index) -> index
/// %y = "memref.dim"(%A, %c1) : (memref<4 x ? x f32>, index) -> index
/// ```
#[mlir::op(
    "memref.dim",
    asm_name = "dim",
    format = "attr-dict $source `,` $index `:` type($source)",
    results(result),
    traits(
        ConditionallySpeculatable,
        MemRefsNormalizable
    ),
    effects(),
    kinds(
        operands = [
            K::Any,
            K::Index
        ],
        results = [K::Index]
    ),
    types(
        "source" = Tp::Or(&[
            Tp::And(&[
                Tp::UnrankedMemRef,
                Tp::Elem(&Tp::Not(&Tp::Token))
            ]),
            Tp::And(&[
                Tp::MemRef,
                Tp::Elem(&Tp::Not(&Tp::Token)),
                Tp::HasRank,
                Tp::Rank(
                    Cmp::Ge,
                    1
                )
            ])
        ]),
        "index" = Tp::Index,
        "result" = Tp::Index
    )
)]
pub struct DimOp<'a> {
    #[slot(source_ty)]
    pub source: ValueId,
    #[slot(index_ty)]
    pub index: ValueId,
    pub source_ty: Type<'a>,
    #[dtype(is = index)]
    pub index_ty: Type<'a>,
    #[dtype(is = index)]
    pub result: Type<'a>,
}


impl<'a> crate::ConditionallySpeculatable<'a> for DimOp<'a> {
    /// `DimOp::getSpeculatability` (MemRefOps.cpp): a constant index within the rank of a ranked memref
    fn get_speculatability<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> crate::Speculatability {
        crate::interfaces::dim_speculatability(ssa, DimOp::source(ssa, op), DimOp::index(ssa, op), mlircontext::ShapedKind::MemRef)
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept dim_accept_0 {
            input: r#"func.func @dim_const(%m: memref<3x5xi32>) -> index {
  %c0 = arith.constant 0 : index
  %0 = memref.dim %m, %c0 : memref<3x5xi32>
  return %0 : index
}
"#,
            custom: r#"module {
  func.func @dim_const(%arg0: memref<3x5xi32>) -> index {
    %c0 = arith.constant 0 : index
    %dim = memref.dim %arg0, %c0 : memref<3x5xi32>
    return %dim : index
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<3x5xi32>) -> index, sym_name = "dim_const"}> ({
  ^bb0(%arg0: memref<3x5xi32>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "memref.dim"(%arg0, %0) : (memref<3x5xi32>, index) -> index
    "func.return"(%1) : (index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept dim_accept_1 {
            input: r#"func.func @main() {
  %c4 = arith.constant 4 : index
  %alloca = memref.alloca() : memref<1xf32>

  %dim = memref.dim %alloca, %c4 : memref<1xf32>

  return
}
"#,
            custom: r#"module {
  func.func @main() {
    %c4 = arith.constant 4 : index
    %alloca = memref.alloca() : memref<1xf32>
    %dim = memref.dim %alloca, %c4 : memref<1xf32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "main"}> ({
    %0 = "arith.constant"() <{value = 4 : index}> : () -> index
    %1 = "memref.alloca"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<1xf32>
    %2 = "memref.dim"(%1, %0) : (memref<1xf32>, index) -> index
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept dim_accept_2 {
            input: r#"func.func @negative_memref_dim(%arg: memref<?xi8>) -> index {
  %c-2 = arith.constant -2 : index
  %1 = memref.dim %arg, %c-2 : memref<?xi8>
  return %1 : index
}
"#,
            custom: r#"module {
  func.func @negative_memref_dim(%arg0: memref<?xi8>) -> index {
    %c-2 = arith.constant -2 : index
    %dim = memref.dim %arg0, %c-2 : memref<?xi8>
    return %dim : index
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<?xi8>) -> index, sym_name = "negative_memref_dim"}> ({
  ^bb0(%arg0: memref<?xi8>):
    %0 = "arith.constant"() <{value = -2 : index}> : () -> index
    %1 = "memref.dim"(%arg0, %0) : (memref<?xi8>, index) -> index
    "func.return"(%1) : (index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
