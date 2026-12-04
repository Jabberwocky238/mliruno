#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `sparse_tensor.assemble`: Returns a sparse tensor assembled from the given levels and values
///
/// Assembles the per-level position and coordinate arrays together with
/// the values arrays into a sparse tensor. The order and types of the
/// provided levels must be consistent with the actual storage layout of
/// the returned sparse tensor described below.
///
/// - `levels: [tensor<? x iType>, ...]`
///   supplies the sparse tensor position and coordinate arrays
///   of the sparse tensor for the corresponding level as specifed by
///   `sparse_tensor::StorageLayout`.
/// - `values : tensor<? x V>`
///   supplies the values array for the stored elements in the sparse tensor.
///
/// This operation can be used to assemble a sparse tensor from an
/// external source; e.g., by passing numpy arrays from Python. It
/// is the user's responsibility to provide input that can be correctly
/// interpreted by the sparsifier, which does not perform any sanity
/// test to verify data integrity.
///
/// Example:
///
/// ```mlir
/// %pos    = arith.constant dense<[0, 3]>                : tensor<2xindex>
/// %index  = arith.constant dense<[[0,0], [1,2], [1,3]]> : tensor<3x2xindex>
/// %values = arith.constant dense<[ 1.1,   2.2,   3.3 ]> : tensor<3xf64>
/// %s = sparse_tensor.assemble (%pos, %index), %values
///    : (tensor<2xindex>, tensor<3x2xindex>), tensor<3xf64> to tensor<3x4xf64, #COO>
/// // yields COO format |1.1, 0.0, 0.0, 0.0|
/// //     of 3x4 matrix |0.0, 0.0, 2.2, 3.3|
/// //                   |0.0, 0.0, 0.0, 0.0|
/// ```
#[mlir::op(
    "sparse_tensor.assemble",
    format = "` ` `(` $levels `)` `,` $values attr-dict `:` `(` type($levels) `)` `,` type($values) `to` type($result)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    kinds(results = [K::Tensor]),
    types(
        "levels" = Tp::And(&[
            Tp::RankedTensor,
            Tp::Elem(&Tp::Or(&[
                Tp::Int(
                    None,
                    Some(Sign::Signless)
                ),
                Tp::Index
            ]))
        ]),
        "values" = Tp::And(&[
            Tp::RankedTensor,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "result" = Tp::And(&[
            Tp::RankedTensor,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ])
    )
)]
pub struct AssembleOp<'a> {
    #[slot(levels_ty)]
    pub levels: Vec<ValueId>,
    #[slot(values_ty)]
    pub values: ValueId,
    pub levels_ty: Vec<Type<'a>>,
    pub values_ty: Type<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept assemble_accept_0 {
            input: r#"#SparseVector = #sparse_tensor.encoding<{map = (d0) -> (d0 : compressed), posWidth=32, crdWidth=32}>

func.func @sparse_pack(%pos: tensor<2xi32>, %index: tensor<6x1xi32>, %data: tensor<6xf64>)
                            -> tensor<100xf64, #SparseVector> {
  %0 = sparse_tensor.assemble (%pos, %index), %data: (tensor<2xi32>, tensor<6x1xi32>), tensor<6xf64>
                                             to tensor<100xf64, #SparseVector>
  return %0 : tensor<100xf64, #SparseVector>
}
"#,
            custom: r#"#sparse = #sparse_tensor.encoding<{ map = (d0) -> (d0 : compressed), posWidth = 32, crdWidth = 32 }>
module {
  func.func @sparse_pack(%arg0: tensor<2xi32>, %arg1: tensor<6x1xi32>, %arg2: tensor<6xf64>) -> tensor<100xf64, #sparse> {
    %0 = sparse_tensor.assemble (%arg0, %arg1), %arg2 : (tensor<2xi32>, tensor<6x1xi32>), tensor<6xf64> to tensor<100xf64, #sparse>
    return %0 : tensor<100xf64, #sparse>
  }
}

"#,
            generic: r#"#sparse = #sparse_tensor.encoding<{ map = (d0) -> (d0 : compressed), posWidth = 32, crdWidth = 32 }>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<2xi32>, tensor<6x1xi32>, tensor<6xf64>) -> tensor<100xf64, #sparse>, sym_name = "sparse_pack"}> ({
  ^bb0(%arg0: tensor<2xi32>, %arg1: tensor<6x1xi32>, %arg2: tensor<6xf64>):
    %0 = "sparse_tensor.assemble"(%arg0, %arg1, %arg2) : (tensor<2xi32>, tensor<6x1xi32>, tensor<6xf64>) -> tensor<100xf64, #sparse>
    "func.return"(%0) : (tensor<100xf64, #sparse>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept assemble_accept_1 {
            input: r#"#BatchedCSR = #sparse_tensor.encoding<{
  map = (d0, d1, d2) -> (d0 : batch, d1 : dense, d2 : compressed)
}>

