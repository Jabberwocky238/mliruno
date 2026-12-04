#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `gpu.subgroup_mma_elementwise`: GPU warp elementwise operation on a matrix
///
/// The `gpu.subgroup_mma_elementwise` takes `!gpu.mma_matrix` inputs and
/// compute a new `!gpu.mma_matrix` by applying an elementwise operation to each
/// element.
///
/// Since the operation is elementwise and the matrix type must match, the
/// matrix elements are processed independently of the matrix layout.
///
/// This op is meant to be used along with `gpu.subgroup_mma_compute`.
///
/// Example:
///
/// ```mlir
///  %0 =  %A, %B { opType = "ADD" } :
///   (!gpu.mma_matrix<16x16xf16, "COp">, !gpu.mma_matrix<16x16xf16, "COp">)
///   -> !gpu.mma_matrix<16x16xf16, "COp">
/// ```
#[mlir::op(
    "gpu.subgroup_mma_elementwise",
    format = "$opType $args attr-dict `:` functional-type($args, $res)",
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    ods("opType" = C::DialectCases(
        "gpu.mma_element_wise",
        Pick::OneOf(&[
            "addf",
            "mulf",
            "subf",
            "maxf",
            "minf",
            "divf",
            "addi",
            "muli",
            "subi",
            "divs",
            "divu",
            "negatef",
            "negates",
            "extf",
            "truncf"
        ])
    )),
    matches("all of {args} have same type" = Same(
        What::Type,
        &["args"]
    ))
)]
pub struct SubgroupMmaElementwiseOp<'a> {
    #[slot(args_ty)]
    pub args: Vec<ValueId>,
    #[attr(name = "opType", dialect = "gpu<mma_element_wise")]
    pub op_type: Attribute<'a>,
    pub args_ty: Vec<Type<'a>>,
    pub res: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept subgroup_mma_elementwise_accept_0 {
            input: r#"gpu.module @test_module {



  func.func @gpu_wmma_elementwise(%A : !gpu.mma_matrix<16x16xf16, "COp">, %B : !gpu.mma_matrix<16x16xf16, "COp">)  ->(!gpu.mma_matrix<16x16xf16, "COp">) {
    %C = gpu.subgroup_mma_elementwise addf %A, %B : (!gpu.mma_matrix<16x16xf16, "COp">, !gpu.mma_matrix<16x16xf16, "COp">) -> !gpu.mma_matrix<16x16xf16, "COp">
    %D = gpu.subgroup_mma_elementwise maxf %C, %B : (!gpu.mma_matrix<16x16xf16, "COp">, !gpu.mma_matrix<16x16xf16, "COp">) -> !gpu.mma_matrix<16x16xf16, "COp">
    return %D : !gpu.mma_matrix<16x16xf16, "COp">
  }
}
"#,
            custom: r#"module {
  gpu.module @test_module {
    func.func @gpu_wmma_elementwise(%arg0: !gpu.mma_matrix<16x16xf16, "COp">, %arg1: !gpu.mma_matrix<16x16xf16, "COp">) -> !gpu.mma_matrix<16x16xf16, "COp"> {
      %0 = gpu.subgroup_mma_elementwise addf %arg0, %arg1 : (!gpu.mma_matrix<16x16xf16, "COp">, !gpu.mma_matrix<16x16xf16, "COp">) -> !gpu.mma_matrix<16x16xf16, "COp">
      %1 = gpu.subgroup_mma_elementwise maxf %0, %arg1 : (!gpu.mma_matrix<16x16xf16, "COp">, !gpu.mma_matrix<16x16xf16, "COp">) -> !gpu.mma_matrix<16x16xf16, "COp">
      return %1 : !gpu.mma_matrix<16x16xf16, "COp">
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "test_module"}> ({
    "func.func"() <{function_type = (!gpu.mma_matrix<16x16xf16, "COp">, !gpu.mma_matrix<16x16xf16, "COp">) -> !gpu.mma_matrix<16x16xf16, "COp">, sym_name = "gpu_wmma_elementwise"}> ({
    ^bb0(%arg0: !gpu.mma_matrix<16x16xf16, "COp">, %arg1: !gpu.mma_matrix<16x16xf16, "COp">):
      %0 = "gpu.subgroup_mma_elementwise"(%arg0, %arg1) <{opType = #gpu<mma_element_wise addf>}> : (!gpu.mma_matrix<16x16xf16, "COp">, !gpu.mma_matrix<16x16xf16, "COp">) -> !gpu.mma_matrix<16x16xf16, "COp">
      %1 = "gpu.subgroup_mma_elementwise"(%0, %arg1) <{opType = #gpu<mma_element_wise maxf>}> : (!gpu.mma_matrix<16x16xf16, "COp">, !gpu.mma_matrix<16x16xf16, "COp">) -> !gpu.mma_matrix<16x16xf16, "COp">
      "func.return"(%1) : (!gpu.mma_matrix<16x16xf16, "COp">) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept subgroup_mma_elementwise_cover_0 {
            input: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "test_module"}> ({
    "func.func"() <{function_type = (!gpu.mma_matrix<16x16xf16, "COp">, !gpu.mma_matrix<16x16xf16, "COp">) -> !gpu.mma_matrix<16x16xf16, "COp">, sym_name = "gpu_wmma_elementwise"}> ({
    ^bb0(%arg0: !gpu.mma_matrix<16x16xf16, "COp">, %arg1: !gpu.mma_matrix<16x16xf16, "COp">):
      %0 = "gpu.subgroup_mma_elementwise"() <{opType = #gpu<mma_element_wise addf>}> : () -> !gpu.mma_matrix<16x16xf16, "COp">
      %1 = "gpu.subgroup_mma_elementwise"(%0, %arg1) <{opType = #gpu<mma_element_wise maxf>}> : (!gpu.mma_matrix<16x16xf16, "COp">, !gpu.mma_matrix<16x16xf16, "COp">) -> !gpu.mma_matrix<16x16xf16, "COp">
      "func.return"(%1) : (!gpu.mma_matrix<16x16xf16, "COp">) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  gpu.module @test_module {
    func.func @gpu_wmma_elementwise(%arg0: !gpu.mma_matrix<16x16xf16, "COp">, %arg1: !gpu.mma_matrix<16x16xf16, "COp">) -> !gpu.mma_matrix<16x16xf16, "COp"> {
      %0 = gpu.subgroup_mma_elementwise addf  : () -> !gpu.mma_matrix<16x16xf16, "COp">
      %1 = gpu.subgroup_mma_elementwise maxf %0, %arg1 : (!gpu.mma_matrix<16x16xf16, "COp">, !gpu.mma_matrix<16x16xf16, "COp">) -> !gpu.mma_matrix<16x16xf16, "COp">
      return %1 : !gpu.mma_matrix<16x16xf16, "COp">
    }
  }
}

"#,
            generic: r#""builtin.module"() ({
  "gpu.module"() <{sym_name = "test_module"}> ({
    "func.func"() <{function_type = (!gpu.mma_matrix<16x16xf16, "COp">, !gpu.mma_matrix<16x16xf16, "COp">) -> !gpu.mma_matrix<16x16xf16, "COp">, sym_name = "gpu_wmma_elementwise"}> ({
    ^bb0(%arg0: !gpu.mma_matrix<16x16xf16, "COp">, %arg1: !gpu.mma_matrix<16x16xf16, "COp">):
      %0 = "gpu.subgroup_mma_elementwise"() <{opType = #gpu<mma_element_wise addf>}> : () -> !gpu.mma_matrix<16x16xf16, "COp">
      %1 = "gpu.subgroup_mma_elementwise"(%0, %arg1) <{opType = #gpu<mma_element_wise maxf>}> : (!gpu.mma_matrix<16x16xf16, "COp">, !gpu.mma_matrix<16x16xf16, "COp">) -> !gpu.mma_matrix<16x16xf16, "COp">
      "func.return"(%1) : (!gpu.mma_matrix<16x16xf16, "COp">) -> ()
    }) : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
