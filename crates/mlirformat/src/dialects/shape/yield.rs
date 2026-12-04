#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `shape.yield`: Returns the value to parent op
#[mlir::op(
    "shape.yield",
    format = "attr-dict ($operands^ `:` type($operands))?",
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        HasParent = [
            crate::dialects::shape::ReduceOp,
            FunctionLibraryOp
        ],
        IsTerminator,
        ReturnLike
    ),
    effects(),
    types("operands" = Tp::Not(&Tp::Token)),
    verifier
)]
pub struct YieldOp<'a> {
    #[slot(operands_ty)]
    pub operands: Vec<ValueId>,
    pub operands_ty: Vec<Type<'a>>,
}

#[cfg(any())] // phase 4 2c: gated
impl<'a> crate::VerifyOp<'a> for YieldOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let __inputs: alloc::vec::Vec<crate::Type<'_>> = v.ssa().operands(op).iter().map(|x| v.ssa().value_type(*x).clone()).collect();
            let Some(parent) = v.parents().first().copied() else { return Ok(()) };
            let ssa = v.ssa();
            if ssa.results(parent).len() != ssa.operands(op).len() {
                return Err("number of operands does not match number of results of its parent".into());
            }
            if ssa.results(parent).len() == __inputs.len() && ssa.results(parent).iter().map(|r| ssa.value_type(*r)).zip(&__inputs).any(|(a, b)| a != b) {
                return Err("types mismatch between yield op and its parent".into());
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept yield_accept_0 {
            input: r#"func.func @to_extent_tensor(%arg: tensor<?xindex>) -> tensor<3xindex> {
  %casted = shape.to_extent_tensor %arg : tensor<?xindex> -> tensor<3xindex>
  return %casted : tensor<3xindex>
}

func.func @shape_reduce(%shape : tensor<?xindex>) -> index {
  %init = arith.constant 1 : index
  %num_elements = shape.reduce(%shape, %init) : tensor<?xindex> -> index {
    ^bb0(%index : index, %extent : index, %acc: index):
      %new_acc = arith.muli %acc, %extent : index
      shape.yield %new_acc : index
  }
  return %num_elements : index
}
"#,
            custom: r#"module {
  func.func @to_extent_tensor(%arg0: tensor<?xindex>) -> tensor<3xindex> {
    %0 = shape.to_extent_tensor %arg0 : tensor<?xindex> -> tensor<3xindex>
    return %0 : tensor<3xindex>
  }
  func.func @shape_reduce(%arg0: tensor<?xindex>) -> index {
    %c1 = arith.constant 1 : index
    %0 = shape.reduce(%arg0, %c1) : tensor<?xindex> -> index {
    ^bb0(%arg1: index, %arg2: index, %arg3: index):
      %1 = arith.muli %arg3, %arg2 : index
      shape.yield %1 : index
    }
    return %0 : index
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<?xindex>) -> tensor<3xindex>, sym_name = "to_extent_tensor"}> ({
  ^bb0(%arg4: tensor<?xindex>):
    %3 = "shape.to_extent_tensor"(%arg4) : (tensor<?xindex>) -> tensor<3xindex>
    "func.return"(%3) : (tensor<3xindex>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?xindex>) -> index, sym_name = "shape_reduce"}> ({
  ^bb0(%arg0: tensor<?xindex>):
    %0 = "arith.constant"() <{value = 1 : index}> : () -> index
    %1 = "shape.reduce"(%arg0, %0) ({
    ^bb0(%arg1: index, %arg2: index, %arg3: index):
      %2 = "arith.muli"(%arg3, %arg2) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
      "shape.yield"(%2) : (index) -> ()
    }) : (tensor<?xindex>, index) -> index
    "func.return"(%1) : (index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify yield_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<?xindex>) -> tensor<3xindex>, sym_name = "to_extent_tensor"}> ({
  ^bb0(%arg4: tensor<?xindex>):
    %3 = "shape.to_extent_tensor"(%arg4) : (tensor<?xindex>) -> tensor<3xindex>
    "func.return"(%3) : (tensor<3xindex>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?xindex>) -> index, sym_name = "shape_reduce"}> ({
  ^bb0(%arg0: tensor<?xindex>):
    %0 = "arith.constant"() <{value = 1 : index}> : () -> index
    %1 = "shape.reduce"(%arg0, %0) ({
    ^bb0(%arg1: index, %arg2: index, %arg3: index):
      %2 = "arith.muli"(%arg3, %arg2) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
      "shape.yield"() : () -> ()
    }) : (tensor<?xindex>, index) -> index
    "func.return"(%1) : (index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'shape.yield' op number of operands does not match number of results of its parent"#,
        }
    }
}

// phase 4 2c: gated placeholder
impl<'a> crate::VerifyOp<'a> for YieldOp<'a> {}
