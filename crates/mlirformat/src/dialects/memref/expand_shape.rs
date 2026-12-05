#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `memref.expand_shape`: operation to produce a memref with a higher rank.
///
/// The `memref.expand_shape` op produces a new view with a higher rank whose
/// sizes are a reassociation of the original `view`. The operation is limited
/// to such reassociations, where a dimension is expanded into one or multiple
/// contiguous dimensions. Such reassociations never require additional allocs
/// or copies.
///
/// A reassociation is defined as a grouping of dimensions and is represented
/// with an array of DenseI64ArrayAttr attributes.
///
/// Example:
///
/// ```mlir
/// %r = memref.expand_shape %0 [[0, 1], [2]] output_shape [%sz0, %sz1, 32]
///     : memref<?x32xf32> into memref<?x?x32xf32>
/// ```
///
/// If an op can be statically proven to be invalid (e.g, an expansion from
/// `memref<10xf32>` to `memref<2x6xf32>`), it is rejected by the verifier. If
/// it cannot statically be proven invalid (e.g., the full example above; it is
/// unclear whether the first source dimension is divisible by 5), the op is
/// accepted by the verifier. However, if the op is in fact invalid at runtime,
/// the behavior is undefined.
///
/// The source memref can be zero-ranked. In that case, the reassociation
/// indices must be empty and the result shape may only consist of unit
/// dimensions.
///
/// For simplicity, this op may not be used to cast dynamicity of dimension
/// sizes and/or strides. I.e., if and only if a source dimension is dynamic,
/// there must be a dynamic result dimension in the corresponding reassociation
/// group. Same for strides.
///
/// The representation for the output shape supports a partially-static
/// specification via attributes specified through the `static_output_shape`
/// argument. A special sentinel value `ShapedType::kDynamic` encodes that the
/// corresponding entry has a dynamic value. Both the number of SSA inputs in
/// `output_shape` and the number of `ShapedType::kDynamic` entries in
/// `static_output_shape` match the number of dynamic dimensions in the result
/// type.
///
/// Note: This op currently assumes that the inner strides are of the
/// source/result layout map are the faster-varying ones.
#[mlir::op(
    "memref.expand_shape",
    asm_name = "expand_shape",
    format = "$src $reassociation `output_shape` custom<DynamicIndexList>($output_shape, $static_output_shape) attr-dict `:` type($src) `into` type($result)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    ods("static_output_shape" = C::DenseArray {
        elem: Elem::Int(64),
        order: None,
        min: None
    }),
    kinds(results = [K::MemRef]),
    types(
        "src" = Tp::And(&[
            Tp::MemRef,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "output_shape" = Tp::Index,
        "result" = Tp::And(&[
            Tp::MemRef,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ])
    )
)]
pub struct ExpandShapeOp<'a> {
    #[slot(src_ty)]
    pub src: ValueId,
    #[slot(output_shape_ty)]
    pub output_shape: Vec<ValueId>,
    pub reassociation: Attribute<'a>,
    #[attr(dense = "i64")]
    pub static_output_shape: Attribute<'a>,
    pub src_ty: Type<'a>,
    #[dtype(is = index)]
    pub output_shape_ty: Type<'a>,
    pub result: Type<'a>,
}


impl<'a> crate::ViewLikeOpInterface<'a> for ExpandShapeOp<'a> {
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
        accept expand_shape_accept_0 {
            input: r#"func.func @expand_shape_zero_dim(%arg0 : memref<f32>) -> memref<1x1xf32> {
  %0 = memref.expand_shape %arg0 [] output_shape [1, 1] : memref<f32> into memref<1x1xf32>
  return %0 : memref<1x1xf32>
}
"#,
            custom: r#"module {
  func.func @expand_shape_zero_dim(%arg0: memref<f32>) -> memref<1x1xf32> {
    %expand_shape = memref.expand_shape %arg0 [] output_shape [1, 1] : memref<f32> into memref<1x1xf32>
    return %expand_shape : memref<1x1xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<f32>) -> memref<1x1xf32>, sym_name = "expand_shape_zero_dim"}> ({
  ^bb0(%arg0: memref<f32>):
    %0 = "memref.expand_shape"(%arg0) <{reassociation = [], static_output_shape = array<i64: 1, 1>}> : (memref<f32>) -> memref<1x1xf32>
    "func.return"(%0) : (memref<1x1xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept expand_shape_accept_1 {
            input: r#"func.func @expand_shape(%m: memref<?xf32>, %sz0: index) -> memref<?x5xf32> {
  %0 = memref.expand_shape %m [[0, 1]] output_shape [%sz0, 5] : memref<?xf32> into memref<?x5xf32>
  return %0 : memref<?x5xf32>
}
"#,
            custom: r#"module {
  func.func @expand_shape(%arg0: memref<?xf32>, %arg1: index) -> memref<?x5xf32> {
    %expand_shape = memref.expand_shape %arg0 [[0, 1]] output_shape [%arg1, 5] : memref<?xf32> into memref<?x5xf32>
    return %expand_shape : memref<?x5xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<?xf32>, index) -> memref<?x5xf32>, sym_name = "expand_shape"}> ({
  ^bb0(%arg0: memref<?xf32>, %arg1: index):
    %0 = "memref.expand_shape"(%arg0, %arg1) <{reassociation = [[0, 1]], static_output_shape = array<i64: -9223372036854775808, 5>}> : (memref<?xf32>, index) -> memref<?x5xf32>
    "func.return"(%0) : (memref<?x5xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept expand_shape_accept_2 {
            input: r#"func.func @expand_shape_identity_fold(%arg0 : memref<5x4xi8>) -> memref<5x4xi8> {
  %0 = memref.expand_shape %arg0 [[0], [1]] output_shape [5, 4] : memref<5x4xi8> into memref<5x4xi8>
  return %0 : memref<5x4xi8>
}
"#,
            custom: r#"module {
  func.func @expand_shape_identity_fold(%arg0: memref<5x4xi8>) -> memref<5x4xi8> {
    %expand_shape = memref.expand_shape %arg0 [[0], [1]] output_shape [5, 4] : memref<5x4xi8> into memref<5x4xi8>
    return %expand_shape : memref<5x4xi8>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<5x4xi8>) -> memref<5x4xi8>, sym_name = "expand_shape_identity_fold"}> ({
  ^bb0(%arg0: memref<5x4xi8>):
    %0 = "memref.expand_shape"(%arg0) <{reassociation = [[0], [1]], static_output_shape = array<i64: 5, 4>}> : (memref<5x4xi8>) -> memref<5x4xi8>
    "func.return"(%0) : (memref<5x4xi8>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
