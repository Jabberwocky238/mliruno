#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `ml_program.output`: Outputs values from a subgraph function
///
/// The `output` operation terminates a subgraph by yielding values
/// to the caller.
/// The operation takes variable number of operands and produces no results.
/// The operand number and types must match the signature of the function
/// that contains the operation.
#[mlir::op(
    "ml_program.output",
    verifier,
    format = "attr-dict ($operands^ `:` type($operands))?",
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        HasParent = [SubgraphOp],
        IsTerminator,
        ReturnLike
    ),
    effects(),
    types("operands" = Tp::Not(&Tp::Token))
)]
pub struct OutputOp<'a> {
    #[slot(operands_ty)]
    pub operands: Vec<ValueId>,
    pub operands_ty: Vec<Type<'a>>,
}

impl<'a> crate::VerifyOp<'a> for OutputOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let ssa = v.ssa();
            let Some(&f) = v.parents().first() else { return Ok(()) };
            let Some(crate::Attribute::Type(crate::Type::Function(ft))) = ssa.op(f).prop("function_type") else { return Ok(()) };
            if ft.results.len() != ssa.operands(op).len() {
                let name = match ssa.op(f).prop("sym_name") {
                    Some(crate::Attribute::Str { lit, .. }) => alloc::string::String::from(lit.trim_matches('"')),
                    _ => alloc::string::String::new(),
                };
                return Err(alloc::format!("has {} operands, but enclosing function (@{name}) outputs {}", ssa.operands(op).len(), ft.results.len()));
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept output_doc {
            input: r#"ml_program.subgraph private @some_extern(i32) -> i32
ml_program.subgraph @compute(%arg0 : i32) -> i32 {
  ml_program.output %arg0 : i32
}
"#,
            custom: r#"module {
  ml_program.subgraph private @some_extern(i32) -> i32
  ml_program.subgraph @compute(%arg0: i32) -> i32 {
    ml_program.output %arg0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "ml_program.subgraph"() <{function_type = (i32) -> i32, sym_name = "some_extern", sym_visibility = "private"}> ({
  }) : () -> ()
  "ml_program.subgraph"() <{function_type = (i32) -> i32, sym_name = "compute"}> ({
  ^bb0(%arg0: i32):
    "ml_program.output"(%arg0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify output_cover_0 {
            input: r#""builtin.module"() ({
  "ml_program.subgraph"() <{function_type = (i32) -> i32, sym_name = "some_extern", sym_visibility = "private"}> ({
  }) : () -> ()
  "ml_program.subgraph"() <{function_type = (i32) -> i32, sym_name = "compute"}> ({
  ^bb0(%arg0: i32):
    "ml_program.output"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'ml_program.output' op has 0 operands, but enclosing function (@compute) outputs 1"#,
        }
    }
}
