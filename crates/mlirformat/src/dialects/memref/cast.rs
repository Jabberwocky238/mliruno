#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `memref.cast`: memref cast operation
///
/// The `memref.cast` operation converts a memref from one type to an equivalent
/// type with a compatible shape. The source and destination types are
/// compatible if:
///
/// a. Both are ranked memref types with the same element type, address space,
/// and rank and:
///   1. Both have the same layout or both have compatible strided layouts.
///   2. The individual sizes (resp. offset and strides in the case of strided
///      memrefs) may convert constant dimensions to dynamic dimensions and
///      vice-versa.
///
/// If the cast converts any dimensions from an unknown to a known size, then it
/// acts as an assertion that fails at runtime if the dynamic dimensions
/// disagree with resultant destination size.
///
/// Example:
///
/// ```mlir
/// // Assert that the input dynamic shape matches the destination static shape.
/// %2 = memref.cast %1 : memref<?x?xf32> to memref<4x4xf32>
/// // Erase static shape information, replacing it with dynamic information.
/// %3 = memref.cast %1 : memref<4xf32> to memref<?xf32>
///
/// // The same holds true for offsets and strides.
///
/// // Assert that the input dynamic shape matches the destination static stride.
/// %4 = memref.cast %1 : memref<12x4xf32, strided<[?, ?], offset: ?>> to
///                       memref<12x4xf32, strided<[4, 1], offset: 5>>
/// // Erase static offset and stride information, replacing it with
/// // dynamic information.
/// %5 = memref.cast %1 : memref<12x4xf32, strided<[4, 1], offset: 5>> to
///                       memref<12x4xf32, strided<[?, ?], offset: ?>>
/// ```
///
/// b. Either or both memref types are unranked with the same element type, and
/// address space.
///
/// Example:
///
/// ```mlir
/// // Cast to concrete shape.
/// %4 = memref.cast %1 : memref<*xf32> to memref<4x?xf32>
///
/// // Erase rank information.
/// %5 = memref.cast %1 : memref<4x?xf32> to memref<*xf32>
/// ```
#[mlir::op(
    "memref.cast",
    asm_name = "cast",
    format = "$source attr-dict `:` type($source) `to` type($dest)",
    results(dest),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        MemRefsNormalizable,
        SameOperandsAndResultShape
    ),
    effects(),
    kinds(
        operands = [K::MemRef],
        results = [K::MemRef]
    ),
    types(
        "source" = Tp::And(&[
            Tp::BaseMemRef,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "dest" = Tp::And(&[
            Tp::BaseMemRef,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ])
    )
)]
pub struct CastOp<'a> {
    #[slot(source_ty)]
    pub source: ValueId,
    pub source_ty: Type<'a>,
    pub dest: Type<'a>,
}


impl<'a> crate::CastOpInterface<'a> for CastOp<'a> {
    fn are_cast_compatible<O: crate::Registry<'a>>(&self, _: &mlircontext::SSA<'a, O>, _: mlircontext::OpId, inputs: &[Type<'a>], outputs: &[Type<'a>]) -> bool {
        crate::cast_shaped(inputs, outputs, mlircontext::ShapedKind::MemRef, true)
    }
}


impl<'a> crate::ViewLikeOpInterface<'a> for CastOp<'a> {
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
        accept cast_accept_0 {
            input: r#"func.func @memref_cast_unranked_to_ranked(%arg : memref<*xf32>) {
  %0 = memref.cast %arg : memref<*xf32> to memref<?x?x10x2xf32>
  return
}
"#,
            custom: r#"module {
  func.func @memref_cast_unranked_to_ranked(%arg0: memref<*xf32>) {
    %cast = memref.cast %arg0 : memref<*xf32> to memref<?x?x10x2xf32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<*xf32>) -> (), sym_name = "memref_cast_unranked_to_ranked"}> ({
  ^bb0(%arg0: memref<*xf32>):
    %0 = "memref.cast"(%arg0) : (memref<*xf32>) -> memref<?x?x10x2xf32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept cast_accept_1 {
            input: r#"func.func @memref_cast_mixed_to_mixed(%mixed : memref<42x?xf32>) {
  %0 = memref.cast %mixed : memref<42x?xf32> to memref<?x1xf32>
  return
}
"#,
            custom: r#"module {
  func.func @memref_cast_mixed_to_mixed(%arg0: memref<42x?xf32>) {
    %cast = memref.cast %arg0 : memref<42x?xf32> to memref<?x1xf32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<42x?xf32>) -> (), sym_name = "memref_cast_mixed_to_mixed"}> ({
  ^bb0(%arg0: memref<42x?xf32>):
    %0 = "memref.cast"(%arg0) : (memref<42x?xf32>) -> memref<?x1xf32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept cast_accept_2 {
            input: r#"func.func @memref_cast_mixed_to_dynamic(%mixed : memref<42x?xf32>) {
  %0 = memref.cast %mixed : memref<42x?xf32> to memref<?x?xf32>
  return
}
"#,
            custom: r#"module {
  func.func @memref_cast_mixed_to_dynamic(%arg0: memref<42x?xf32>) {
    %cast = memref.cast %arg0 : memref<42x?xf32> to memref<?x?xf32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<42x?xf32>) -> (), sym_name = "memref_cast_mixed_to_dynamic"}> ({
  ^bb0(%arg0: memref<42x?xf32>):
    %0 = "memref.cast"(%arg0) : (memref<42x?xf32>) -> memref<?x?xf32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
