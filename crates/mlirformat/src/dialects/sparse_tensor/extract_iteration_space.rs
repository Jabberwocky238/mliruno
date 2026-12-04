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
#[mlir::op(
    "sparse_tensor.extract_iteration_space",
    format = "$tensor (`at` $parentIter^)? `lvls` `=` custom<LevelRange>($loLvl, $hiLvl) attr-dict `:` type($tensor) (`,` type($parentIter)^)? `->` qualified(type($extractedSpace))",
    results(extracted_space),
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
        "parentIter" = Tp::Dialect("sparse_tensor.iterator"),
        "extractedSpace" = Tp::Dialect("sparse_tensor.iter_space")
    )
)]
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

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept extract_iteration_space_accept_0 {
            input: r#"#COO = #sparse_tensor.encoding<{
  map = (i, j) -> (
    i : compressed(nonunique),
    j : singleton(soa)
  )
}>

func.func @sparse_iterate(%sp : tensor<4x8xf32, #COO>, %i : index, %j : index) -> index {
  %l1 = sparse_tensor.extract_iteration_space %sp lvls = 0 : tensor<4x8xf32, #COO> -> !sparse_tensor.iter_space<#COO, lvls = 0>
  %r1 = sparse_tensor.iterate %it1 in %l1 at (%crd) iter_args(%outer = %i): !sparse_tensor.iter_space<#COO, lvls = 0 to 1> -> index {
    sparse_tensor.yield %outer : index
  }
  return %r1 : index
}
"#,
            custom: r#"#sparse = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : compressed(nonunique), d1 : singleton(soa)) }>
module {
  func.func @sparse_iterate(%arg0: tensor<4x8xf32, #sparse>, %arg1: index, %arg2: index) -> index {
    %0 = sparse_tensor.extract_iteration_space %arg0 lvls = 0 : tensor<4x8xf32, #sparse> -> !sparse_tensor.iter_space<#sparse, lvls = 0>
    %1 = sparse_tensor.iterate %arg5 in %0 at(%arg4) iter_args(%arg3 = %arg1) : !sparse_tensor.iter_space<#sparse, lvls = 0>  -> index {
      sparse_tensor.yield %arg3 : index
    }
    return %1 : index
  }
}

