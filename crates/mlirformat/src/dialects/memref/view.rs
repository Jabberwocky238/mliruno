#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `memref.view`: memref view operation
///
/// The "view" operation extracts an N-D contiguous memref with empty layout map
/// with arbitrary element type from a 1-D contiguous memref with empty layout
/// map of i8 element  type. The ViewOp supports the following arguments:
///
/// * A single dynamic byte-shift operand must be specified which represents a
///   a shift of the base 1-D memref pointer from which to create the resulting
///   contiguous memref view with identity layout.
/// * A dynamic size operand that must be specified for each dynamic dimension
///   in the resulting view memref type.
///
/// The "view" operation gives a structured indexing form to a flat 1-D buffer.
/// Unlike "subview" it can perform a type change. The type change behavior
/// requires the op to have special semantics because, e.g. a byte shift of 3
/// cannot be represented as an offset on f64.
/// For now, a "view" op:
///
/// 1. Only takes a contiguous source memref with 0 offset and empty layout.
/// 2. Must specify a byte_shift operand (in the future, a special integer
///    attribute may be added to support the folded case).
/// 3. Returns a contiguous memref with 0 offset and empty layout.
///
/// Example:
///
/// ```mlir
/// // Allocate a flat 1D/i8 memref.
/// %0 = memref.alloc() : memref<2048xi8>
///
/// // ViewOp with dynamic offset and static sizes.
/// %1 = memref.view %0[%offset_1024][] : memref<2048xi8> to memref<64x4xf32>
///
/// // ViewOp with dynamic offset and two dynamic size.
/// %2 = memref.view %0[%offset_1024][%size0, %size1] :
///   memref<2048xi8> to memref<?x4x?xf32>
/// ```
#[mlir::op(
    "memref.view",
    asm_name = "view",
    format = "$source `[` $byte_shift `]` `` `[` $sizes `]` attr-dict `:` type($source) `to` qualified(type($result))",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    kinds(results = [K::MemRef]),
    types(
        "source" = Tp::And(&[
            Tp::MemRef,
            Tp::Elem(&Tp::Int(
                Some(8),
                Some(Sign::Signless)
            )),
            Tp::HasRank,
            Tp::Rank(
                Cmp::Eq,
                1
            )
        ]),
        "byte_shift" = Tp::Index,
        "sizes" = Tp::Index
    )
)]
pub struct ViewOp<'a> {
    #[slot(source_ty)]
    pub source: ValueId,
    #[slot(byte_shift_ty)]
    pub byte_shift: ValueId,
    #[slot(sizes_ty)]
    pub sizes: Vec<ValueId>,
    pub source_ty: Type<'a>,
    #[dtype(is = index)]
    pub byte_shift_ty: Type<'a>,
    #[dtype(is = index)]
    pub sizes_ty: Type<'a>,
    pub result: Type<'a>,
}


impl<'a> crate::ViewLikeOpInterface<'a> for ViewOp<'a> {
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
        accept view_accept_0 {
            input: r#"func.func @view_empty_memref(%offset: index, %mem: memref<0xi8>) {


  %0 = memref.view %mem[%offset][] : memref<0xi8> to memref<0x4xf32>

  return
}
"#,
            custom: r#"module {
  func.func @view_empty_memref(%arg0: index, %arg1: memref<0xi8>) {
    %view = memref.view %arg1[%arg0][] : memref<0xi8> to memref<0x4xf32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index, memref<0xi8>) -> (), sym_name = "view_empty_memref"}> ({
  ^bb0(%arg0: index, %arg1: memref<0xi8>):
    %0 = "memref.view"(%arg1, %arg0) : (memref<0xi8>, index) -> memref<0x4xf32>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept view_accept_1 {
            input: r#"func.func @view_memref_as_rank0(%offset: index, %mem: memref<2xi8>) {

  %memref_view_bf16 = memref.view %mem[%offset][] : memref<2xi8> to memref<bf16>

  return
}
"#,
            custom: r#"module {
  func.func @view_memref_as_rank0(%arg0: index, %arg1: memref<2xi8>) {
    %view = memref.view %arg1[%arg0][] : memref<2xi8> to memref<bf16>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (index, memref<2xi8>) -> (), sym_name = "view_memref_as_rank0"}> ({
  ^bb0(%arg0: index, %arg1: memref<2xi8>):
    %0 = "memref.view"(%arg1, %arg0) : (memref<2xi8>, index) -> memref<bf16>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept view_accept_2 {
            input: r#"func.func @non_fold_view_non_zero_offset(%0: memref<128xi8>) -> memref<128xi8> {
  %c1 = arith.constant 1 : index
  %res = memref.view %0[%c1][] : memref<128xi8> to memref<128xi8>
  return %res : memref<128xi8>
}
"#,
            custom: r#"module {
  func.func @non_fold_view_non_zero_offset(%arg0: memref<128xi8>) -> memref<128xi8> {
    %c1 = arith.constant 1 : index
    %view = memref.view %arg0[%c1][] : memref<128xi8> to memref<128xi8>
    return %view : memref<128xi8>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<128xi8>) -> memref<128xi8>, sym_name = "non_fold_view_non_zero_offset"}> ({
  ^bb0(%arg0: memref<128xi8>):
    %0 = "arith.constant"() <{value = 1 : index}> : () -> index
    %1 = "memref.view"(%arg0, %0) : (memref<128xi8>, index) -> memref<128xi8>
    "func.return"(%1) : (memref<128xi8>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept view_cover_0 {
            input: r#"func.func @non_fold_view_same_source_dynamic_size(%0: memref<?xi8>, %arg0 : index) -> memref<?xi8> {
  %c0 = arith.constant 0: index
  %res = memref.view %0[%c0][%arg0] : memref<?xi8> to memref<?xi8>
  return %res : memref<?xi8>
}
"#,
            custom: r#"module {
  func.func @non_fold_view_same_source_dynamic_size(%arg0: memref<?xi8>, %arg1: index) -> memref<?xi8> {
    %c0 = arith.constant 0 : index
    %view = memref.view %arg0[%c0][%arg1] : memref<?xi8> to memref<?xi8>
    return %view : memref<?xi8>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<?xi8>, index) -> memref<?xi8>, sym_name = "non_fold_view_same_source_dynamic_size"}> ({
  ^bb0(%arg0: memref<?xi8>, %arg1: index):
    %0 = "arith.constant"() <{value = 0 : index}> : () -> index
    %1 = "memref.view"(%arg0, %0, %arg1) : (memref<?xi8>, index, index) -> memref<?xi8>
    "func.return"(%1) : (memref<?xi8>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