module {

  func.func @main() {

    %pos = arith.constant dense<
      [[ 0, 8, 16, 24, 32],
       [ 0, 8, 16, 24, 32]]
    > : tensor<2x5xindex>

    %crd = arith.constant dense<
      [[0, 1, 2, 3, 4, 5, 6, 7, 0, 1, 2, 3, 4, 5, 6, 7, 0, 1, 2, 3, 4, 5, 6, 7, 0, 1, 2, 3, 4, 5, 6, 7],
       [0, 1, 2, 3, 4, 5, 6, 7, 0, 1, 2, 3, 4, 5, 6, 7, 0, 1, 2, 3, 4, 5, 6, 7, 0, 1, 2, 3, 4, 5, 6, 7]]
    > : tensor<2x32xindex>

    %val = arith.constant dense<
      [[ 1.,  2.,  3.,  4.,  5.,  6.,  7.,  8.,  9., 10., 11.,
        12., 13., 14., 15., 16., 17., 18., 19., 20., 21., 22.,
        23., 24., 25., 26., 27., 28., 29., 30., 31., 32.],
       [33., 34., 35., 36., 37., 38., 39., 40., 41., 42., 43.,
        44., 45., 46., 47., 48., 49., 50., 51., 52., 53., 54.,
        55., 56., 57., 58., 59., 60., 61., 62., 63., 64.]]
    > : tensor<2x32xf64>

    %X = sparse_tensor.assemble (%pos, %crd), %val
      : (tensor<2x5xindex>, tensor<2x32xindex>), tensor<2x32xf64> to tensor<2x4x8xf64, #BatchedCSR>

    sparse_tensor.print %X : tensor<2x4x8xf64, #BatchedCSR>

    return
  }
}
"#,
            custom: r#"#sparse = #sparse_tensor.encoding<{ map = (d0, d1, d2) -> (d0 : batch, d1 : dense, d2 : compressed) }>
module {
  func.func @main() {
    %cst = arith.constant dense<[[0, 8, 16, 24, 32], [0, 8, 16, 24, 32]]> : tensor<2x5xindex>
    %cst_0 = arith.constant dense<[[0, 1, 2, 3, 4, 5, 6, 7, 0, 1, 2, 3, 4, 5, 6, 7, 0, 1, 2, 3, 4, 5, 6, 7, 0, 1, 2, 3, 4, 5, 6, 7], [0, 1, 2, 3, 4, 5, 6, 7, 0, 1, 2, 3, 4, 5, 6, 7, 0, 1, 2, 3, 4, 5, 6, 7, 0, 1, 2, 3, 4, 5, 6, 7]]> : tensor<2x32xindex>
    %cst_1 = arith.constant dense<[[1.000000e+00, 2.000000e+00, 3.000000e+00, 4.000000e+00, 5.000000e+00, 6.000000e+00, 7.000000e+00, 8.000000e+00, 9.000000e+00, 1.000000e+01, 1.100000e+01, 1.200000e+01, 1.300000e+01, 1.400000e+01, 1.500000e+01, 1.600000e+01, 1.700000e+01, 1.800000e+01, 1.900000e+01, 2.000000e+01, 2.100000e+01, 2.200000e+01, 2.300000e+01, 2.400000e+01, 2.500000e+01, 2.600000e+01, 2.700000e+01, 2.800000e+01, 2.900000e+01, 3.000000e+01, 3.100000e+01, 3.200000e+01], [3.300000e+01, 3.400000e+01, 3.500000e+01, 3.600000e+01, 3.700000e+01, 3.800000e+01, 3.900000e+01, 4.000000e+01, 4.100000e+01, 4.200000e+01, 4.300000e+01, 4.400000e+01, 4.500000e+01, 4.600000e+01, 4.700000e+01, 4.800000e+01, 4.900000e+01, 5.000000e+01, 5.100000e+01, 5.200000e+01, 5.300000e+01, 5.400000e+01, 5.500000e+01, 5.600000e+01, 5.700000e+01, 5.800000e+01, 5.900000e+01, 6.000000e+01, 6.100000e+01, 6.200000e+01, 6.300000e+01, 6.400000e+01]]> : tensor<2x32xf64>
    %0 = sparse_tensor.assemble (%cst, %cst_0), %cst_1 : (tensor<2x5xindex>, tensor<2x32xindex>), tensor<2x32xf64> to tensor<2x4x8xf64, #sparse>
    sparse_tensor.print %0 : tensor<2x4x8xf64, #sparse>
    return
  }
}

