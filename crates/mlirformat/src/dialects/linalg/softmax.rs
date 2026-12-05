#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `linalg.softmax`: Softmax operator
///
/// linalg.softmax computes a numerically stable version of softmax.
///
/// For a given input tensor and a specified dimension `d`, compute:
///   1. the max `m` along that dimension `d`
///   2. f(x) = exp(x - m)
///   3. sum f(x) along dimension d to get l(x).
///   4. compute the final result f(x) / l(x).
///
/// This is an aggregate linalg operation that further reduces to a small DAG of
/// structured operations.
///
/// Warning: Regarding the tiling capabilities, the implementation doesn't
/// check that the provided dimensions make sense. This is the responsability
/// of the transformation calling the tiling to ensure that the provided
/// sizes for each dimension make sense with respect to the semantic of
/// softmax.
#[mlir::op(
    "linalg.softmax",
    format = "attr-dict `dimension` `(` $dimension `)` `ins` `(` $input `:` type($input) `)` `outs` `(` $output `:` type($output) `)` (`->` type($result)^)?",
    results(result),
    effects(custom),
    ods("dimension" = C::Int {
        width: 64,
        sign: Sign::Signless,
        min: None,
        cases: None
    }),
    types(
        "input" = Tp::And(&[
            Tp::Shaped,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "output" = Tp::And(&[
            Tp::Shaped,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "result" = Tp::And(&[
            Tp::RankedTensor,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ])
    )
)]
pub struct SoftmaxOp<'a> {
    #[slot(input_ty)]
    pub input: ValueId,
    #[slot(output_ty)]
    pub output: ValueId,
    #[attr(int = "i64")]
    pub dimension: Attribute<'a>,
    pub input_ty: Type<'a>,
    pub output_ty: Type<'a>,
    pub result: Vec<Type<'a>>,
}


impl<'a> crate::DestinationStyleOpInterface<'a> for SoftmaxOp<'a> {
    // the inits: operand group 1
    fn get_dps_inits_mutable<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> Vec<crate::Operand> {
        ssa.group_range(op, mlircontext::Part::Operands, 1).map(|i| (op, i)).collect()
    }
}


