#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `tosa.const_shape`: Constant Shape operator.
///
/// A node containing a constant shape.
///
/// Example:
///
/// ```mlir
/// // Generic form
/// %out = "tosa.const_shape"() {values = dense<0> : tensor<4xindex>} : () -> !tosa.shape<4>
/// ```
#[mlir::op(
    "tosa.const_shape",
    custom,
    format = " attr-dict `:` functional-type(, $output)",
    results(output),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        ConstantLike,
        TosaOp,
        TosaResolvableShapeOperands,
        TosaShapeOperator
    ),
    effects(),
    ods("values" = C::Elements {
        elem: Elem::Index,
        shape: None
    }),
    types("output" = Tp::Dialect("tosa.shape"))
)]
pub struct ConstShapeOp<'a> {
    pub values: Attribute<'a>,
    #[dtype(strip = "tosa.shape")]
    pub output: Type<'a>,
}

/// `tosa.const_shape %operands {attrs} : (types) -> results`, an enum by its case alone
impl<'a> crate::Parse<'a> for ConstShapeOp<'a> {
    fn parse<O: crate::Registry<'a>>(p: &mut crate::Parser<'a, '_, O>) -> crate::R<(Self, mlircontext::OperationState<'a>)> {
        let (operands, dict, _types, results) = super::read_any(p, <Self as mlircontext::Op>::SPEC.name)?;
        if operands.len() != 0 {
            return p.err("expected 0 operands");
        }
        if results.len() != 1 {
            return p.err("expected 1 result types");
        }
        let output = results[0].clone();
        let mut op = ConstShapeOp::default();
        let attrs = op.take_inherent(dict);
        let loc = p.opt_loc()?;
        Ok((op, ConstShapeOp::state(ConstShapeOpParts { output }.typed(p), attrs, loc)))
    }
}

impl<'a> crate::Print<'a> for ConstShapeOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        let parts = ConstShapeOp::parts(p.ssa(), op);
        let operands: Vec<ValueId> = Vec::<ValueId>::new();
        let types: Vec<Type<'a>> = Vec::<Type<'a>>::new();
        let results: Vec<Type<'a>> = [core::slice::from_ref(&parts.output)].concat();
        let (types, results): (Vec<&Type<'_>>, Vec<&Type<'_>>) = (types.iter().collect(), results.iter().collect());
        super::write_any(p, op, <Self as mlircontext::Op>::SPEC.name, &operands, &types, &results)
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept const_shape_accept_0 {
            input: r#"func.func @test_const_shape() -> !tosa.shape<4> {
  %cst = tosa.const_shape {values = dense<1> : tensor<4xindex>} : () -> !tosa.shape<4>
  return %cst : !tosa.shape<4>
}
"#,
            custom: r#"module {
  func.func @test_const_shape() -> !tosa.shape<4> {
    %0 = tosa.const_shape  {values = dense<1> : tensor<4xindex>} : () -> !tosa.shape<4>
    return %0 : !tosa.shape<4>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> !tosa.shape<4>, sym_name = "test_const_shape"}> ({
    %0 = "tosa.const_shape"() <{values = dense<1> : tensor<4xindex>}> : () -> !tosa.shape<4>
    "func.return"(%0) : (!tosa.shape<4>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept const_shape_accept_1 {
            input: r#"func.func @const_shape_empty() -> !tosa.shape<0> {
  %res = "tosa.const_shape"() <{values = dense<> : tensor<0xindex>}> : () -> !tosa.shape<0>
  return %res : !tosa.shape<0>
}
"#,
            custom: r#"module {
  func.func @const_shape_empty() -> !tosa.shape<0> {
    %0 = tosa.const_shape  {values = dense<> : tensor<0xindex>} : () -> !tosa.shape<0>
    return %0 : !tosa.shape<0>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> !tosa.shape<0>, sym_name = "const_shape_empty"}> ({
    %0 = "tosa.const_shape"() <{values = dense<> : tensor<0xindex>}> : () -> !tosa.shape<0>
    "func.return"(%0) : (!tosa.shape<0>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept const_shape_accept_2 {
            input: r#"func.func @test_exp2_shape() {
  %a = tosa.const_shape {values = dense<[5, 7, 10, 1]> : tensor<4xindex>} : () -> !tosa.shape<4>
  %b = tosa.exp2_shape %a : (!tosa.shape<4>) -> !tosa.shape<4>
  return
}
"#,
            custom: r#"module {
  func.func @test_exp2_shape() {
    %0 = tosa.const_shape  {values = dense<[5, 7, 10, 1]> : tensor<4xindex>} : () -> !tosa.shape<4>
    %1 = tosa.exp2_shape %0 : (!tosa.shape<4>) -> !tosa.shape<4>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "test_exp2_shape"}> ({
    %0 = "tosa.const_shape"() <{values = dense<[5, 7, 10, 1]> : tensor<4xindex>}> : () -> !tosa.shape<4>
    %1 = "tosa.exp2_shape"(%0) : (!tosa.shape<4>) -> !tosa.shape<4>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
