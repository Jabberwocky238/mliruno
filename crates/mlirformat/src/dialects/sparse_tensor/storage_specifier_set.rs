#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use alloc::string::ToString;

///
/// Set the field of the storage specifier to the given input value. Returns
/// the updated storage_specifier as a new SSA value.
///
/// Example of updating the sizes of the coordinates array for level 0:
///
/// ```mlir
/// %0 = sparse_tensor.storage_specifier.set %arg0 crd_mem_sz at 0 with %new_sz
///    : !sparse_tensor.storage_specifier<#COO>
/// ```
#[mlir::op(
    "sparse_tensor.storage_specifier.set",
    format = "$specifier $specifierKind (`at` $level^)? `with` $value attr-dict `:` qualified(type($result))",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    ods("specifierKind" = C::DialectCases(
        "sparse_tensor.kind",
        Pick::OneOf(&[
            "lvl_sz",
            "pos_mem_sz",
            "crd_mem_sz",
            "val_mem_sz",
            "dim_offset",
            "dim_stride"
        ])
    )),
    kinds(operands = [
        K::Any,
        K::Index
    ]),
    types(
        "specifier" = Tp::Dialect("sparse_tensor.storage_specifier"),
        "value" = Tp::Index,
        "result" = Tp::Dialect("sparse_tensor.storage_specifier")
    ),
    matches("all of {result, specifier} have same type" = Same(
        What::Type,
        &[
            "result",
            "specifier"
        ]
    )),
    verifier
)]
pub struct SetStorageSpecifierOp<'a> {
    #[slot(result)]
    pub specifier: ValueId,
    #[slot(value_ty)]
    pub value: ValueId,
    #[attr(name = "specifierKind", dialect = "sparse_tensor<kind")]
    pub specifier_kind: Attribute<'a>,
    #[attr(int = "index")]
    pub level: Option<Attribute<'a>>,
    #[dtype(is = index)]
    pub value_ty: Type<'a>,
    #[dtype(strip = "sparse_tensor.storage_specifier")]
    pub result: Type<'a>,
}

impl<'a> crate::VerifyOp<'a> for SetStorageSpecifierOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let kind = crate::Op::prop(self, "specifierKind").as_ref().map(|a| a.to_string()).unwrap_or_default();
            let val = kind.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).any(|w| w == "val_mem_sz");
            if !kind.is_empty() && !val && crate::Op::prop(self, "level").as_ref().is_none() {
                return Err("missing level argument".into());
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept storage_specifier_set_accept_0 {
            input: r#"#SparseVector = #sparse_tensor.encoding<{map = (d0) -> (d0 : compressed)}>

func.func @sparse_set_md(%arg0: !sparse_tensor.storage_specifier<#SparseVector>, %arg1: index)
          -> !sparse_tensor.storage_specifier<#SparseVector> {
  %0 = sparse_tensor.storage_specifier.set %arg0 lvl_sz at 0 with %arg1
       : !sparse_tensor.storage_specifier<#SparseVector>
  return %0 : !sparse_tensor.storage_specifier<#SparseVector>
}
"#,
            custom: r#"#sparse = #sparse_tensor.encoding<{ map = (d0) -> (d0 : compressed) }>
module {
  func.func @sparse_set_md(%arg0: !sparse_tensor.storage_specifier<#sparse>, %arg1: index) -> !sparse_tensor.storage_specifier<#sparse> {
    %0 = sparse_tensor.storage_specifier.set %arg0 lvl_sz at 0 with %arg1 : !sparse_tensor.storage_specifier<#sparse>
    return %0 : !sparse_tensor.storage_specifier<#sparse>
  }
}

"#,
            generic: r#"#sparse = #sparse_tensor.encoding<{ map = (d0) -> (d0 : compressed) }>
"builtin.module"() ({
  "func.func"() <{function_type = (!sparse_tensor.storage_specifier<#sparse>, index) -> !sparse_tensor.storage_specifier<#sparse>, sym_name = "sparse_set_md"}> ({
  ^bb0(%arg0: !sparse_tensor.storage_specifier<#sparse>, %arg1: index):
    %0 = "sparse_tensor.storage_specifier.set"(%arg0, %arg1) <{level = 0 : index, specifierKind = #sparse_tensor<kind lvl_sz>}> : (!sparse_tensor.storage_specifier<#sparse>, index) -> !sparse_tensor.storage_specifier<#sparse>
    "func.return"(%0) : (!sparse_tensor.storage_specifier<#sparse>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept storage_specifier_set_accept_1 {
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
        reject_verify storage_specifier_set_cover_0 {
            input: r#"#sparse = #sparse_tensor.encoding<{ map = (d0) -> (d0 : compressed) }>
"builtin.module"() ({
  "func.func"() <{function_type = (!sparse_tensor.storage_specifier<#sparse>, index) -> !sparse_tensor.storage_specifier<#sparse>, sym_name = "sparse_set_md"}> ({
  ^bb0(%arg0: !sparse_tensor.storage_specifier<#sparse>, %arg1: index):
    %0 = "sparse_tensor.storage_specifier.set"(%arg0, %arg1) <{specifierKind = #sparse_tensor<kind lvl_sz>}> : (!sparse_tensor.storage_specifier<#sparse>, index) -> !sparse_tensor.storage_specifier<#sparse>
    "func.return"(%0) : (!sparse_tensor.storage_specifier<#sparse>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"missing level argument"#,
        }
    }
}
