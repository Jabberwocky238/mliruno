#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `sparse_tensor.number_of_entries`: Returns the number of entries that are stored in the tensor.
///
/// Returns the number of entries that are stored in the given sparse tensor.
/// Note that this is typically the number of nonzero elements in the tensor,
/// but since explicit zeros may appear in the storage formats, the more
/// accurate nomenclature is used.
///
/// Example:
///
/// ```mlir
/// %noe = sparse_tensor.number_of_entries %tensor : tensor<64x64xf64, #CSR>
/// ```
#[mlir::op(
    "sparse_tensor.number_of_entries",
    format = "$tensor attr-dict `:` type($tensor)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    kinds(
        operands = [K::Tensor],
        results = [K::Index]
    ),
    types(
        "tensor" = Tp::And(&[
            Tp::RankedTensor,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "result" = Tp::Index
    )
)]
pub struct NumberOfEntriesOp<'a> {
    #[slot(tensor_ty)]
    pub tensor: ValueId,
    pub tensor_ty: Type<'a>,
    #[dtype(is = index)]
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept number_of_entries_accept_0 {
            input: r#"#SparseVector = #sparse_tensor.encoding<{map = (d0) -> (d0 : compressed)}>

func.func @sparse_noe(%arg0: tensor<128xf64, #SparseVector>) -> index {
  %0 = sparse_tensor.number_of_entries %arg0 : tensor<128xf64, #SparseVector>
  return %0 : index
}
"#,
            custom: r#"#sparse = #sparse_tensor.encoding<{ map = (d0) -> (d0 : compressed) }>
module {
  func.func @sparse_noe(%arg0: tensor<128xf64, #sparse>) -> index {
    %0 = sparse_tensor.number_of_entries %arg0 : tensor<128xf64, #sparse>
    return %0 : index
  }
}

"#,
            generic: r#"#sparse = #sparse_tensor.encoding<{ map = (d0) -> (d0 : compressed) }>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<128xf64, #sparse>) -> index, sym_name = "sparse_noe"}> ({
  ^bb0(%arg0: tensor<128xf64, #sparse>):
    %0 = "sparse_tensor.number_of_entries"(%arg0) : (tensor<128xf64, #sparse>) -> index
    "func.return"(%0) : (index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
