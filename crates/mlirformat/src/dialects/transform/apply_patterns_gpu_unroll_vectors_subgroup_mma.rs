#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Unrolls contractions to the target `m`, `n`, and `k` native vector size,
/// along with other vector operations based on expected usage. `transfer_read`
/// ops unroll based on the extract slice shape introduced by unrolling the
/// contractions, while elementwise and `transfer_write` ops unroll to the shape of
/// the C matrix (`m x n`).
///
/// This operation applies to pure vector operations and should be applied before
/// lowering to subgroup_mma ops.
#[mlir::op(
    "transform.apply_patterns.gpu.unroll_vectors_subgroup_mma",
    format = "`[` $m `,` $n `,` $k `]` attr-dict"
)]
pub struct ApplyUnrollVectorsSubgroupMmaOp<'a> {
    #[attr(int = "i64")]
    pub m: Attribute<'a>,
    #[attr(int = "i64")]
    pub n: Attribute<'a>,
    #[attr(int = "i64")]
    pub k: Attribute<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept apply_patterns_gpu_unroll_vectors_subgroup_mma_upstream {
            input: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
    %func_op = transform.structured.match ops{["func.func"]} in %arg0 : (!transform.any_op) -> !transform.op<"func.func">
    transform.apply_patterns to %func_op {
      transform.apply_patterns.gpu.unroll_vectors_subgroup_mma [8, 16, 4]
    } : !transform.op<"func.func">
    transform.yield
  }
}
"#,
            custom: r#"module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match ops{["func.func"]} in %arg0 : (!transform.any_op) -> !transform.op<"func.func">
    transform.apply_patterns to %0 {
      transform.apply_patterns.gpu.unroll_vectors_subgroup_mma[8, 16, 4]
    } : !transform.op<"func.func">
    transform.yield 
  }
}

"#,
            generic: r#""builtin.module"() ({
  "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
  ^bb0(%arg0: !transform.any_op):
    %0 = "transform.structured.match"(%arg0) <{ops = ["func.func"]}> : (!transform.any_op) -> !transform.op<"func.func">
    "transform.apply_patterns"(%0) <{max_iterations = -1 : i64, max_num_rewrites = -1 : i64}> ({
      "transform.apply_patterns.gpu.unroll_vectors_subgroup_mma"() <{k = 4 : i64, m = 8 : i64, n = 16 : i64}> : () -> ()
    }) : (!transform.op<"func.func">) -> ()
    "transform.yield"() : () -> ()
  }) : () -> ()
}) {transform.with_named_sequence} : () -> ()

"#,
        }
    }
}
