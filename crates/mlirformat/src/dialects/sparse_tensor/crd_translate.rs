#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `sparse_tensor.crd_translate`: Performs coordinate translation between level and dimension coordinate space.
///
/// Performs coordinate translation between level and dimension coordinate space according
/// to the affine maps defined by $encoder.
///
/// Example:
///
/// ```mlir
/// %l0, %l1, %l2, %l3 = sparse_tensor.crd_translate dim_to_lvl [%d0, %d1] as #BSR
///                    : index, index, index, index
/// ```
#[mlir::op(
    "sparse_tensor.crd_translate",
    format = "$direction `[` $in_crds `]` `as` $encoder attr-dict `:` type($out_crds)",
    results(out_crds),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    ods("direction" = C::DialectCases(
        "sparse_tensor.CrdTransDirection",
        Pick::OneOf(&[
            "dim_to_lvl",
            "lvl_to_dim"
        ])
    )),
    types(
        "in_crds" = Tp::Index,
        "out_crds" = Tp::Index
    )
)]
pub struct CrdTranslateOp<'a> {
    #[slot(in_crds_ty)]
    pub in_crds: Vec<ValueId>,
    #[attr(dialect = "sparse_tensor<CrdTransDirection")]
    pub direction: Attribute<'a>,
    #[attr(dialect = "sparse_tensor.encoding")]
    pub encoder: Attribute<'a>,
    #[dtype(is = index)]
    pub in_crds_ty: Type<'a>,
    #[dtype(is = index)]
    pub out_crds: Vec<Type<'a>>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept crd_translate_accept_0 {
            input: r#"#BSR = #sparse_tensor.encoding<{
  map = ( i, j ) ->
  ( i floordiv 2 : dense,
    j floordiv 3 : compressed,
    i mod 2      : dense,
    j mod 3      : dense
  )
}>

func.func @sparse_crd_translate(%arg0: index, %arg1: index) -> (index, index, index, index) {
  %l0, %l1, %l2, %l3 = sparse_tensor.crd_translate dim_to_lvl [%arg0, %arg1] as #BSR : index, index, index, index
  return  %l0, %l1, %l2, %l3 : index, index, index, index
}
"#,
            custom: r#"#sparse = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 floordiv 2 : dense, d1 floordiv 3 : compressed, d0 mod 2 : dense, d1 mod 3 : dense) }>
module {
  func.func @sparse_crd_translate(%arg0: index, %arg1: index) -> (index, index, index, index) {
    %0:4 = sparse_tensor.crd_translate dim_to_lvl[%arg0, %arg1] as #sparse : index, index, index, index
    return %0#0, %0#1, %0#2, %0#3 : index, index, index, index
  }
}

"#,
            generic: r#"#sparse = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 floordiv 2 : dense, d1 floordiv 3 : compressed, d0 mod 2 : dense, d1 mod 3 : dense) }>
"builtin.module"() ({
  "func.func"() <{function_type = (index, index) -> (index, index, index, index), sym_name = "sparse_crd_translate"}> ({
  ^bb0(%arg0: index, %arg1: index):
    %0:4 = "sparse_tensor.crd_translate"(%arg0, %arg1) <{direction = #sparse_tensor<CrdTransDirection dim_to_lvl>, encoder = #sparse}> : (index, index) -> (index, index, index, index)
    "func.return"(%0#0, %0#1, %0#2, %0#3) : (index, index, index, index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify crd_translate_cover_0 {
            input: r#"#sparse = #sparse_tensor.encoding<{ map = (d0, d1) -> (d0 floordiv 2 : dense, d1 floordiv 3 : compressed, d0 mod 2 : dense, d1 mod 3 : dense) }>
"builtin.module"() ({
  "func.func"() <{function_type = (index, index) -> (index, index, index, index), sym_name = "sparse_crd_translate"}> ({
  ^bb0(%arg0: index, %arg1: index):
    %0:4 = "sparse_tensor.crd_translate"() <{direction = #sparse_tensor<CrdTransDirection dim_to_lvl>, encoder = #sparse}> : () -> (index, index, index, index)
    "func.return"(%0#0, %0#1, %0#2, %0#3) : (index, index, index, index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"Coordinate rank mismatch with encoding"#,
        }
    }
}