impl<'a> crate::MemoryEffectOpInterface<'a> for SoftmaxOp<'a> {
    /// `SoftmaxOp::getEffects` (LinalgOps.cpp): its memref inputs read, its memref inits read and written
    fn get_effects<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> alloc::vec::Vec<crate::EffectInstance> {
        use mlircontext::EffectKind;
        crate::interfaces::structured_effects(ssa, op, &crate::DestinationStyleOpInterface::get_dps_inits_mutable(self, ssa, op).into_iter().map(|(_, i)| i).collect::<alloc::vec::Vec<_>>(), true)
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept softmax_accept_0 {
            input: r#"func.func @softmax(%arg0: tensor<2x16x32xf32>) -> tensor<2x16x32xf32> {
  %0 = tensor.empty() : tensor<2x16x32xf32>
  %1 = linalg.softmax dimension(2) ins(%arg0 : tensor<2x16x32xf32>) outs(%0: tensor<2x16x32xf32>) -> tensor<2x16x32xf32>
  return %1 : tensor<2x16x32xf32>
}
"#,
            custom: r#"module {
  func.func @softmax(%arg0: tensor<2x16x32xf32>) -> tensor<2x16x32xf32> {
    %0 = tensor.empty() : tensor<2x16x32xf32>
    %1 = linalg.softmax dimension(2) ins(%arg0 : tensor<2x16x32xf32>) outs(%0 : tensor<2x16x32xf32>) -> tensor<2x16x32xf32>
    return %1 : tensor<2x16x32xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<2x16x32xf32>) -> tensor<2x16x32xf32>, sym_name = "softmax"}> ({
  ^bb0(%arg0: tensor<2x16x32xf32>):
    %0 = "tensor.empty"() : () -> tensor<2x16x32xf32>
    %1 = "linalg.softmax"(%arg0, %0) <{dimension = 2 : i64}> : (tensor<2x16x32xf32>, tensor<2x16x32xf32>) -> tensor<2x16x32xf32>
    "func.return"(%1) : (tensor<2x16x32xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept softmax_accept_1 {
            input: r#"func.func @bufferize_softmax(%arg0: tensor<2x16x32xf32>, %arg1: tensor<2x16x32xf32>) -> tensor<2x16x32xf32> {
  %1 = linalg.softmax dimension(2)
      ins(%arg0 : tensor<2x16x32xf32>)
      outs(%arg1: tensor<2x16x32xf32>) -> tensor<2x16x32xf32>
  return %1 : tensor<2x16x32xf32>
}
"#,
            custom: r#"module {
  func.func @bufferize_softmax(%arg0: tensor<2x16x32xf32>, %arg1: tensor<2x16x32xf32>) -> tensor<2x16x32xf32> {
    %0 = linalg.softmax dimension(2) ins(%arg0 : tensor<2x16x32xf32>) outs(%arg1 : tensor<2x16x32xf32>) -> tensor<2x16x32xf32>
    return %0 : tensor<2x16x32xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<2x16x32xf32>, tensor<2x16x32xf32>) -> tensor<2x16x32xf32>, sym_name = "bufferize_softmax"}> ({
  ^bb0(%arg0: tensor<2x16x32xf32>, %arg1: tensor<2x16x32xf32>):
    %0 = "linalg.softmax"(%arg0, %arg1) <{dimension = 2 : i64}> : (tensor<2x16x32xf32>, tensor<2x16x32xf32>) -> tensor<2x16x32xf32>
    "func.return"(%0) : (tensor<2x16x32xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept softmax_accept_2 {
            input: r#"func.func @dead_softmax(%arg0: tensor<16x64x256xf32>) -> tensor<16x64x256xf32> {
  %0 = tensor.empty() : tensor<16x64x256xf32>
  %1 = linalg.softmax dimension(1)
    ins(%arg0 : tensor<16x64x256xf32>) outs(%0 : tensor<16x64x256xf32>) -> tensor<16x64x256xf32>
  return %arg0 : tensor<16x64x256xf32>
}
"#,
            custom: r#"module {
  func.func @dead_softmax(%arg0: tensor<16x64x256xf32>) -> tensor<16x64x256xf32> {
    %0 = tensor.empty() : tensor<16x64x256xf32>
    %1 = linalg.softmax dimension(1) ins(%arg0 : tensor<16x64x256xf32>) outs(%0 : tensor<16x64x256xf32>) -> tensor<16x64x256xf32>
    return %arg0 : tensor<16x64x256xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (tensor<16x64x256xf32>) -> tensor<16x64x256xf32>, sym_name = "dead_softmax"}> ({
  ^bb0(%arg0: tensor<16x64x256xf32>):
    %0 = "tensor.empty"() : () -> tensor<16x64x256xf32>
    %1 = "linalg.softmax"(%arg0, %0) <{dimension = 1 : i64}> : (tensor<16x64x256xf32>, tensor<16x64x256xf32>) -> tensor<16x64x256xf32>
    "func.return"(%arg0) : (tensor<16x64x256xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept softmax_cover_0 {
            input: r#"func.func @softmax_memref(%arg0: memref<16x64x256xf32>, %arg1: memref<16x64x256xf32>) {
  linalg.softmax
    dimension(1) ins(%arg0 : memref<16x64x256xf32>) outs(%arg1 : memref<16x64x256xf32>)
  return
}
"#,
            custom: r#"module {
  func.func @softmax_memref(%arg0: memref<16x64x256xf32>, %arg1: memref<16x64x256xf32>) {
    linalg.softmax dimension(1) ins(%arg0 : memref<16x64x256xf32>) outs(%arg1 : memref<16x64x256xf32>)
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<16x64x256xf32>, memref<16x64x256xf32>) -> (), sym_name = "softmax_memref"}> ({
  ^bb0(%arg0: memref<16x64x256xf32>, %arg1: memref<16x64x256xf32>):
    "linalg.softmax"(%arg0, %arg1) <{dimension = 1 : i64}> : (memref<16x64x256xf32>, memref<16x64x256xf32>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
