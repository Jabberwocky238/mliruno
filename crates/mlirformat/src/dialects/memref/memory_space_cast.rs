#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `memref.memory_space_cast`: memref memory space cast operation
///
/// This operation casts memref values between memory spaces.
/// The input and result will be memrefs of the same types and shape that alias
/// the same underlying memory, though, for some casts on some targets,
/// the underlying values of the pointer stored in the memref may be affected
/// by the cast.
///
/// The input and result must have the same shape, element type, rank, and layout.
///
/// If the source and target address spaces are the same, this operation is a noop.
///
/// Finally, if the target memory-space is the generic/default memory-space,
/// then it is assumed this cast can be bubbled down safely. See the docs of
/// `MemorySpaceCastOpInterface` interface for more details.
///
/// Example:
///
/// ```mlir
/// // Cast a GPU private memory attribution into a generic pointer
/// %2 = memref.memory_space_cast %1 : memref<?xf32, 5> to memref<?xf32>
/// // Cast a generic pointer to workgroup-local memory
/// %4 = memref.memory_space_cast %3 : memref<5x4xi32> to memref<5x34xi32, 3>
/// // Cast between two non-default memory spaces
/// %6 = memref.memory_space_cast %5
///   : memref<*xmemref<?xf32>, 5> to memref<*xmemref<?xf32>, 3>
/// ```
#[mlir::op(
    "memref.memory_space_cast",
    asm_name = "memspacecast",
    format = "$source attr-dict `:` type($source) `to` type($dest)",
    results(dest),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        MemRefsNormalizable,
        SameOperandsAndResultElementType,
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
pub struct MemorySpaceCastOp<'a> {
    #[slot(source_ty)]
    pub source: ValueId,
    pub source_ty: Type<'a>,
    pub dest: Type<'a>,
}


impl<'a> crate::CastOpInterface<'a> for MemorySpaceCastOp<'a> {
    fn are_cast_compatible<O: crate::Registry<'a>>(&self, _: &mlircontext::SSA<'a, O>, _: mlircontext::OpId, inputs: &[Type<'a>], outputs: &[Type<'a>]) -> bool {
        crate::cast_shaped(inputs, outputs, mlircontext::ShapedKind::MemRef, false)
    }
}


impl<'a> crate::ViewLikeOpInterface<'a> for MemorySpaceCastOp<'a> {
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
        accept memory_space_cast_accept_0 {
            input: r#"func.func @fold_trivial_memory_space_cast(%arg : memref<?xf32>) -> memref<?xf32> {
  %0 = memref.memory_space_cast %arg : memref<?xf32> to memref<?xf32>
  return %0 : memref<?xf32>
}
"#,
            custom: r#"module {
  func.func @fold_trivial_memory_space_cast(%arg0: memref<?xf32>) -> memref<?xf32> {
    %memspacecast = memref.memory_space_cast %arg0 : memref<?xf32> to memref<?xf32>
    return %memspacecast : memref<?xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<?xf32>) -> memref<?xf32>, sym_name = "fold_trivial_memory_space_cast"}> ({
  ^bb0(%arg0: memref<?xf32>):
    %0 = "memref.memory_space_cast"(%arg0) : (memref<?xf32>) -> memref<?xf32>
    "func.return"(%0) : (memref<?xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept memory_space_cast_accept_1 {
            input: r#"func.func @memory_space_cast_non_integer_addrspace(%arg0: memref<128xi32, 3>) {
  %cast = memref.memory_space_cast %arg0 : memref<128xi32, 3> to memref<128xi32, #gpu.address_space<workgroup>>
  return
}
"#,
            custom: r#"module {
  func.func @memory_space_cast_non_integer_addrspace(%arg0: memref<128xi32, 3>) {
    %memspacecast = memref.memory_space_cast %arg0 : memref<128xi32, 3> to memref<128xi32, #gpu.address_space<workgroup>>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<128xi32, 3>) -> (), sym_name = "memory_space_cast_non_integer_addrspace"}> ({
  ^bb0(%arg0: memref<128xi32, 3>):
    %0 = "memref.memory_space_cast"(%arg0) : (memref<128xi32, 3>) -> memref<128xi32, #gpu.address_space<workgroup>>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept memory_space_cast_accept_2 {
            input: r#"func.func @fold_multiple_memory_space_cast(%arg : memref<?xf32>) -> memref<?xf32, 2> {
  %0 = memref.memory_space_cast %arg : memref<?xf32> to memref<?xf32, 1>
  %1 = memref.memory_space_cast %0 : memref<?xf32, 1> to memref<?xf32, 2>
  return %1 : memref<?xf32, 2>
}
"#,
            custom: r#"module {
  func.func @fold_multiple_memory_space_cast(%arg0: memref<?xf32>) -> memref<?xf32, 2> {
    %memspacecast = memref.memory_space_cast %arg0 : memref<?xf32> to memref<?xf32, 1>
    %memspacecast_0 = memref.memory_space_cast %memspacecast : memref<?xf32, 1> to memref<?xf32, 2>
    return %memspacecast_0 : memref<?xf32, 2>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<?xf32>) -> memref<?xf32, 2>, sym_name = "fold_multiple_memory_space_cast"}> ({
  ^bb0(%arg0: memref<?xf32>):
    %0 = "memref.memory_space_cast"(%arg0) : (memref<?xf32>) -> memref<?xf32, 1>
    %1 = "memref.memory_space_cast"(%0) : (memref<?xf32, 1>) -> memref<?xf32, 2>
    "func.return"(%1) : (memref<?xf32, 2>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
