#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `memref.collapse_shape`: operation to produce a memref with a smaller rank.
///
/// The `memref.collapse_shape` op produces a new view with a smaller rank
/// whose sizes are a reassociation of the original `view`. The operation is
/// limited to such reassociations, where subsequent, contiguous dimensions are
/// collapsed into a single dimension. Such reassociations never require
/// additional allocs or copies.
///
/// Collapsing non-contiguous dimensions is undefined behavior. When a group of
/// dimensions can be statically proven to be non-contiguous, collapses of such
/// groups are rejected in the verifier on a best-effort basis. In the general
/// case, collapses of dynamically-sized dims with dynamic strides cannot be
/// proven to be contiguous or non-contiguous due to limitations in the memref
/// type.
///
/// A reassociation is defined as a continuous grouping of dimensions and is
/// represented with an array of DenseI64ArrayAttr attribute.
///
/// Note: Only the dimensions within a reassociation group must be contiguous.
/// The remaining dimensions may be non-contiguous.
///
/// The result memref type can be zero-ranked if the source memref type is
/// statically shaped with all dimensions being unit extent. In such a case, the
/// reassociation indices must be empty.
///
/// Examples:
///
/// ```mlir
/// // Dimension collapse (i, j) -> i' and k -> k'
/// %1 = memref.collapse_shape %0 [[0, 1], [2]] :
///     memref<?x?x?xf32, stride_spec> into memref<?x?xf32, stride_spec_2>
/// ```
///
/// For simplicity, this op may not be used to cast dynamicity of dimension
/// sizes and/or strides. I.e., a result dimension must be dynamic if and only
/// if at least one dimension in the corresponding reassociation group is
/// dynamic. Similarly, the stride of a result dimension must be dynamic if and
/// only if the corresponding start dimension in the source type is dynamic.
///
/// Note: This op currently assumes that the inner strides are of the
/// source/result layout map are the faster-varying ones.
#[mlir::op(
    "memref.collapse_shape",
    asm_name = "collapse_shape",
    format = "$src $reassociation attr-dict `:` type($src) `into` type($result)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    kinds(
        operands = [K::MemRef],
        results = [K::MemRef]
    ),
    types(
        "src" = Tp::And(&[
            Tp::MemRef,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "result" = Tp::And(&[
            Tp::MemRef,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ])
    )
)]
pub struct CollapseShapeOp<'a> {
    #[slot(src_ty)]
    pub src: ValueId,
    pub reassociation: Attribute<'a>,
    pub src_ty: Type<'a>,
    pub result: Type<'a>,
}


impl<'a> crate::ViewLikeOpInterface<'a> for CollapseShapeOp<'a> {
    // the source is operand 0, the view result 0
    fn get_view_source<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> crate::ValueId {
        ssa.operand(op, 0)
    }

    fn get_view_dest<O: crate::Registry<'a>>(&self, ssa: &mlircontext::SSA<'a, O>, op: mlircontext::OpId) -> crate::ValueId {
        ssa.result(op, 0)
    }
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept collapse_shape_accept_0 {
            input: r#"func.func @collapse_shape_fold_zero_dim(%arg0 : memref<1x1xf32>) -> memref<f32> {
  %0 = memref.collapse_shape %arg0 [] : memref<1x1xf32> into memref<f32>
  return %0 : memref<f32>
}
"#,
            custom: r#"module {
  func.func @collapse_shape_fold_zero_dim(%arg0: memref<1x1xf32>) -> memref<f32> {
    %collapse_shape = memref.collapse_shape %arg0 [] : memref<1x1xf32> into memref<f32>
    return %collapse_shape : memref<f32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<1x1xf32>) -> memref<f32>, sym_name = "collapse_shape_fold_zero_dim"}> ({
  ^bb0(%arg0: memref<1x1xf32>):
    %0 = "memref.collapse_shape"(%arg0) <{reassociation = []}> : (memref<1x1xf32>) -> memref<f32>
    "func.return"(%0) : (memref<f32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept collapse_shape_accept_1 {
            input: r#"func.func @collapse_shape_identity_fold(%arg0 : memref<5xi8>) -> memref<5xi8> {
  %0 = memref.collapse_shape %arg0 [[0]] : memref<5xi8> into memref<5xi8>
  return %0 : memref<5xi8>
}
"#,
            custom: r#"module {
  func.func @collapse_shape_identity_fold(%arg0: memref<5xi8>) -> memref<5xi8> {
    %collapse_shape = memref.collapse_shape %arg0 [[0]] : memref<5xi8> into memref<5xi8>
    return %collapse_shape : memref<5xi8>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<5xi8>) -> memref<5xi8>, sym_name = "collapse_shape_identity_fold"}> ({
  ^bb0(%arg0: memref<5xi8>):
    %0 = "memref.collapse_shape"(%arg0) <{reassociation = [[0]]}> : (memref<5xi8>) -> memref<5xi8>
    "func.return"(%0) : (memref<5xi8>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept collapse_shape_accept_2 {
            input: r#"func.func @collapse_shape_dynamic(%arg0 : memref<1x2x?xf32>) -> memref<1x?xf32> {
  %0 = memref.collapse_shape %arg0 [[0], [1, 2]]:  memref<1x2x?xf32> into memref<1x?xf32>
  return %0 : memref<1x?xf32>
}
"#,
            custom: r#"module {
  func.func @collapse_shape_dynamic(%arg0: memref<1x2x?xf32>) -> memref<1x?xf32> {
    %collapse_shape = memref.collapse_shape %arg0 [[0], [1, 2]] : memref<1x2x?xf32> into memref<1x?xf32>
    return %collapse_shape : memref<1x?xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<1x2x?xf32>) -> memref<1x?xf32>, sym_name = "collapse_shape_dynamic"}> ({
  ^bb0(%arg0: memref<1x2x?xf32>):
    %0 = "memref.collapse_shape"(%arg0) <{reassociation = [[0], [1, 2]]}> : (memref<1x2x?xf32>) -> memref<1x?xf32>
    "func.return"(%0) : (memref<1x?xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
