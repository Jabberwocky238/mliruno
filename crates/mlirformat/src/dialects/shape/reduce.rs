#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use crate::Registry;
use mlircontext::OperationState;
use alloc::format;

/// `shape.reduce(%shape, %a, %b) : t -> (u, v) { ^bb0(..): .. } {attrs}` (Shape.cpp): the init
/// values the result types, `, ` after the shape even with none
#[mlir::op(
    "shape.reduce",
    custom,
    results(result),
    traits(
        SingleBlock,
        SingleBlockImplicitTerminator = crate::dialects::shape::YieldOp
    ),
    types(
        "shape" = Tp::Or(&[
            Tp::Dialect("shape.shape"),
            Tp::And(&[
                Tp::RankedTensor,
                Tp::HasRank,
                Tp::Rank(
                    Cmp::Eq,
                    1
                ),
                Tp::Elem(&Tp::Index)
            ])
        ]),
        "initVals" = Tp::Not(&Tp::Token),
        "result" = Tp::Not(&Tp::Token)
    ),
    verifier
)]
pub struct ReduceOp<'a> {
    #[slot(shape_ty)]
    pub shape: ValueId,
    #[slot(init_vals_ty, name = "initVals")]
    pub init_vals: Vec<ValueId>,
    pub region: RegionId,
    pub shape_ty: Type<'a>,
    pub init_vals_ty: Vec<Type<'a>>,
    pub result: Vec<Type<'a>>,
}

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
impl Print for ReduceOp<'_> {
    fn print<'a, O: crate::Registry<'a>>(&self, p: &mut Printer<'_, '_, 'a, O>) -> fmt::Result {
        p.op_name(Self::spec().name)?;
        p.write_char('(')?;
        p.value(self.shape)?;
        p.write_str(", ")?;
        p.values(&self.init_vals, ", ")?;
        write!(p, ") : {}", self.shape_ty)?;
        if !self.result.is_empty() {
            p.write_str(" -> ")?;
            p.arrow_types(&self.result)?;
        }
        p.write_char(' ')?;
        p.region(self.region, true)?;
        p.attr_dict("", &self.attrs, &[])?;
        p.loc(&self.loc)
    }
}

// phase 4 2c: gated, a placeholder (the generic form) until its Print is on the SSA
impl<'a> crate::Print<'a> for ReduceOp<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        p.generic(op)
    }
}

impl<'a> Parse<'a> for ReduceOp<'a> {
    fn parse<O: Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(Self, OperationState<'a>)> {
        p.expect("(")?;
        let shape = p.value()?;
        let mut init_vals = Vec::new();
        while p.eat(",") {
            if p.at(b')') {
                break;
            }
            init_vals.push(p.value()?);
        }
        p.expect(")")?;
        p.expect(":")?;
        let shape_ty = p.ty()?;
        let result = if p.eat("->") { p.arrow_types()? } else { Vec::new() };
        if result.len() != init_vals.len() {
            return p.err(alloc::format!("{} operands present, but expected {}", init_vals.len(), result.len()));
        }
        let region = p.region()?;
        let attrs = p.opt_dict()?;
        let (__shape, __init_vals, __region, __shape_ty, __init_vals_ty, __result, __attrs, __loc,) = (shape, init_vals, region, shape_ty, result.clone(), result, attrs, p.opt_loc()?,);
        let op = ReduceOp { ..Default::default() };
        let state = ReduceOp::state(p, ReduceOpParts { shape: __shape, init_vals: __init_vals, region: __region, shape_ty: __shape_ty, init_vals_ty: __init_vals_ty, result: __result }, __attrs, __loc);
        Ok((op, state))
    }
}

#[cfg(any())] // phase 4 2c: gated
impl<'a> crate::VerifyOp<'a> for ReduceOp<'a> {
    fn verify<O: crate::Registry<'a>>(&self, cx: &crate::VerifyCx<'_, 'a, O>, op: mlircontext::OpId) -> Result<(), crate::Invalid> {
        cx.check(|v, op| {
            let (Some(ir), Some(r)) = (Some(v.ssa()), v.ssa().regions(op).first()) else { return Ok(()) };
            let n = v.ssa().operands(op).len() + 1;
            if let Some(b) = ir.blocks(*r).first()
                && ir.node(*b).args.len() != n
            {
                return Err(format!("ReduceOp body is expected to have {n} arguments"));
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept reduce_accept_0 {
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
        reject_verify reduce_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<?xindex>) -> tensor<3xindex>, sym_name = "to_extent_tensor"}> ({
  ^bb0(%arg4: tensor<?xindex>):
    %3 = "shape.to_extent_tensor"(%arg4) : (tensor<?xindex>) -> tensor<3xindex>
    "func.return"(%3) : (tensor<3xindex>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?xindex>) -> index, sym_name = "shape_reduce"}> ({
  ^bb0(%arg0: tensor<?xindex>):
    %0 = "arith.constant"() <{value = 1 : index}> : () -> index
    %1 = "shape.reduce"(%arg0) ({
    ^bb0(%arg1: index, %arg2: index, %arg3: index):
      %2 = "arith.muli"(%arg3, %arg2) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
      "shape.yield"(%2) : (index) -> ()
    }) : (tensor<?xindex>) -> index
    "func.return"(%1) : (index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'shape.reduce' op ReduceOp body is expected to have 2 arguments"#,
        }
        accept reduce_variant5_hand_cover_0 {
            input: r#"func.func @f(%s: !shape.shape) {
  "shape.reduce"(%s) ({
  ^bb0(%i: index, %e: !shape.size):
    "shape.yield"() : () -> ()
  }) : (!shape.shape) -> ()
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: !shape.shape) {
    shape.reduce(%arg0, ) : !shape.shape {
    ^bb0(%arg1: index, %arg2: !shape.size):
      shape.yield
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (!shape.shape) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: !shape.shape):
    "shape.reduce"(%arg0) ({
    ^bb0(%arg1: index, %arg2: !shape.size):
      "shape.yield"() : () -> ()
    }) : (!shape.shape) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}

// phase 4 2c: gated placeholder
impl<'a> crate::VerifyOp<'a> for ReduceOp<'a> {}
