#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;
use crate::Registry;
use mlircontext::OperationState;

#[mlir::op(
    "linalg.yield",
    custom,
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        IsTerminator,
        ReturnLike
    ),
    effects(),
    types("values" = Tp::Not(&Tp::Token))
)]
pub struct Yield<'a> {
    #[slot(values_ty)]
    pub values: Vec<ValueId>,
    pub values_ty: Vec<Type<'a>>,
}

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
impl Print for Yield<'_> {
    fn print<'a, O: crate::Registry<'a>>(&self, p: &mut Printer<'_, '_, 'a, O>) -> fmt::Result {
        p.op_name(Self::spec().name)?;
        if !self.values.is_empty() {
            let ids = p.ids();
            write!(p, " {}", ids.vs(&self.values, ", "))?;
        }
        p.attr_dict("", &self.attrs, &[])?;
        if !self.values.is_empty() {
            write!(p, " : {}", Sep(&self.values_ty, ", "))?;
        }
        p.loc(&self.loc)
    }
}

// phase 4 2c: gated, a placeholder (the generic form) until its Print is on the SSA
impl<'a> crate::Print<'a> for Yield<'a> {
    fn print<O: crate::Registry<'a>>(&self, op: mlircontext::OpId, p: &mut crate::Printer<'_, '_, 'a, O>) -> core::fmt::Result {
        p.generic(op)
    }
}

impl<'a> Parse<'a> for Yield<'a> {
    fn parse<O: Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(Self, OperationState<'a>)> {
        let mut values = Vec::new();
        if p.at(b'%') {
            values.push(p.value()?);
            while p.eat(",") {
                values.push(p.value()?);
            }
        }
        let attrs = p.opt_dict()?;
        let values_ty = if values.is_empty() { Vec::new() } else {
            p.expect(":")?;
            let mut ts = alloc::vec![p.ty()?];
            while p.eat(",") {
                ts.push(p.ty()?);
            }
            ts
        };
        let (__values, __values_ty, __attrs, __loc,) = (values, values_ty, attrs, p.opt_loc()?,);
        let op = Yield { ..Default::default() };
        let state = Yield::state(YieldParts { values: __values, values_ty: __values_ty }.typed(p), __attrs, __loc);
        Ok((op, state))
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept yield_accept_0 {
            input: r#"func.func @map_no_inputs(%init: tensor<64xf32>) -> tensor<64xf32> {
   %add = linalg.map
      outs(%init:tensor<64xf32>)
      (%out: f32) {
        %0 = arith.constant 0.0: f32
        linalg.yield %0: f32
      }
  func.return %add : tensor<64xf32>
}
"#,
            custom: r#"module {
  func.func @map_no_inputs(%arg0: tensor<64xf32>) -> tensor<64xf32> {
    %mapped = linalg.map outs(%arg0 : tensor<64xf32>)
      (%init: f32) {
        %cst = arith.constant 0.000000e+00 : f32
        linalg.yield %cst : f32
      }
    return %mapped : tensor<64xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<64xf32>) -> tensor<64xf32>, sym_name = "map_no_inputs"}> ({
  ^bb0(%arg0: tensor<64xf32>):
    %0 = "linalg.map"(%arg0) ({
    ^bb0(%arg1: f32):
      %1 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
      "linalg.yield"(%1) : (f32) -> ()
    }) : (tensor<64xf32>) -> tensor<64xf32>
    "func.return"(%0) : (tensor<64xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept yield_accept_1 {
            input: r#"func.func @map_unary_memref(%input: memref<64xf32>, %init: memref<64xf32>) {
   linalg.map
      ins(%input:memref<64xf32>)
      outs(%init:memref<64xf32>)
      (%input_elem: f32, %out: f32) {
        %0 = math.absf %input_elem: f32
        linalg.yield %0: f32
      }
  func.return
}
"#,
            custom: r#"module {
  func.func @map_unary_memref(%arg0: memref<64xf32>, %arg1: memref<64xf32>) {
    linalg.map { math.absf } ins(%arg0 : memref<64xf32>) outs(%arg1 : memref<64xf32>)
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<64xf32>, memref<64xf32>) -> (), sym_name = "map_unary_memref"}> ({
  ^bb0(%arg0: memref<64xf32>, %arg1: memref<64xf32>):
    "linalg.map"(%arg0, %arg1) ({
    ^bb0(%arg2: f32, %arg3: f32):
      %0 = "math.absf"(%arg2) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      "linalg.yield"(%0) : (f32) -> ()
    }) : (memref<64xf32>, memref<64xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept yield_accept_2 {
            input: r#"func.func @recursive_effect(%arg : tensor<1xf32>) {
  %init = arith.constant dense<0.0> : tensor<1xf32>
  %mapped = linalg.map ins(%arg:tensor<1xf32>) outs(%init :tensor<1xf32>)
            (%in : f32, %out: f32) {
              vector.print %in : f32
              linalg.yield %in : f32
            }
  func.return
}
"#,
            custom: r#"module {
  func.func @recursive_effect(%arg0: tensor<1xf32>) {
    %cst = arith.constant dense<0.000000e+00> : tensor<1xf32>
    %mapped = linalg.map ins(%arg0 : tensor<1xf32>) outs(%cst : tensor<1xf32>)
      (%in: f32, %init: f32) {
        vector.print %in : f32
        linalg.yield %in : f32
      }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<1xf32>) -> (), sym_name = "recursive_effect"}> ({
  ^bb0(%arg0: tensor<1xf32>):
    %0 = "arith.constant"() <{value = dense<0.000000e+00> : tensor<1xf32>}> : () -> tensor<1xf32>
    %1 = "linalg.map"(%arg0, %0) ({
    ^bb0(%arg1: f32, %arg2: f32):
      "vector.print"(%arg1) <{punctuation = #vector.punctuation<newline>}> : (f32) -> ()
      "linalg.yield"(%arg1) : (f32) -> ()
    }) : (tensor<1xf32>, tensor<1xf32>) -> tensor<1xf32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify yield_cover_0 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<64xf32>) -> tensor<64xf32>, sym_name = "map_no_inputs"}> ({
  ^bb0(%arg0: tensor<64xf32>):
    %0 = "linalg.map"(%arg0) ({
    ^bb0(%arg1: f32):
      %1 = "arith.constant"() <{value = 0.000000e+00 : f32}> : () -> f32
      "linalg.yield"() : () -> ()
    }) : (tensor<64xf32>) -> tensor<64xf32>
    "func.return"(%0) : (tensor<64xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"'linalg.yield' op expected number of yield values (0) to match the number of inits / outs operands of the enclosing LinalgOp (1)"#,
        }
    }
}
