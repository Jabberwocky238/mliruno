#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use alloc::string::ToString;

///
/// Returns the requested field of the given storage_specifier.
///
/// Example of querying the size of the coordinates array for level 0:
///
/// ```mlir
/// %0 = sparse_tensor.storage_specifier.get %arg0 crd_mem_sz at 0
///      : !sparse_tensor.storage_specifier<#COO>
/// ```
#[mlir::op(
    "sparse_tensor.storage_specifier.get",
    format = "$specifier $specifierKind (`at` $level^)? attr-dict`:` qualified(type($specifier))",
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
    kinds(results = [K::Index]),
    types(
        "specifier" = Tp::Dialect("sparse_tensor.storage_specifier"),
        "result" = Tp::Index
    ),
    verifier
)]
pub struct GetStorageSpecifierOp<'a> {
    #[slot(specifier_ty)]
    pub specifier: ValueId,
    #[attr(name = "specifierKind", dialect = "sparse_tensor<kind")]
    pub specifier_kind: Attribute<'a>,
    #[attr(int = "index")]
    pub level: Option<Attribute<'a>>,
    #[dtype(strip = "sparse_tensor.storage_specifier")]
    pub specifier_ty: Type<'a>,
    #[dtype(is = index)]
    pub result: Type<'a>,
}

impl<'a> crate::VerifyOp<'a> for GetStorageSpecifierOp<'a> {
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
        accept storage_specifier_get_accept_0 {
            input: r#"#SparseVector = #sparse_tensor.encoding<{map = (d0) -> (d0 : compressed)}>

func.func @sparse_get_md(%arg0: !sparse_tensor.storage_specifier<#SparseVector>) -> index {
  %0 = sparse_tensor.storage_specifier.get %arg0 lvl_sz at 0
       : !sparse_tensor.storage_specifier<#SparseVector>
  return %0 : index
}
"#,
            custom: r#"#sparse = #sparse_tensor.encoding<{ map = (d0) -> (d0 : compressed) }>
module {
  func.func @sparse_get_md(%arg0: !sparse_tensor.storage_specifier<#sparse>) -> index {
    %0 = sparse_tensor.storage_specifier.get %arg0 lvl_sz at 0 : !sparse_tensor.storage_specifier<#sparse>
    return %0 : index
  }
}

"#,
            generic: r#"#sparse = #sparse_tensor.encoding<{ map = (d0) -> (d0 : compressed) }>
"builtin.module"() ({
  "func.func"() <{function_type = (!sparse_tensor.storage_specifier<#sparse>) -> index, sym_name = "sparse_get_md"}> ({
  ^bb0(%arg0: !sparse_tensor.storage_specifier<#sparse>):
    %0 = "sparse_tensor.storage_specifier.get"(%arg0) <{level = 0 : index, specifierKind = #sparse_tensor<kind lvl_sz>}> : (!sparse_tensor.storage_specifier<#sparse>) -> index
    "func.return"(%0) : (index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept storage_specifier_get_accept_1 {
            input: r#"#SparseVector = #sparse_tensor.encoding<{
  map = (d0 : #sparse_tensor<slice(?, ?, ?)>) -> (d0 : compressed)
}>

func.func @sparse_get_md(%arg0: !sparse_tensor.storage_specifier<#SparseVector>) -> index {
  %0 = sparse_tensor.storage_specifier.get %arg0 dim_stride at 0
       : !sparse_tensor.storage_specifier<#SparseVector>
  return %0 : index
}
"#,
            custom: r#"#sparse = #sparse_tensor.encoding<{ map = (d0 : #sparse_tensor<slice(?, ?, ?)>) -> (d0 : compressed) }>
module {
  func.func @sparse_get_md(%arg0: !sparse_tensor.storage_specifier<#sparse>) -> index {
    %0 = sparse_tensor.storage_specifier.get %arg0 dim_stride at 0 : !sparse_tensor.storage_specifier<#sparse>
    return %0 : index
  }
}

"#,
            generic: r#"#sparse = #sparse_tensor.encoding<{ map = (d0 : #sparse_tensor<slice(?, ?, ?)>) -> (d0 : compressed) }>
"builtin.module"() ({
  "func.func"() <{function_type = (!sparse_tensor.storage_specifier<#sparse>) -> index, sym_name = "sparse_get_md"}> ({
  ^bb0(%arg0: !sparse_tensor.storage_specifier<#sparse>):
    %0 = "sparse_tensor.storage_specifier.get"(%arg0) <{level = 0 : index, specifierKind = #sparse_tensor<kind dim_stride>}> : (!sparse_tensor.storage_specifier<#sparse>) -> index
    "func.return"(%0) : (index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept storage_specifier_get_accept_2 {
            input: r#"#SparseVector_Slice = #sparse_tensor.encoding<{
  map = (d0 : #sparse_tensor<slice(?, ?, ?)>) -> (d0 : compressed)
}>

func.func @sparse_get_md(%arg0: !sparse_tensor.storage_specifier<#SparseVector_Slice>) -> index {
  %0 = sparse_tensor.storage_specifier.get %arg0 dim_offset at 0
       : !sparse_tensor.storage_specifier<#SparseVector_Slice>
  return %0 : index
}
"#,
            custom: r#"#sparse = #sparse_tensor.encoding<{ map = (d0 : #sparse_tensor<slice(?, ?, ?)>) -> (d0 : compressed) }>
module {
  func.func @sparse_get_md(%arg0: !sparse_tensor.storage_specifier<#sparse>) -> index {
    %0 = sparse_tensor.storage_specifier.get %arg0 dim_offset at 0 : !sparse_tensor.storage_specifier<#sparse>
    return %0 : index
  }
}

"#,
            generic: r#"#sparse = #sparse_tensor.encoding<{ map = (d0 : #sparse_tensor<slice(?, ?, ?)>) -> (d0 : compressed) }>
"builtin.module"() ({
  "func.func"() <{function_type = (!sparse_tensor.storage_specifier<#sparse>) -> index, sym_name = "sparse_get_md"}> ({
  ^bb0(%arg0: !sparse_tensor.storage_specifier<#sparse>):
    %0 = "sparse_tensor.storage_specifier.get"(%arg0) <{level = 0 : index, specifierKind = #sparse_tensor<kind dim_offset>}> : (!sparse_tensor.storage_specifier<#sparse>) -> index
    "func.return"(%0) : (index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify storage_specifier_get_cover_0 {
            input: r#"#sparse = #sparse_tensor.encoding<{ map = (d0) -> (d0 : compressed) }>
"builtin.module"() ({
  "func.func"() <{function_type = (!sparse_tensor.storage_specifier<#sparse>) -> index, sym_name = "sparse_get_md"}> ({
  ^bb0(%arg0: !sparse_tensor.storage_specifier<#sparse>):
    %0 = "sparse_tensor.storage_specifier.get"(%arg0) <{specifierKind = #sparse_tensor<kind lvl_sz>}> : (!sparse_tensor.storage_specifier<#sparse>) -> index
    "func.return"(%0) : (index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"missing level argument"#,
        }
    }
}