"#,
            generic: r#"#sparse = #sparse_tensor.encoding<{ map = (d0, d1, d2) -> (d0 : batch, d1 : dense, d2 : compressed) }>
"builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "main"}> ({
    %0 = "arith.constant"() <{value = dense<[[0, 8, 16, 24, 32], [0, 8, 16, 24, 32]]> : tensor<2x5xindex>}> : () -> tensor<2x5xindex>
    %1 = "arith.constant"() <{value = dense<[[0, 1, 2, 3, 4, 5, 6, 7, 0, 1, 2, 3, 4, 5, 6, 7, 0, 1, 2, 3, 4, 5, 6, 7, 0, 1, 2, 3, 4, 5, 6, 7], [0, 1, 2, 3, 4, 5, 6, 7, 0, 1, 2, 3, 4, 5, 6, 7, 0, 1, 2, 3, 4, 5, 6, 7, 0, 1, 2, 3, 4, 5, 6, 7]]> : tensor<2x32xindex>}> : () -> tensor<2x32xindex>
    %2 = "arith.constant"() <{value = dense<[[1.000000e+00, 2.000000e+00, 3.000000e+00, 4.000000e+00, 5.000000e+00, 6.000000e+00, 7.000000e+00, 8.000000e+00, 9.000000e+00, 1.000000e+01, 1.100000e+01, 1.200000e+01, 1.300000e+01, 1.400000e+01, 1.500000e+01, 1.600000e+01, 1.700000e+01, 1.800000e+01, 1.900000e+01, 2.000000e+01, 2.100000e+01, 2.200000e+01, 2.300000e+01, 2.400000e+01, 2.500000e+01, 2.600000e+01, 2.700000e+01, 2.800000e+01, 2.900000e+01, 3.000000e+01, 3.100000e+01, 3.200000e+01], [3.300000e+01, 3.400000e+01, 3.500000e+01, 3.600000e+01, 3.700000e+01, 3.800000e+01, 3.900000e+01, 4.000000e+01, 4.100000e+01, 4.200000e+01, 4.300000e+01, 4.400000e+01, 4.500000e+01, 4.600000e+01, 4.700000e+01, 4.800000e+01, 4.900000e+01, 5.000000e+01, 5.100000e+01, 5.200000e+01, 5.300000e+01, 5.400000e+01, 5.500000e+01, 5.600000e+01, 5.700000e+01, 5.800000e+01, 5.900000e+01, 6.000000e+01, 6.100000e+01, 6.200000e+01, 6.300000e+01, 6.400000e+01]]> : tensor<2x32xf64>}> : () -> tensor<2x32xf64>
    %3 = "sparse_tensor.assemble"(%0, %1, %2) : (tensor<2x5xindex>, tensor<2x32xindex>, tensor<2x32xf64>) -> tensor<2x4x8xf64, #sparse>
    "sparse_tensor.print"(%3) : (tensor<2x4x8xf64, #sparse>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept assemble_accept_2 {
            input: r#"#BSR = #sparse_tensor.encoding<{
   map = ( i, j ) ->
      ( i floordiv 2 : dense,
        j floordiv 2 : compressed,
        i mod 2      : dense,
        j mod 2      : dense
      )
}>

func.func @sparse_assemble_reinterpret_map(%val : tensor<?xf64>, %pos:tensor<?xindex>, %crd:tensor<?xindex>) -> tensor<2x4xf64, #BSR> {
  %0 = sparse_tensor.assemble (%pos, %crd), %val
     : (tensor<?xindex>, tensor<?xindex>), tensor<?xf64> to tensor<2x4xf64, #BSR>
  return %0 : tensor<2x4xf64, #BSR>
}

