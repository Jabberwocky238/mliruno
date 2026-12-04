#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `memref.extract_aligned_pointer_as_index`: Extracts a memref's underlying aligned pointer as an index
///
/// Extracts the underlying aligned pointer as an index.
///
/// This operation is useful for lowering to lower-level dialects while still
/// avoiding the need to define a pointer type in higher-level dialects such as
/// the memref dialect.
///
/// This operation is intended solely as step during lowering, it has no side
/// effects. A reverse operation that creates a memref from an index interpreted
/// as a pointer is explicitly discouraged.
///
/// Example:
///
/// ```text
///   %0 = memref.extract_aligned_pointer_as_index %arg : memref<4x4xf32> -> index
///   %1 = arith.index_cast %0 : index to i64
///   %2 = llvm.inttoptr %1 : i64 to !llvm.ptr
///   call @foo(%2) : (!llvm.ptr) ->()
/// ```
#[mlir::op(
    "memref.extract_aligned_pointer_as_index",
    asm_name = "intptr",
    format = "$source `:` type($source) `->` qualified(type($aligned_pointer)) attr-dict",
    results(aligned_pointer),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    kinds(
        operands = [K::MemRef],
        results = [K::Index]
    ),
    types(
        "source" = Tp::And(&[
            Tp::BaseMemRef,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "aligned_pointer" = Tp::Index
    )
)]
pub struct ExtractAlignedPointerAsIndexOp<'a> {
    #[slot(source_ty)]
    pub source: ValueId,
    pub source_ty: Type<'a>,
    #[dtype(is = index)]
    pub aligned_pointer: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept extract_aligned_pointer_as_index_accept_0 {
            input: r#"func.func @extract_aligned_pointer_as_index(%m: memref<?xf32>) -> index {
  %0 = memref.extract_aligned_pointer_as_index %m: memref<?xf32> -> index

  return %0: index
}
"#,
            custom: r#"module {
  func.func @extract_aligned_pointer_as_index(%arg0: memref<?xf32>) -> index {
    %intptr = memref.extract_aligned_pointer_as_index %arg0 : memref<?xf32> -> index
    return %intptr : index
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<?xf32>) -> index, sym_name = "extract_aligned_pointer_as_index"}> ({
  ^bb0(%arg0: memref<?xf32>):
    %0 = "memref.extract_aligned_pointer_as_index"(%arg0) : (memref<?xf32>) -> index
    "func.return"(%0) : (index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept extract_aligned_pointer_as_index_accept_1 {
            input: r#"func.func @extract_aligned_pointer_as_index_unranked(%m: memref<*xf32>) -> index {
  %0 = memref.extract_aligned_pointer_as_index %m: memref<*xf32> -> index

  return %0: index
}
"#,
            custom: r#"module {
  func.func @extract_aligned_pointer_as_index_unranked(%arg0: memref<*xf32>) -> index {
    %intptr = memref.extract_aligned_pointer_as_index %arg0 : memref<*xf32> -> index
    return %intptr : index
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<*xf32>) -> index, sym_name = "extract_aligned_pointer_as_index_unranked"}> ({
  ^bb0(%arg0: memref<*xf32>):
    %0 = "memref.extract_aligned_pointer_as_index"(%arg0) : (memref<*xf32>) -> index
    "func.return"(%0) : (index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept extract_aligned_pointer_as_index_accept_2 {
            input: r#"func.func @extract_aligned_pointer_as_index(%arg0: memref<f32>) -> index {
  %c = memref.subview %arg0[] [] [] : memref<f32> to memref<f32>
  %r = memref.extract_aligned_pointer_as_index %arg0: memref<f32> -> index
  return %r : index
}
"#,
            custom: r#"module {
  func.func @extract_aligned_pointer_as_index(%arg0: memref<f32>) -> index {
    %subview = memref.subview %arg0[] [] [] : memref<f32> to memref<f32>
    %intptr = memref.extract_aligned_pointer_as_index %arg0 : memref<f32> -> index
    return %intptr : index
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<f32>) -> index, sym_name = "extract_aligned_pointer_as_index"}> ({
  ^bb0(%arg0: memref<f32>):
    %0 = "memref.subview"(%arg0) <{operandSegmentSizes = array<i32: 1, 0, 0, 0>, static_offsets = array<i64>, static_sizes = array<i64>, static_strides = array<i64>}> : (memref<f32>) -> memref<f32>
    %1 = "memref.extract_aligned_pointer_as_index"(%arg0) : (memref<f32>) -> index
    "func.return"(%1) : (index) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