"#,
            generic: r#"#sparse = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : compressed(nonunique), d1 : singleton(soa)) }>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<4x8xf32, #sparse>, index, index) -> index, sym_name = "sparse_iterate"}> ({
  ^bb0(%arg0: tensor<4x8xf32, #sparse>, %arg1: index, %arg2: index):
    %0 = "sparse_tensor.extract_iteration_space"(%arg0) <{hiLvl = 1 : index, loLvl = 0 : index}> : (tensor<4x8xf32, #sparse>) -> !sparse_tensor.iter_space<#sparse, lvls = 0>
    %1 = "sparse_tensor.iterate"(%0, %arg1) <{crdUsedLvls = 1 : i64}> ({
    ^bb0(%arg3: index, %arg4: index, %arg5: !sparse_tensor.iterator<#sparse, lvls = 0>):
      "sparse_tensor.yield"(%arg3) : (index) -> ()
    }) : (!sparse_tensor.iter_space<#sparse, lvls = 0>, index) -> index
    "func.return"(%1) : (index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept extract_iteration_space_accept_1 {
            input: r#"#COO = #sparse_tensor.encoding<{
  map = (i, j) -> (
    i : compressed(nonunique),
    j : singleton(soa)
  )
}>

func.func @sparse_extract_iter_space(%sp : tensor<4x8xf32, #COO>, %it1 : !sparse_tensor.iterator<#COO, lvls = 0>)
  -> (!sparse_tensor.iter_space<#COO, lvls = 0>, !sparse_tensor.iter_space<#COO, lvls = 1>) {
  %l1 = sparse_tensor.extract_iteration_space %sp lvls = 0 : tensor<4x8xf32, #COO> -> !sparse_tensor.iter_space<#COO, lvls = 0>
  %l2 = sparse_tensor.extract_iteration_space %sp at %it1 lvls = 1 : tensor<4x8xf32, #COO>, !sparse_tensor.iterator<#COO, lvls = 0>
                                                                 -> !sparse_tensor.iter_space<#COO, lvls = 1>
  return %l1, %l2 : !sparse_tensor.iter_space<#COO, lvls = 0>, !sparse_tensor.iter_space<#COO, lvls = 1>
}
"#,
            custom: r#"#sparse = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : compressed(nonunique), d1 : singleton(soa)) }>
module {
  func.func @sparse_extract_iter_space(%arg0: tensor<4x8xf32, #sparse>, %arg1: !sparse_tensor.iterator<#sparse, lvls = 0>) -> (!sparse_tensor.iter_space<#sparse, lvls = 0>, !sparse_tensor.iter_space<#sparse, lvls = 1>) {
    %0 = sparse_tensor.extract_iteration_space %arg0 lvls = 0 : tensor<4x8xf32, #sparse> -> !sparse_tensor.iter_space<#sparse, lvls = 0>
    %1 = sparse_tensor.extract_iteration_space %arg0 at %arg1 lvls = 1 : tensor<4x8xf32, #sparse>, !sparse_tensor.iterator<#sparse, lvls = 0> -> !sparse_tensor.iter_space<#sparse, lvls = 1>
    return %0, %1 : !sparse_tensor.iter_space<#sparse, lvls = 0>, !sparse_tensor.iter_space<#sparse, lvls = 1>
  }
}

"#,
            generic: r#"#sparse = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : compressed(nonunique), d1 : singleton(soa)) }>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<4x8xf32, #sparse>, !sparse_tensor.iterator<#sparse, lvls = 0>) -> (!sparse_tensor.iter_space<#sparse, lvls = 0>, !sparse_tensor.iter_space<#sparse, lvls = 1>), sym_name = "sparse_extract_iter_space"}> ({
  ^bb0(%arg0: tensor<4x8xf32, #sparse>, %arg1: !sparse_tensor.iterator<#sparse, lvls = 0>):
    %0 = "sparse_tensor.extract_iteration_space"(%arg0) <{hiLvl = 1 : index, loLvl = 0 : index}> : (tensor<4x8xf32, #sparse>) -> !sparse_tensor.iter_space<#sparse, lvls = 0>
    %1 = "sparse_tensor.extract_iteration_space"(%arg0, %arg1) <{hiLvl = 2 : index, loLvl = 1 : index}> : (tensor<4x8xf32, #sparse>, !sparse_tensor.iterator<#sparse, lvls = 0>) -> !sparse_tensor.iter_space<#sparse, lvls = 1>
    "func.return"(%0, %1) : (!sparse_tensor.iter_space<#sparse, lvls = 0>, !sparse_tensor.iter_space<#sparse, lvls = 1>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept extract_iteration_space_accept_2 {
            input: r#"#COO = #sparse_tensor.encoding<{
  map = (i, j) -> (
    i : compressed(nonunique),
    j : singleton(soa)
  )
}>


func.func @sparse_iteration_to_scf(%sp : tensor<4x8xf32, #COO>) -> index {
  %i = arith.constant 0 : index
  %c1 = arith.constant 1 : index
  %l1 = sparse_tensor.extract_iteration_space %sp lvls = 0
      : tensor<4x8xf32, #COO> -> !sparse_tensor.iter_space<#COO, lvls = 0>
  %r1 = sparse_tensor.iterate %it1 in %l1 iter_args(%outer = %i): !sparse_tensor.iter_space<#COO, lvls = 0 to 1> -> index {
    %l2 = sparse_tensor.extract_iteration_space %sp at %it1 lvls = 1
        : tensor<4x8xf32, #COO>, !sparse_tensor.iterator<#COO, lvls = 0 to 1> -> !sparse_tensor.iter_space<#COO, lvls = 1>
    %r2 = sparse_tensor.iterate %it2 in %l2 iter_args(%inner = %outer): !sparse_tensor.iter_space<#COO, lvls = 1 to 2> -> index {
      %k = arith.addi %inner, %c1 : index
      sparse_tensor.yield %k : index
    }
    sparse_tensor.yield %r2 : index
  }
  return %r1 : index
}
"#,
            custom: r#"#sparse = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : compressed(nonunique), d1 : singleton(soa)) }>
module {
  func.func @sparse_iteration_to_scf(%arg0: tensor<4x8xf32, #sparse>) -> index {
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %0 = sparse_tensor.extract_iteration_space %arg0 lvls = 0 : tensor<4x8xf32, #sparse> -> !sparse_tensor.iter_space<#sparse, lvls = 0>
    %1 = sparse_tensor.iterate %arg2 in %0 iter_args(%arg1 = %c0) : !sparse_tensor.iter_space<#sparse, lvls = 0>  -> index {
      %2 = sparse_tensor.extract_iteration_space %arg0 at %arg2 lvls = 1 : tensor<4x8xf32, #sparse>, !sparse_tensor.iterator<#sparse, lvls = 0> -> !sparse_tensor.iter_space<#sparse, lvls = 1>
      %3 = sparse_tensor.iterate %arg4 in %2 iter_args(%arg3 = %arg1) : !sparse_tensor.iter_space<#sparse, lvls = 1>  -> index {
        %4 = arith.addi %arg3, %c1 : index
        sparse_tensor.yield %4 : index
      }
      sparse_tensor.yield %3 : index
    }
    return %1 : index
  }
}

"#,
            generic: r#"#sparse = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : compressed(nonunique), d1 : singleton(soa)) }>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<4x8xf32, #sparse>) -> index, sym_name = "sparse_iteration_to_scf"}> ({
  ^bb0(%arg0: tensor<4x8xf32, #sparse>):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "arith.constant"() <{value = 1 : index}> : () -> index
    %2 = "sparse_tensor.extract_iteration_space"(%arg0) <{hiLvl = 1 : index, loLvl = 0 : index}> : (tensor<4x8xf32, #sparse>) -> !sparse_tensor.iter_space<#sparse, lvls = 0>
    %3 = "sparse_tensor.iterate"(%2, %0) <{crdUsedLvls = 0 : i64}> ({
    ^bb0(%arg1: index, %arg2: !sparse_tensor.iterator<#sparse, lvls = 0>):
      %4 = "sparse_tensor.extract_iteration_space"(%arg0, %arg2) <{hiLvl = 2 : index, loLvl = 1 : index}> : (tensor<4x8xf32, #sparse>, !sparse_tensor.iterator<#sparse, lvls = 0>) -> !sparse_tensor.iter_space<#sparse, lvls = 1>
      %5 = "sparse_tensor.iterate"(%4, %arg1) <{crdUsedLvls = 0 : i64}> ({
      ^bb0(%arg3: index, %arg4: !sparse_tensor.iterator<#sparse, lvls = 1>):
        %6 = "arith.addi"(%arg3, %1) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
        "sparse_tensor.yield"(%6) : (index) -> ()
      }) : (!sparse_tensor.iter_space<#sparse, lvls = 1>, index) -> index
      "sparse_tensor.yield"(%5) : (index) -> ()
    }) : (!sparse_tensor.iter_space<#sparse, lvls = 0>, index) -> index
    "func.return"(%3) : (index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
