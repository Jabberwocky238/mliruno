#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `memref.assume_alignment`: assumption that gives alignment information to the input memref
///
/// The `assume_alignment` operation takes a memref and an integer alignment
/// value. It returns a new SSA value of the same memref type, but associated
/// with the assumption that the underlying buffer is aligned to the given
/// alignment.
///
/// If the buffer isn't aligned to the given alignment, its result is poison.
/// This operation doesn't affect the semantics of a program where the
/// alignment assumption holds true. It is intended for optimization purposes,
/// allowing the compiler to generate more efficient code based on the
/// alignment assumption. The optimization is best-effort.
#[mlir::op(
    "memref.assume_alignment",
    asm_name = "assume_align",
    format = "$memref `,` $alignment attr-dict `:` type($memref)",
    results(result),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable,
        SameOperandsAndResultType
    ),
    effects(),
    ods("alignment" = C::Int {
        width: 32,
        sign: Sign::Signless,
        min: Some(1),
        cases: None
    }),
    kinds(
        operands = [K::MemRef],
        results = [K::MemRef]
    ),
    types(
        "memref" = Tp::And(&[
            Tp::MemRef,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ]),
        "result" = Tp::And(&[
            Tp::MemRef,
            Tp::Elem(&Tp::Not(&Tp::Token))
        ])
    )
)]
pub struct AssumeAlignmentOp<'a> {
    #[slot(result)]
    pub memref: ValueId,
    #[attr(int = "i32")]
    pub alignment: Attribute<'a>,
    pub result: Type<'a>,
}


impl<'a> crate::ViewLikeOpInterface<'a> for AssumeAlignmentOp<'a> {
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
        accept assume_alignment_accept_0 {
            input: r#"func.func @assume_alignment(%0 : memref<4x4xf16>) {
  %1 = memref.assume_alignment %0, 16 : memref<4x4xf16>
  return
}
"#,
            custom: r#"module {
  func.func @assume_alignment(%arg0: memref<4x4xf16>) {
    %assume_align = memref.assume_alignment %arg0, 16 : memref<4x4xf16>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<4x4xf16>) -> (), sym_name = "assume_alignment"}> ({
  ^bb0(%arg0: memref<4x4xf16>):
    %0 = "memref.assume_alignment"(%arg0) <{alignment = 16 : i32}> : (memref<4x4xf16>) -> memref<4x4xf16>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept assume_alignment_accept_1 {
            input: r#"func.func @func_with_assume_alignment(%arg0: memref<128xi8>) {
  %0 = memref.assume_alignment %arg0, 64 : memref<128xi8>
  return
}
"#,
            custom: r#"module {
  func.func @func_with_assume_alignment(%arg0: memref<128xi8>) {
    %assume_align = memref.assume_alignment %arg0, 64 : memref<128xi8>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<128xi8>) -> (), sym_name = "func_with_assume_alignment"}> ({
  ^bb0(%arg0: memref<128xi8>):
    %0 = "memref.assume_alignment"(%arg0) <{alignment = 64 : i32}> : (memref<128xi8>) -> memref<128xi8>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept assume_alignment_accept_2 {
            input: r#"func.func @assume_alignment_w_offset(%0 : memref<4x4xf16, strided<[?, ?], offset: ?>>) {
  %1 = memref.assume_alignment %0, 16 : memref<4x4xf16, strided<[?, ?], offset: ?>>
  return
}
"#,
            custom: r#"module {
  func.func @assume_alignment_w_offset(%arg0: memref<4x4xf16, strided<[?, ?], offset: ?>>) {
    %assume_align = memref.assume_alignment %arg0, 16 : memref<4x4xf16, strided<[?, ?], offset: ?>>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (memref<4x4xf16, strided<[?, ?], offset: ?>>) -> (), sym_name = "assume_alignment_w_offset"}> ({
  ^bb0(%arg0: memref<4x4xf16, strided<[?, ?], offset: ?>>):
    %0 = "memref.assume_alignment"(%arg0) <{alignment = 16 : i32}> : (memref<4x4xf16, strided<[?, ?], offset: ?>>) -> memref<4x4xf16, strided<[?, ?], offset: ?>>
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
