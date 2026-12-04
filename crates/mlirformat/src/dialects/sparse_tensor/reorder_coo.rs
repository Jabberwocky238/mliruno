#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `sparse_tensor.reorder_coo`: Reorder the input COO such that it has the the same order as the output COO
///
/// Reorders the input COO to the same order as specified by the output format.
/// E.g., reorder an unordered COO into an ordered one.
///
/// The input and result COO tensor must have the same element type, position type and
/// coordinate type. At the moment, the operation also only supports ordering
/// input and result COO with the same dim2lvl map.
///
/// Example:
///
/// ```mlir
/// %res = sparse_tensor.reorder_coo quick_sort %coo : tensor<?x?xf64 : #Unordered_COO> to
///                                                    tensor<?x?xf64 : #Ordered_COO>
///
/// ```
#[mlir::op(
    "sparse_tensor.reorder_coo",
    format = "$algorithm $input_coo attr-dict`:` type($input_coo) `to` type($result_coo)",
    results(result_coo),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    ods("algorithm" = C::DialectCases(
        "sparse_tensor.SparseTensorSortAlgorithm",
        Pick::OneOf(&[
            "hybrid_quick_sort",
            "insertion_sort_stable",
            "quick_sort",
            "heap_sort"
        ])
    )),
    kinds(
        operands = [K::Tensor],
        results = [K::Tensor]
    ),
    types(
        "input_coo" = Tp::And(&[
            Tp::RankedTensor,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "result_coo" = Tp::And(&[
            Tp::RankedTensor,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ])
    )
)]
pub struct ReorderCOOOp<'a> {
    #[slot(input_coo_ty)]
    pub input_coo: ValueId,
    #[attr(dialect = "sparse_tensor<SparseTensorSortAlgorithm")]
    pub algorithm: Attribute<'a>,
    pub input_coo_ty: Type<'a>,
    pub result_coo: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept reorder_coo_accept_0 {
            input: r#"#UnorderedCOO = #sparse_tensor.encoding<{map = (d0, d1) -> (d0 : compressed(nonunique, nonordered), d1 : singleton(nonordered))}>
#OrderedCOO = #sparse_tensor.encoding<{map = (d0, d1) -> (d0 : compressed(nonunique), d1 : singleton)}>

func.func @sparse_reorder_coo(%arg0 : tensor<?x?xf32, #UnorderedCOO>) -> tensor<?x?xf32, #OrderedCOO> {
  %ret = sparse_tensor.reorder_coo quick_sort %arg0 : tensor<?x?xf32, #UnorderedCOO> to tensor<?x?xf32, #OrderedCOO>
  return %ret : tensor<?x?xf32, #OrderedCOO>
}
"#,
            custom: r#"#sparse = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : compressed(nonunique, nonordered), d1 : singleton(nonordered)) }>
#sparse1 = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : compressed(nonunique), d1 : singleton) }>
module {
  func.func @sparse_reorder_coo(%arg0: tensor<?x?xf32, #sparse>) -> tensor<?x?xf32, #sparse1> {
    %0 = sparse_tensor.reorder_coo quick_sort %arg0 : tensor<?x?xf32, #sparse> to tensor<?x?xf32, #sparse1>
    return %0 : tensor<?x?xf32, #sparse1>
  }
}

"#,
            generic: r#"#sparse = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : compressed(nonunique, nonordered), d1 : singleton(nonordered)) }>
#sparse1 = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : compressed(nonunique), d1 : singleton) }>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<?x?xf32, #sparse>) -> tensor<?x?xf32, #sparse1>, sym_name = "sparse_reorder_coo"}> ({
  ^bb0(%arg0: tensor<?x?xf32, #sparse>):
    %0 = "sparse_tensor.reorder_coo"(%arg0) <{algorithm = #sparse_tensor<SparseTensorSortAlgorithm quick_sort>}> : (tensor<?x?xf32, #sparse>) -> tensor<?x?xf32, #sparse1>
    "func.return"(%0) : (tensor<?x?xf32, #sparse1>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
