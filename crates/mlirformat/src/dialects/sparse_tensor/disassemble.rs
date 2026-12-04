#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `sparse_tensor.disassemble`: Copies the levels and values of the given sparse tensor
///
/// The disassemble operation is the inverse of `sparse_tensor::assemble`.
/// It copies the per-level position and coordinate arrays together with
/// the values array of the given sparse tensor into the user-supplied buffers
/// along with the actual length of the memory used in each returned buffer.
///
/// This operation can be used for returning a disassembled MLIR sparse tensor;
/// e.g., copying the sparse tensor contents into pre-allocated numpy arrays
/// back to Python. It is the user's responsibility to allocate large enough
/// buffers of the appropriate types to hold the sparse tensor contents.
/// The sparsifier simply copies all fields of the sparse tensor into the
/// user-supplied buffers without any sanity test to verify data integrity.
///
/// Example:
///
/// ```mlir
/// // input COO format |1.1, 0.0, 0.0, 0.0|
/// //    of 3x4 matrix |0.0, 0.0, 2.2, 3.3|
/// //                  |0.0, 0.0, 0.0, 0.0|
/// %p, %c, %v, %p_len, %c_len, %v_len =
///   sparse_tensor.disassemble %s : tensor<3x4xf64, #COO>
///      out_lvls(%op, %oi : tensor<2xindex>, tensor<3x2xindex>)
///      out_vals(%od : tensor<3xf64>) ->
///        (tensor<2xindex>, tensor<3x2xindex>), tensor<3xf64>, (index, index), index
/// // %p = arith.constant dense<[ 0,              3 ]> : tensor<2xindex>
/// // %c = arith.constant dense<[[0,0], [1,2], [1,3]]> : tensor<3x2xindex>
/// // %v = arith.constant dense<[ 1.1,   2.2,   3.3 ]> : tensor<3xf64>
/// // %p_len = 2
/// // %c_len = 6 (3x2)
/// // %v_len = 3
/// ```
#[mlir::op(
    "sparse_tensor.disassemble",
    format = "$tensor attr-dict `:` type($tensor)`out_lvls` `(` $out_levels `:` type($out_levels) `)` `out_vals` `(` $out_values `:` type($out_values) `)` `->``(` type($ret_levels) `)` `,` type($ret_values) `,` `(` type($lvl_lens) `)` `,` type($val_len)",
    results(
        ret_levels,
        ret_values,
        lvl_lens,
        val_len
    ),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    types(
        "tensor" = Tp::And(&[
            Tp::RankedTensor,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "out_levels" = Tp::And(&[
            Tp::RankedTensor,
            Tp::Elem(&Tp::Or(&[
                Tp::Int(
                    None,
                    Some(Sign::Signless)
                ),
                Tp::Index
            ]))
        ]),
        "out_values" = Tp::And(&[
            Tp::RankedTensor,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "ret_levels" = Tp::And(&[
            Tp::RankedTensor,
            Tp::Elem(&Tp::Or(&[
                Tp::Int(
                    None,
                    Some(Sign::Signless)
                ),
                Tp::Index
            ]))
        ]),
        "ret_values" = Tp::And(&[
            Tp::RankedTensor,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "lvl_lens" = Tp::Or(&[
            Tp::And(&[
                Tp::RankedTensor,
                Tp::HasRank,
                Tp::Rank(
                    Cmp::Eq,
                    0
                ),
                Tp::Elem(&Tp::Or(&[
                    Tp::Int(
                        None,
                        Some(Sign::Signless)
                    ),
                    Tp::Index
                ]))
            ]),
            Tp::Int(
                None,
                Some(Sign::Signless)
            ),
            Tp::Index
        ]),
        "val_len" = Tp::Or(&[
            Tp::And(&[
                Tp::RankedTensor,
                Tp::HasRank,
                Tp::Rank(
                    Cmp::Eq,
                    0
                ),
                Tp::Elem(&Tp::Or(&[
                    Tp::Int(
                        None,
                        Some(Sign::Signless)
                    ),
                    Tp::Index
                ]))
            ]),
            Tp::Int(
                None,
                Some(Sign::Signless)
            ),
            Tp::Index
        ])
    )
)]
pub struct DisassembleOp<'a> {
    #[slot(tensor_ty)]
    pub tensor: ValueId,
    #[slot(out_levels_ty)]
    pub out_levels: Vec<ValueId>,
    #[slot(out_values_ty)]
    pub out_values: ValueId,
    pub tensor_ty: Type<'a>,
    pub out_levels_ty: Vec<Type<'a>>,
    pub out_values_ty: Type<'a>,
    pub ret_levels: Vec<Type<'a>>,
    pub ret_values: Type<'a>,
    pub lvl_lens: Vec<Type<'a>>,
    pub val_len: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept disassemble_accept_0 {
            input: r#"#SparseVector = #sparse_tensor.encoding<{map = (d0) -> (d0 : compressed), crdWidth=32}>
func.func @sparse_unpack(%sp : tensor<100xf64, #SparseVector>,
                         %op : tensor<2xindex>,
                         %oi : tensor<6x1xi32>,
                         %od : tensor<6xf64>)
                       -> (tensor<2xindex>, tensor<6x1xi32>, tensor<6xf64>) {
  %rp, %ri, %d, %rpl, %ril, %dl = sparse_tensor.disassemble %sp : tensor<100xf64, #SparseVector>
                  out_lvls(%op, %oi : tensor<2xindex>, tensor<6x1xi32>)
                  out_vals(%od : tensor<6xf64>)
                  -> (tensor<2xindex>, tensor<6x1xi32>), tensor<6xf64>, (index, index), index
  return %rp, %ri, %d : tensor<2xindex>, tensor<6x1xi32>, tensor<6xf64>
}
"#,
            custom: r#"#sparse = #sparse_tensor.encoding<{ map = (d0) -> (d0 : compressed), crdWidth = 32 }>
module {
  func.func @sparse_unpack(%arg0: tensor<100xf64, #sparse>, %arg1: tensor<2xindex>, %arg2: tensor<6x1xi32>, %arg3: tensor<6xf64>) -> (tensor<2xindex>, tensor<6x1xi32>, tensor<6xf64>) {
    %ret_levels:2, %ret_values, %lvl_lens:2, %val_len = sparse_tensor.disassemble %arg0 : tensor<100xf64, #sparse> out_lvls(%arg1, %arg2 : tensor<2xindex>, tensor<6x1xi32>) out_vals(%arg3 : tensor<6xf64>) -> (tensor<2xindex>, tensor<6x1xi32>), tensor<6xf64>, (index, index), index
    return %ret_levels#0, %ret_levels#1, %ret_values : tensor<2xindex>, tensor<6x1xi32>, tensor<6xf64>
  }
}

"#,
            generic: r#"#sparse = #sparse_tensor.encoding<{ map = (d0) -> (d0 : compressed), crdWidth = 32 }>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<100xf64, #sparse>, tensor<2xindex>, tensor<6x1xi32>, tensor<6xf64>) -> (tensor<2xindex>, tensor<6x1xi32>, tensor<6xf64>), sym_name = "sparse_unpack"}> ({
  ^bb0(%arg0: tensor<100xf64, #sparse>, %arg1: tensor<2xindex>, %arg2: tensor<6x1xi32>, %arg3: tensor<6xf64>):
    %0:6 = "sparse_tensor.disassemble"(%arg0, %arg1, %arg2, %arg3) : (tensor<100xf64, #sparse>, tensor<2xindex>, tensor<6x1xi32>, tensor<6xf64>) -> (tensor<2xindex>, tensor<6x1xi32>, tensor<6xf64>, index, index, index)
    "func.return"(%0#0, %0#1, %0#2) : (tensor<2xindex>, tensor<6x1xi32>, tensor<6xf64>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept disassemble_accept_1 {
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
        accept disassemble_cover_0 {
            input: r#"#sparse = #sparse_tensor.encoding<{ map = (d0) -> (d0 : compressed), crdWidth = 32 }>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<100xf64, #sparse>, tensor<2xindex>, tensor<6x1xi32>, tensor<6xf64>) -> (tensor<2xindex>, tensor<6x1xi32>, tensor<6xf64>), sym_name = "sparse_unpack"}> ({
  ^bb0(%arg0: tensor<100xf64, #sparse>, %arg1: tensor<2xindex>, %arg2: tensor<6x1xi32>, %arg3: tensor<6xf64>):
    %0:6 = "sparse_tensor.disassemble"(%arg0, %arg3) : (tensor<100xf64, #sparse>, tensor<6xf64>) -> (tensor<2xindex>, tensor<6x1xi32>, tensor<6xf64>, index, index, index)
    "func.return"(%0#0, %0#1, %0#2) : (tensor<2xindex>, tensor<6x1xi32>, tensor<6xf64>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"#sparse = #sparse_tensor.encoding<{ map = (d0) -> (d0 : compressed), crdWidth = 32 }>
module {
  func.func @sparse_unpack(%arg0: tensor<100xf64, #sparse>, %arg1: tensor<2xindex>, %arg2: tensor<6x1xi32>, %arg3: tensor<6xf64>) -> (tensor<2xindex>, tensor<6x1xi32>, tensor<6xf64>) {
    %ret_levels:2, %ret_values, %lvl_lens:2, %val_len = sparse_tensor.disassemble %arg0 : tensor<100xf64, #sparse> out_lvls( : ) out_vals(%arg3 : tensor<6xf64>) -> (tensor<2xindex>, tensor<6x1xi32>), tensor<6xf64>, (index, index), index
    return %ret_levels#0, %ret_levels#1, %ret_values : tensor<2xindex>, tensor<6x1xi32>, tensor<6xf64>
  }
}

"#,
            generic: r#"#sparse = #sparse_tensor.encoding<{ map = (d0) -> (d0 : compressed), crdWidth = 32 }>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<100xf64, #sparse>, tensor<2xindex>, tensor<6x1xi32>, tensor<6xf64>) -> (tensor<2xindex>, tensor<6x1xi32>, tensor<6xf64>), sym_name = "sparse_unpack"}> ({
  ^bb0(%arg0: tensor<100xf64, #sparse>, %arg1: tensor<2xindex>, %arg2: tensor<6x1xi32>, %arg3: tensor<6xf64>):
    %0:6 = "sparse_tensor.disassemble"(%arg0, %arg3) : (tensor<100xf64, #sparse>, tensor<6xf64>) -> (tensor<2xindex>, tensor<6x1xi32>, tensor<6xf64>, index, index, index)
    "func.return"(%0#0, %0#1, %0#2) : (tensor<2xindex>, tensor<6x1xi32>, tensor<6xf64>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept disassemble_variant7_hand_cover_0 {
            input: r#"#D = #sparse_tensor.encoding<{ map = (d0) -> (d0 : dense) }>
func.func @f(%t: tensor<4xf64, #D>, %v: tensor<4xf64>) -> tensor<4xf64> {
  %rv, %vl = "sparse_tensor.disassemble"(%t, %v) : (tensor<4xf64, #D>, tensor<4xf64>) -> (tensor<4xf64>, index)
  return %rv : tensor<4xf64>
}
"#,
            custom: r#"#sparse = #sparse_tensor.encoding<{ map = (d0) -> (d0 : dense) }>
module {
  func.func @f(%arg0: tensor<4xf64, #sparse>, %arg1: tensor<4xf64>) -> tensor<4xf64> {
    %ret_values, %val_len = sparse_tensor.disassemble %arg0 : tensor<4xf64, #sparse> out_lvls( : ) out_vals(%arg1 : tensor<4xf64>) -> (), tensor<4xf64>, (), index
    return %ret_values : tensor<4xf64>
  }
}

"#,
            generic: r#"#sparse = #sparse_tensor.encoding<{ map = (d0) -> (d0 : dense) }>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<4xf64, #sparse>, tensor<4xf64>) -> tensor<4xf64>, sym_name = "f"}> ({
  ^bb0(%arg0: tensor<4xf64, #sparse>, %arg1: tensor<4xf64>):
    %0:2 = "sparse_tensor.disassemble"(%arg0, %arg1) : (tensor<4xf64, #sparse>, tensor<4xf64>) -> (tensor<4xf64>, index)
    "func.return"(%0#0) : (tensor<4xf64>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
