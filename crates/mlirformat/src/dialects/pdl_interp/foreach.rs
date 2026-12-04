#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `pdl_interp.foreach`: Iterates over a range of values or ranges
///
/// `pdl_interp.foreach` iteratively selects an element from a range of values
/// and executes the region until pdl.continue is reached.
///
/// In the bytecode interpreter, this operation is implemented by looping over
/// the values and, for each selection, running the bytecode until we reach
/// pdl.continue. This may result in multiple matches being reported. Note
/// that the input range is mutated (popped from).
///
/// Example:
///
/// ```mlir
/// pdl_interp.foreach %op : !pdl.operation in %ops {
///   pdl_interp.continue
/// } -> ^next
/// ```
///
/// Generic form only (custom C++ syntax).
#[mlir::op(
    "pdl_interp.foreach",
    traits(IsTerminator),
    types("values" = Tp::Dialect("pdl.range"))
)]
pub struct ForEachOp<'a> {
    #[slot(values_ty)]
    pub values: ValueId,
    pub region: RegionId,
    #[successor]
    pub successor: BlockId,
    #[dtype(strip = "pdl.range")]
    pub values_ty: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept foreach_accept_0 {
            input: r#"func.func @foreach(%ops: !pdl.range<operation>) {
  pdl_interp.foreach %op : !pdl.operation in %ops {
    %val = pdl_interp.get_result 0 of %op
    pdl_interp.continue
  } -> ^end

  ^end:
    pdl_interp.finalize
}
"#,
            custom: r#"module {
  func.func @foreach(%arg0: !pdl.range<operation>) {
    pdl_interp.foreach %arg1 : !pdl.operation in %arg0 {
      %0 = pdl_interp.get_result 0 of %arg1
      pdl_interp.continue
    } -> ^bb1
  ^bb1:  // pred: ^bb0
    pdl_interp.finalize
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!pdl.range<operation>) -> (), sym_name = "foreach"}> ({
  ^bb0(%arg0: !pdl.range<operation>):
    "pdl_interp.foreach"(%arg0)[^bb1] ({
    ^bb0(%arg1: !pdl.operation):
      %0 = "pdl_interp.get_result"(%arg1) <{index = 0 : i32}> : (!pdl.operation) -> !pdl.value
      "pdl_interp.continue"() : () -> ()
    }) : (!pdl.range<operation>) -> ()
  ^bb1:  // pred: ^bb0
    "pdl_interp.finalize"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
