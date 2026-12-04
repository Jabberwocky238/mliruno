#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Returns an initial storage specifier value.  A storage specifier
/// value holds the level-sizes, position arrays, coordinate arrays,
/// and the value array.
/// If this is a specifier for slices, it also holds the extra strides/offsets
/// for each tensor dimension.
///
/// TODO: The sparse tensor slice support is currently in a unstable state, and
/// is subject to change in the future.
///
/// Example:
///
/// ```mlir
/// #CSR = #sparse_tensor.encoding<{
///   map = (i, j) -> (i : dense, j : compressed)
/// }>
/// #CSR_SLICE = #sparse_tensor.encoding<{
///   map = (d0 : #sparse_tensor<slice(1, 4, 1)>,
///          d1 : #sparse_tensor<slice(1, 4, 2)>) ->
///         (d0 : dense, d1 : compressed)
/// }>
///
/// %0 = sparse_tensor.storage_specifier.init :  !sparse_tensor.storage_specifier<#CSR>
/// %1 = sparse_tensor.storage_specifier.init with %src
///      : !sparse_tensor.storage_specifier<#CSR> to
///        !sparse_tensor.storage_specifier<#CSR_SLICE>
/// ```
#[mlir::op(
    "sparse_tensor.storage_specifier.init",
    format = "attr-dict (`with` $source^)? `:` (`from` qualified(type($source))^ `to`)? qualified(type($result))",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    types(
        "source" = Tp::Dialect("sparse_tensor.storage_specifier"),
        "result" = Tp::Dialect("sparse_tensor.storage_specifier")
    )
)]
pub struct StorageSpecifierInitOp<'a> {
    #[slot(source_ty)]
    pub source: Vec<ValueId>,
    pub source_ty: Vec<Type<'a>>,
    #[dtype(strip = "sparse_tensor.storage_specifier")]
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept storage_specifier_init_accept_0 {
            input: r#"#SparseVector = #sparse_tensor.encoding<{map = (d0) -> (d0 : compressed)}>

func.func @sparse_metadata_init() -> !sparse_tensor.storage_specifier<#SparseVector> {
  %0 = sparse_tensor.storage_specifier.init : !sparse_tensor.storage_specifier<#SparseVector>
  return %0 : !sparse_tensor.storage_specifier<#SparseVector>
}
"#,
            custom: r#"#sparse = #sparse_tensor.encoding<{ map = (d0) -> (d0 : compressed) }>
module {
  func.func @sparse_metadata_init() -> !sparse_tensor.storage_specifier<#sparse> {
    %0 = sparse_tensor.storage_specifier.init : !sparse_tensor.storage_specifier<#sparse>
    return %0 : !sparse_tensor.storage_specifier<#sparse>
  }
}

"#,
            generic: r#"#sparse = #sparse_tensor.encoding<{ map = (d0) -> (d0 : compressed) }>
