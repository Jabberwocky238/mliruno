#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tosa.tile`: Tile operator.
///
/// Replicates input1 multiples times along each dimension.
#[mlir::op(
    "tosa.tile",
    format = "$input1 `,` $multiples attr-dict `:` functional-type($input1 $multiples, $output)",
    results(output),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        TosaOp,
        TosaResolvableShapeOperands
    ),
    effects(),
    kinds(
        operands = [
            K::Tensor,
            K::Any
        ],
        results = [K::Tensor]
    ),
    types(
        "input1" = Tp::Or(&[
            Tp::UnrankedTensor,
            Tp::And(&[
                Tp::RankedTensor,
                Tp::DimsNonZero,
                Tp::Rank(
                    Cmp::Ge,
                    1
                )
            ])
        ]),
        "multiples" = Tp::Dialect("tosa.shape"),
        "output" = Tp::Or(&[
            Tp::UnrankedTensor,
            Tp::And(&[
                Tp::RankedTensor,
                Tp::DimsNonZero,
                Tp::Rank(
                    Cmp::Ge,
                    1
                )
            ])
        ])
    )
)]
pub struct TileOp<'a> {
    #[slot(input1_ty)]
    pub input1: ValueId,
    #[slot(multiples_ty)]
    pub multiples: ValueId,
    pub input1_ty: Type<'a>,
    #[dtype(strip = "tosa.shape")]
    pub multiples_ty: Type<'a>,
    pub output: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept tile_accept_0 {
            input: r#"func.func @tile_fold(%arg0: tensor<3x4xf32>) -> tensor<3x4xf32> {
  %cst = tosa.const_shape { values = dense<1> : tensor<2xindex> } : () -> !tosa.shape<2>
  %0 = tosa.tile %arg0, %cst: (tensor<3x4xf32>, !tosa.shape<2>) -> tensor<3x4xf32>
  return %0 : tensor<3x4xf32>
}
"#,
            custom: r#"module {
  func.func @tile_fold(%arg0: tensor<3x4xf32>) -> tensor<3x4xf32> {
    %0 = tosa.const_shape  {values = dense<1> : tensor<2xindex>} : () -> !tosa.shape<2>
    %1 = tosa.tile %arg0, %0 : (tensor<3x4xf32>, !tosa.shape<2>) -> tensor<3x4xf32>
    return %1 : tensor<3x4xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<3x4xf32>) -> tensor<3x4xf32>, sym_name = "tile_fold"}> ({
  ^bb0(%arg0: tensor<3x4xf32>):
    %0 = "tosa.const_shape"() <{values = dense<1> : tensor<2xindex>}> : () -> !tosa.shape<2>
    %1 = "tosa.tile"(%arg0, %0) : (tensor<3x4xf32>, !tosa.shape<2>) -> tensor<3x4xf32>
    "func.return"(%1) : (tensor<3x4xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept tile_accept_1 {
            input: r#"func.func @tile_nofold(%arg0: tensor<3x4xf32>) -> tensor<3x8xf32> {
  %cst = tosa.const_shape { values = dense<[1, 2]> : tensor<2xindex> } : () -> !tosa.shape<2>
  %0 = tosa.tile %arg0, %cst: (tensor<3x4xf32>, !tosa.shape<2>) -> tensor<3x8xf32>
  return %0 : tensor<3x8xf32>
}
"#,
            custom: r#"module {
  func.func @tile_nofold(%arg0: tensor<3x4xf32>) -> tensor<3x8xf32> {
    %0 = tosa.const_shape  {values = dense<[1, 2]> : tensor<2xindex>} : () -> !tosa.shape<2>
    %1 = tosa.tile %arg0, %0 : (tensor<3x4xf32>, !tosa.shape<2>) -> tensor<3x8xf32>
    return %1 : tensor<3x8xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<3x4xf32>) -> tensor<3x8xf32>, sym_name = "tile_nofold"}> ({
  ^bb0(%arg0: tensor<3x4xf32>):
    %0 = "tosa.const_shape"() <{values = dense<[1, 2]> : tensor<2xindex>}> : () -> !tosa.shape<2>
    %1 = "tosa.tile"(%arg0, %0) : (tensor<3x4xf32>, !tosa.shape<2>) -> tensor<3x8xf32>
    "func.return"(%1) : (tensor<3x8xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept tile_accept_2 {
            input: r#"func.func @test_no_fold_shape_expression(%arg0: tensor<1x?x3xf32>, %arg1: tensor<?xf32>) -> tensor<?xf32> {
  %0 = tosa.dim %arg0 {axis = 1: i32} : (tensor<1x?x3xf32>) -> !tosa.shape<1>
  %1 = tosa.tile %arg1, %0 : (tensor<?xf32>, !tosa.shape<1>) -> tensor<?xf32>
  return %1 : tensor<?xf32>
}
"#,
            custom: r#"module {
  func.func @test_no_fold_shape_expression(%arg0: tensor<1x?x3xf32>, %arg1: tensor<?xf32>) -> tensor<?xf32> {
    %0 = tosa.dim %arg0 {axis = 1 : i32} : (tensor<1x?x3xf32>) -> !tosa.shape<1>
    %1 = tosa.tile %arg1, %0 : (tensor<?xf32>, !tosa.shape<1>) -> tensor<?xf32>
    return %1 : tensor<?xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<1x?x3xf32>, tensor<?xf32>) -> tensor<?xf32>, sym_name = "test_no_fold_shape_expression"}> ({
  ^bb0(%arg0: tensor<1x?x3xf32>, %arg1: tensor<?xf32>):
    %0 = "tosa.dim"(%arg0) <{axis = 1 : i32}> : (tensor<1x?x3xf32>) -> !tosa.shape<1>
    %1 = "tosa.tile"(%arg1, %0) : (tensor<?xf32>, !tosa.shape<1>) -> tensor<?xf32>
    "func.return"(%1) : (tensor<?xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
