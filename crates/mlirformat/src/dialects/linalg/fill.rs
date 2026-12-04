#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

#[doc = "`linalg.fill`（OpDSL）。"]
#[mlir::op("linalg.fill", custom, results(result_tensors), types("inputs" = Tp::Not(&Tp::Token), "outputs" = Tp::And(&[Tp::Shaped, Tp::Elem(&Tp::Not(&Tp::Token))]), "result_tensors" = Tp::And(&[Tp::RankedTensor, Tp::Elem(&Tp::Not(&Tp::Token))])))]
pub struct Fill<'a> {
    #[slot(inputs_ty)]
    pub inputs: Vec<ValueId>,
    #[slot(outputs_ty)]
    pub outputs: Vec<ValueId>,
    pub region: RegionId,
    pub inputs_ty: Vec<Type<'a>>,
    pub outputs_ty: Vec<Type<'a>>,
    pub result_tensors: Vec<Type<'a>>,
}

impl Print for Fill<'_> {
    #[inline]
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        p.op_name(Self::spec().name)?;
        Named::print(p, &[], &self.attrs, (&self.inputs, &self.inputs_ty),
                (&self.outputs, &self.outputs_ty), &self.result_tensors,
                &[])?;
        p.loc(&self.loc)
    }
}

impl Parse for Fill<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        #[allow(unused_mut, reason = "没有固有属性的 op 不从字典里拿")]
        let mut n = Named::parse(p)?;
        let all = n.attrs.clone();
        let Some(region) =
            n.region(p, &all, &[],
                &[Scalar::Arg(0)]) else {
                return p.err("linalg.fill: the region builder cannot build a body for these types");
            };
        let op =
            Fill {
                inputs: n.inputs,
                outputs: n.outputs,
                region,
                inputs_ty: n.inputs_ty,
                outputs_ty: n.outputs_ty,
                result_tensors: n.results,
                attrs: n.attrs,
                loc: p.opt_loc()?,
            };
        Self::owned(op, p)
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept fill_accept_0 {
            input: r#"func.func @generalize_fill_2d(%value: f32, %O: memref<16x32xf32>) {
  linalg.fill ins(%value: f32) outs(%O : memref<16x32xf32>)
  return
}
"#,
            custom: r#"module {
  func.func @generalize_fill_2d(%arg0: f32, %arg1: memref<16x32xf32>) {
    linalg.fill ins(%arg0 : f32) outs(%arg1 : memref<16x32xf32>)
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32, memref<16x32xf32>) -> (), sym_name = "generalize_fill_2d"}> ({
  ^bb0(%arg0: f32, %arg1: memref<16x32xf32>):
    "linalg.fill"(%arg0, %arg1) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg2: f32, %arg3: f32):
      "linalg.yield"(%arg2) : (f32) -> ()
    }) : (f32, memref<16x32xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept fill_accept_1 {
            input: r#"func.func @generalize_fill(%output: memref<?x?xf32>, %value : f32) {
  linalg.fill ins(%value : f32) outs(%output : memref<?x?xf32>)
  return
}
"#,
            custom: r#"module {
  func.func @generalize_fill(%arg0: memref<?x?xf32>, %arg1: f32) {
    linalg.fill ins(%arg1 : f32) outs(%arg0 : memref<?x?xf32>)
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<?x?xf32>, f32) -> (), sym_name = "generalize_fill"}> ({
  ^bb0(%arg0: memref<?x?xf32>, %arg1: f32):
    "linalg.fill"(%arg1, %arg0) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg2: f32, %arg3: f32):
      "linalg.yield"(%arg2) : (f32) -> ()
    }) : (f32, memref<?x?xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept fill_accept_2 {
            input: r#"func.func @fill_view(%arg0: memref<?xf32, strided<[1], offset: ?>>, %arg1: f32) {
  linalg.fill ins(%arg1 : f32) outs(%arg0 : memref<?xf32, strided<[1], offset: ?>>)
  return
}
"#,
            custom: r#"module {
  func.func @fill_view(%arg0: memref<?xf32, strided<[1], offset: ?>>, %arg1: f32) {
    linalg.fill ins(%arg1 : f32) outs(%arg0 : memref<?xf32, strided<[1], offset: ?>>)
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<?xf32, strided<[1], offset: ?>>, f32) -> (), sym_name = "fill_view"}> ({
  ^bb0(%arg0: memref<?xf32, strided<[1], offset: ?>>, %arg1: f32):
    "linalg.fill"(%arg1, %arg0) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg2: f32, %arg3: f32):
      "linalg.yield"(%arg2) : (f32) -> ()
    }) : (f32, memref<?xf32, strided<[1], offset: ?>>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept fill_cover_0 {
            input: r#"func.func @generalize_fill_0d(%value: f32, %O: tensor<f32>) -> tensor<f32> {
  %0 = linalg.fill ins(%value: f32) outs(%O : tensor<f32>) -> tensor<f32>
  return %0: tensor<f32>
}
"#,
            custom: r#"module {
  func.func @generalize_fill_0d(%arg0: f32, %arg1: tensor<f32>) -> tensor<f32> {
    %0 = linalg.fill ins(%arg0 : f32) outs(%arg1 : tensor<f32>) -> tensor<f32>
    return %0 : tensor<f32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32, tensor<f32>) -> tensor<f32>, sym_name = "generalize_fill_0d"}> ({
  ^bb0(%arg0: f32, %arg1: tensor<f32>):
    %0 = "linalg.fill"(%arg0, %arg1) <{operandSegmentSizes = array<i32: 1, 1>}> ({
    ^bb0(%arg2: f32, %arg3: f32):
      "linalg.yield"(%arg2) : (f32) -> ()
    }) : (f32, tensor<f32>) -> tensor<f32>
    "func.return"(%0) : (tensor<f32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        reject_verify fill_cover_1 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32, memref<16x32xf32>) -> (), sym_name = "generalize_fill_2d"}> ({
  ^bb0(%arg0: f32, %arg1: memref<16x32xf32>):
    "linalg.fill"(%arg1) <{operandSegmentSizes = array<i32: 0, 1>}> ({
    ^bb0(%arg2: f32, %arg3: f32):
      "linalg.yield"(%arg2) : (f32) -> ()
    }) : (memref<16x32xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"expected op with 1 input and 1 output"#,
        }
        reject_verify fill_cover_2 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32, memref<16x32xf32>) -> (), sym_name = "generalize_fill_2d"}> ({
  ^bb0(%arg0: f32, %arg1: memref<16x32xf32>):
    "linalg.fill"(%arg0) <{operandSegmentSizes = array<i32: 1, 0>}> ({
    ^bb0(%arg2: f32, %arg3: f32):
      "linalg.yield"(%arg2) : (f32) -> ()
    }) : (f32) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            error: r#"expected op with 1 input and 1 output"#,
        }
    }
}
