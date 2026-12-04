#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `acc.reduction_accumulate_array`: Accumulates elements of an array
///
/// Accumulates elements of an array across the specified parallel dimension
/// given an acc.bounds op.
#[mlir::op(
    "acc.reduction_accumulate_array",
    format = "$memref `bounds` `(` $bounds `)` $reductionOperator `:` type($memref) attr-dict",
    effects(
        read(operand = 0),
        write(operand = 0)
    ),
    ods("reductionOperator" = C::DialectCases(
        "acc.reduction_operator",
        Pick::OneOf(&[
            "none",
            "add",
            "mul",
            "max",
            "min",
            "iand",
            "ior",
            "xor",
            "eqv",
            "neqv",
            "land",
            "lor",
            "maximumf",
            "minimumf",
            "maxnumf",
            "minnumf"
        ])
    )),
    types("bounds" = Tp::Dialect("acc.data_bounds_ty"))
)]
pub struct ReductionAccumulateArrayOp<'a> {
    #[slot(memref_ty)]
    pub memref: ValueId,
    #[slot(bounds_ty)]
    pub bounds: ValueId,
    #[attr(name = "reductionOperator", dialect = "acc.reduction_operator")]
    pub reduction_operator: Attribute<'a>,
    #[attr(dialect = "acc.par_dims")]
    pub par_dims: Attribute<'a>,
    pub memref_ty: Type<'a>,
    #[dtype(is = "!acc.data_bounds_ty")]
    pub bounds_ty: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept reduction_accumulate_array_accept_0 {
            input: r#"func.func @reduction_accumulate_array(%private: memref<4xi32>, %bounds: !acc.data_bounds_ty) {
  acc.reduction_accumulate_array %private bounds(%bounds) <add> : memref<4xi32> {par_dims = #acc<par_dims[block_x, thread_x]>}
  return
}
"#,
            custom: r#"module {
  func.func @reduction_accumulate_array(%arg0: memref<4xi32>, %arg1: !acc.data_bounds_ty) {
    acc.reduction_accumulate_array %arg0 bounds(%arg1) <add> : memref<4xi32> {par_dims = #acc<par_dims[block_x, thread_x]>}
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<4xi32>, !acc.data_bounds_ty) -> (), sym_name = "reduction_accumulate_array"}> ({
  ^bb0(%arg0: memref<4xi32>, %arg1: !acc.data_bounds_ty):
    "acc.reduction_accumulate_array"(%arg0, %arg1) <{par_dims = #acc<par_dims[block_x, thread_x]>, reductionOperator = #acc.reduction_operator<add>}> : (memref<4xi32>, !acc.data_bounds_ty) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify reduction_accumulate_array_reject_verify_1 {
            input: r#"func.func @reduction_accumulate_array_empty_par_dims(%private: memref<4xi32>, %bounds: !acc.data_bounds_ty) {
  acc.reduction_accumulate_array %private bounds(%bounds) <add>
      : memref<4xi32> {par_dims = #acc<par_dims[]>}
  return
}
"#,
            error: r#"'acc.reduction_accumulate_array' op par_dims must specify at least one parallel dimension"#,
        }
    }
}
