#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `memref.reshape`: memref reshape operation
///
/// The `reshape` operation converts a memref from one type to an
/// equivalent type with a provided shape. The data is never copied or
/// modified. The source and destination types are compatible if both have the
/// same element type, same number of elements, address space and identity
/// layout map. The following combinations are possible:
///
/// a. Source type is ranked or unranked. Shape argument has static size.
/// Result type is ranked.
///
/// ```mlir
/// // Reshape statically-shaped memref.
/// %dst = memref.reshape %src(%shape)
///          : (memref<4x1xf32>, memref<1xi32>) -> memref<4xf32>
/// %dst0 = memref.reshape %src(%shape0)
///          : (memref<4x1xf32>, memref<2xi32>) -> memref<2x2xf32>
/// // Flatten unranked memref.
/// %dst = memref.reshape %src(%shape)
///          : (memref<*xf32>, memref<1xi32>) -> memref<?xf32>
/// ```
///
/// b. Source type is ranked or unranked. Shape argument has dynamic size.
/// Result type is unranked.
///
/// ```mlir
/// // Reshape dynamically-shaped 1D memref.
/// %dst = memref.reshape %src(%shape)
///          : (memref<?xf32>, memref<?xi32>) -> memref<*xf32>
/// // Reshape unranked memref.
/// %dst = memref.reshape %src(%shape)
///          : (memref<*xf32>, memref<?xi32>) -> memref<*xf32>
/// ```
#[mlir::op(
    "memref.reshape",
    asm_name = "reshape",
    format = "$source `(` $shape `)` attr-dict `:` functional-type($source $shape, $result)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(read(operand = 1)),
    kinds(
        operands = [
            K::MemRef,
            K::MemRef
        ],
        results = [K::MemRef]
    ),
    types(
        "source" = Tp::And(&[
            Tp::BaseMemRef,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "shape" = Tp::And(&[
            Tp::MemRef,
            Tp::Elem(&Tp::Or(&[
                Tp::Int(
                    None,
                    Some(Sign::Signless)
                ),
                Tp::Index
            ])),
            Tp::HasRank,
            Tp::Rank(
                Cmp::Eq,
                1
            )
        ]),
        "result" = Tp::And(&[
            Tp::BaseMemRef,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ])
    )
)]
pub struct ReshapeOp<'a> {
    #[slot(source_ty)]
    pub source: ValueId,
    #[slot(shape_ty)]
    pub shape: ValueId,
    pub source_ty: Type<'a>,
    pub shape_ty: Type<'a>,
    pub result: Type<'a>,
}


impl<'a> crate::ViewLikeOpInterface<'a> for ReshapeOp<'a> {
    // the source is operand 0, the view result 0
    fn get_view_source<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> crate::ValueId {
        ssa.operand(op, 0)
    }

    fn get_view_dest<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> crate::ValueId {
        ssa.result(op, 0)
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept reshape_accept_0 {
            input: r#"func.func @memref_reshape(%input : memref<2x3xf32>, %shape : memref<?xindex>) {
  %output = memref.reshape %input(%shape)
                : (memref<2x3xf32>, memref<?xindex>) -> memref<*xf32>
  return
}
"#,
            custom: r#"module {
  func.func @memref_reshape(%arg0: memref<2x3xf32>, %arg1: memref<?xindex>) {
    %reshape = memref.reshape %arg0(%arg1) : (memref<2x3xf32>, memref<?xindex>) -> memref<*xf32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<2x3xf32>, memref<?xindex>) -> (), sym_name = "memref_reshape"}> ({
  ^bb0(%arg0: memref<2x3xf32>, %arg1: memref<?xindex>):
    %0 = "memref.reshape"(%arg0, %arg1) : (memref<2x3xf32>, memref<?xindex>) -> memref<*xf32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept reshape_accept_1 {
            input: r#"func.func @memref.reshape.dynamic.dim(%arg: memref<?x?x?xf32>, %shape: memref<4xi64>) -> memref<?x?x12x32xf32> {






  %0 = memref.reshape %arg(%shape) : (memref<?x?x?xf32>, memref<4xi64>) -> memref<?x?x12x32xf32>

  return %0 : memref<?x?x12x32xf32>
}
"#,
            custom: r#"module {
  func.func @memref.reshape.dynamic.dim(%arg0: memref<?x?x?xf32>, %arg1: memref<4xi64>) -> memref<?x?x12x32xf32> {
    %reshape = memref.reshape %arg0(%arg1) : (memref<?x?x?xf32>, memref<4xi64>) -> memref<?x?x12x32xf32>
    return %reshape : memref<?x?x12x32xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<?x?x?xf32>, memref<4xi64>) -> memref<?x?x12x32xf32>, sym_name = "memref.reshape.dynamic.dim"}> ({
  ^bb0(%arg0: memref<?x?x?xf32>, %arg1: memref<4xi64>):
    %0 = "memref.reshape"(%arg0, %arg1) : (memref<?x?x?xf32>, memref<4xi64>) -> memref<?x?x12x32xf32>
    "func.return"(%0) : (memref<?x?x12x32xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept reshape_accept_2 {
            input: r#"func.func @memref_reshape(%input: memref<*xf32>,
                     %shape: memref<3xi32>) -> memref<?x?x8xf32> {
  %result = memref.reshape %input(%shape)
               : (memref<*xf32>, memref<3xi32>) -> memref<?x?x8xf32>
  return %result : memref<?x?x8xf32>
}
"#,
            custom: r#"module {
  func.func @memref_reshape(%arg0: memref<*xf32>, %arg1: memref<3xi32>) -> memref<?x?x8xf32> {
    %reshape = memref.reshape %arg0(%arg1) : (memref<*xf32>, memref<3xi32>) -> memref<?x?x8xf32>
    return %reshape : memref<?x?x8xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<*xf32>, memref<3xi32>) -> memref<?x?x8xf32>, sym_name = "memref_reshape"}> ({
  ^bb0(%arg0: memref<*xf32>, %arg1: memref<3xi32>):
    %0 = "memref.reshape"(%arg0, %arg1) : (memref<*xf32>, memref<3xi32>) -> memref<?x?x8xf32>
    "func.return"(%0) : (memref<?x?x8xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