"builtin.module"() ({
  "func.func"() <{function_type = () -> !sparse_tensor.storage_specifier<#sparse>, sym_name = "sparse_metadata_init"}> ({
    %0 = "sparse_tensor.storage_specifier.init"() : () -> !sparse_tensor.storage_specifier<#sparse>
    "func.return"(%0) : (!sparse_tensor.storage_specifier<#sparse>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept storage_specifier_init_accept_1 {
            input: r#"#SparseVector = #sparse_tensor.encoding<{map = (d0) -> (d0 : compressed)}>
#SparseVector_Slice = #sparse_tensor.encoding<{
  map = (d0 : #sparse_tensor<slice(?, ?, ?)>) -> (d0 : compressed)
}>

func.func @sparse_metadata_init(%src : !sparse_tensor.storage_specifier<#SparseVector>)
                                    -> !sparse_tensor.storage_specifier<#SparseVector_Slice> {
  %0 = sparse_tensor.storage_specifier.init with %src : from !sparse_tensor.storage_specifier<#SparseVector>
                                                          to !sparse_tensor.storage_specifier<#SparseVector_Slice>
  return %0 : !sparse_tensor.storage_specifier<#SparseVector_Slice>
}
"#,
            custom: r#"#sparse = #sparse_tensor.encoding<{ map = (d0) -> (d0 : compressed) }>
#sparse1 = #sparse_tensor.encoding<{ map = (d0 : #sparse_tensor<slice(?, ?, ?)>) -> (d0 : compressed) }>
module {
  func.func @sparse_metadata_init(%arg0: !sparse_tensor.storage_specifier<#sparse>) -> !sparse_tensor.storage_specifier<#sparse1> {
    %0 = sparse_tensor.storage_specifier.init with %arg0 : from !sparse_tensor.storage_specifier<#sparse> to !sparse_tensor.storage_specifier<#sparse1>
    return %0 : !sparse_tensor.storage_specifier<#sparse1>
  }
}

"#,
            generic: r#"#sparse = #sparse_tensor.encoding<{ map = (d0) -> (d0 : compressed) }>
#sparse1 = #sparse_tensor.encoding<{ map = (d0 : #sparse_tensor<slice(?, ?, ?)>) -> (d0 : compressed) }>
"builtin.module"() ({
  "func.func"() <{function_type = (!sparse_tensor.storage_specifier<#sparse>) -> !sparse_tensor.storage_specifier<#sparse1>, sym_name = "sparse_metadata_init"}> ({
  ^bb0(%arg0: !sparse_tensor.storage_specifier<#sparse>):
    %0 = "sparse_tensor.storage_specifier.init"(%arg0) : (!sparse_tensor.storage_specifier<#sparse>) -> !sparse_tensor.storage_specifier<#sparse1>
    "func.return"(%0) : (!sparse_tensor.storage_specifier<#sparse1>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept storage_specifier_init_accept_2 {
            input: r#"#CSR = #sparse_tensor.encoding<{map = (d0, d1) -> (d0 : dense, d1 : compressed)}>

func.func @sparse_metadata_init() -> !sparse_tensor.storage_specifier<#CSR> {
  %0 = sparse_tensor.storage_specifier.init : !sparse_tensor.storage_specifier<#CSR>
  return %0 : !sparse_tensor.storage_specifier<#CSR>
}

func.func @sparse_get_md(%arg0: !sparse_tensor.storage_specifier<#CSR>) -> index {
  %0 = sparse_tensor.storage_specifier.get %arg0 lvl_sz at 0
       : !sparse_tensor.storage_specifier<#CSR>
  return %0 : index
}

func.func @sparse_set_md(%arg0: !sparse_tensor.storage_specifier<#CSR>, %arg1: index)
          -> !sparse_tensor.storage_specifier<#CSR> {
  %0 = sparse_tensor.storage_specifier.set %arg0 lvl_sz at 0 with %arg1
       : !sparse_tensor.storage_specifier<#CSR>
  return %0 : !sparse_tensor.storage_specifier<#CSR>
}
"#,
            custom: r#"#sparse = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : dense, d1 : compressed) }>
module {
  func.func @sparse_metadata_init() -> !sparse_tensor.storage_specifier<#sparse> {
    %0 = sparse_tensor.storage_specifier.init : !sparse_tensor.storage_specifier<#sparse>
    return %0 : !sparse_tensor.storage_specifier<#sparse>
  }
  func.func @sparse_get_md(%arg0: !sparse_tensor.storage_specifier<#sparse>) -> index {
    %0 = sparse_tensor.storage_specifier.get %arg0 lvl_sz at 0 : !sparse_tensor.storage_specifier<#sparse>
    return %0 : index
  }
  func.func @sparse_set_md(%arg0: !sparse_tensor.storage_specifier<#sparse>, %arg1: index) -> !sparse_tensor.storage_specifier<#sparse> {
    %0 = sparse_tensor.storage_specifier.set %arg0 lvl_sz at 0 with %arg1 : !sparse_tensor.storage_specifier<#sparse>
    return %0 : !sparse_tensor.storage_specifier<#sparse>
  }
}

"#,
            generic: r#"#sparse = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 : dense, d1 : compressed) }>
"builtin.module"() ({
  "func.func"() <{function_type = () -> !sparse_tensor.storage_specifier<#sparse>, sym_name = "sparse_metadata_init"}> ({
    %2 = "sparse_tensor.storage_specifier.init"() : () -> !sparse_tensor.storage_specifier<#sparse>
    "func.return"(%2) : (!sparse_tensor.storage_specifier<#sparse>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!sparse_tensor.storage_specifier<#sparse>) -> index, sym_name = "sparse_get_md"}> ({
  ^bb0(%arg2: !sparse_tensor.storage_specifier<#sparse>):
    %1 = "sparse_tensor.storage_specifier.get"(%arg2) <{level = 0 : index, specifierKind = #sparse_tensor<kind lvl_sz>}> : (!sparse_tensor.storage_specifier<#sparse>) -> index
    "func.return"(%1) : (index) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (!sparse_tensor.storage_specifier<#sparse>, index) -> !sparse_tensor.storage_specifier<#sparse>, sym_name = "sparse_set_md"}> ({
  ^bb0(%arg0: !sparse_tensor.storage_specifier<#sparse>, %arg1: index):
    %0 = "sparse_tensor.storage_specifier.set"(%arg0, %arg1) <{level = 0 : index, specifierKind = #sparse_tensor<kind lvl_sz>}> : (!sparse_tensor.storage_specifier<#sparse>, index) -> !sparse_tensor.storage_specifier<#sparse>
    "func.return"(%0) : (!sparse_tensor.storage_specifier<#sparse>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