func.func @sparse_disassemble_reinterpret_map(%sp : tensor<2x4xf64, #BSR>,
                                              %od : tensor<?xf64>,
                                              %op : tensor<?xindex>,
                                              %oi : tensor<?xindex>)
                                            -> (tensor<?xf64>, tensor<?xindex>, tensor<?xindex>) {
  %rp, %ri, %rd, %dl, %pl, %il = sparse_tensor.disassemble %sp : tensor<2x4xf64, #BSR>
                                 out_lvls(%op, %oi : tensor<?xindex>, tensor<?xindex>)
                                 out_vals(%od : tensor<?xf64>)
                                 -> (tensor<?xindex>, tensor<?xindex>), tensor<?xf64>, (index, index), index
  return %rd, %rp, %ri : tensor<?xf64>, tensor<?xindex>, tensor<?xindex>
}
"#,
            custom: r#"#sparse = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 floordiv 2 : dense, d1 floordiv 2 : compressed, d0 mod 2 : dense, d1 mod 2 : dense) }>
module {
  func.func @sparse_assemble_reinterpret_map(%arg0: tensor<?xf64>, %arg1: tensor<?xindex>, %arg2: tensor<?xindex>) -> tensor<2x4xf64, #sparse> {
    %0 = sparse_tensor.assemble (%arg1, %arg2), %arg0 : (tensor<?xindex>, tensor<?xindex>), tensor<?xf64> to tensor<2x4xf64, #sparse>
    return %0 : tensor<2x4xf64, #sparse>
  }
  func.func @sparse_disassemble_reinterpret_map(%arg0: tensor<2x4xf64, #sparse>, %arg1: tensor<?xf64>, %arg2: tensor<?xindex>, %arg3: tensor<?xindex>) -> (tensor<?xf64>, tensor<?xindex>, tensor<?xindex>) {
    %ret_levels:2, %ret_values, %lvl_lens:2, %val_len = sparse_tensor.disassemble %arg0 : tensor<2x4xf64, #sparse> out_lvls(%arg2, %arg3 : tensor<?xindex>, tensor<?xindex>) out_vals(%arg1 : tensor<?xf64>) -> (tensor<?xindex>, tensor<?xindex>), tensor<?xf64>, (index, index), index
    return %ret_values, %ret_levels#0, %ret_levels#1 : tensor<?xf64>, tensor<?xindex>, tensor<?xindex>
  }
}

"#,
            generic: r#"#sparse = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 floordiv 2 : dense, d1 floordiv 2 : compressed, d0 mod 2 : dense, d1 mod 2 : dense) }>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<?xf64>, tensor<?xindex>, tensor<?xindex>) -> tensor<2x4xf64, #sparse>, sym_name = "sparse_assemble_reinterpret_map"}> ({
  ^bb0(%arg4: tensor<?xf64>, %arg5: tensor<?xindex>, %arg6: tensor<?xindex>):
    %1 = "sparse_tensor.assemble"(%arg5, %arg6, %arg4) : (tensor<?xindex>, tensor<?xindex>, tensor<?xf64>) -> tensor<2x4xf64, #sparse>
    "func.return"(%1) : (tensor<2x4xf64, #sparse>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<2x4xf64, #sparse>, tensor<?xf64>, tensor<?xindex>, tensor<?xindex>) -> (tensor<?xf64>, tensor<?xindex>, tensor<?xindex>), sym_name = "sparse_disassemble_reinterpret_map"}> ({
  ^bb0(%arg0: tensor<2x4xf64, #sparse>, %arg1: tensor<?xf64>, %arg2: tensor<?xindex>, %arg3: tensor<?xindex>):
    %0:6 = "sparse_tensor.disassemble"(%arg0, %arg2, %arg3, %arg1) : (tensor<2x4xf64, #sparse>, tensor<?xindex>, tensor<?xindex>, tensor<?xf64>) -> (tensor<?xindex>, tensor<?xindex>, tensor<?xf64>, index, index, index)
    "func.return"(%0#2, %0#0, %0#1) : (tensor<?xf64>, tensor<?xindex>, tensor<?xindex>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify assemble_cover_0 {
            input: r#"#sparse = #sparse_tensor.encoding<{ map = (d0) -> (d0 : compressed), posWidth = 32, crdWidth = 32 }>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<2xi32>, tensor<6x1xi32>, tensor<6xf64>) -> tensor<100xf64, #sparse>, sym_name = "sparse_pack"}> ({
  ^bb0(%arg0: tensor<2xi32>, %arg1: tensor<6x1xi32>, %arg2: tensor<6xf64>):
    %0 = "sparse_tensor.assemble"(%arg2) : (tensor<6xf64>) -> tensor<100xf64, #sparse>
    "func.return"(%0) : (tensor<100xf64, #sparse>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"inconsistent number of fields between input/output"#,
        }
    }
}
