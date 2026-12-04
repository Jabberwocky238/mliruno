#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `spirv.mlir.yield`: Yields the result computed in `spirv.SpecConstantOperation`'s     region back to the parent op.
///
/// This op is a special terminator whose only purpose is to terminate
/// an `spirv.SpecConstantOperation`'s enclosed region. It accepts a
/// single operand produced by the preceeding (and only other) instruction
/// in its parent block (see SPIRV_SpecConstantOperation for further
/// details). This op has no corresponding SPIR-V instruction.
///
/// #### Example:
///
/// ```mlir
/// %0 = ... (some op supported by SPIR-V OpSpecConstantOp)
/// spirv.mlir.yield %0
/// ```
#[mlir::op(
    "spirv.mlir.yield",
    format = "attr-dict $operand `:` type($operand)",
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        HasParent = [SpecConstantOperationOp],
        IsTerminator
    ),
    effects(),
    types("operand" = Tp::Not(&Tp::Token))
)]
pub struct YieldOp<'a> {
    #[slot(operand_ty)]
    pub operand: ValueId,
    pub operand_ty: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        reject_verify mlir_yield_reject_verify_0 {
            input: r#"spirv.module Logical GLSL450 {
  spirv.func @foo() -> i32 "None" {
    %0 = spirv.Constant 1: i32
    spirv.mlir.yield %0 : i32
  }
}
"#,
            error: r#"'spirv.mlir.yield' op expects parent op 'spirv.SpecConstantOperation'"#,
        }
    }
}
