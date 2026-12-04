#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `wasmssa.block`: Create a nesting level with a label at its exit.
///
/// Defines a Wasm block, creating a new nested scope.
/// A block contains a body region and an optional list of input values.
/// Control can enter the block and later branch out to the block target.
/// Example:
///
/// ```mlir
/// wasmssa.block {
///
///   // instructions
///
/// } > ^successor
/// ```
#[mlir::op(
    "wasmssa.block",
    format = "(`(`$inputs^`)` `:` type($inputs))? attr-dict `:` $body `>` $target",
    traits(IsTerminator),
    types("inputs" = Tp::Or(&[
        Tp::Int(
            Some(32),
            Some(Sign::Signless)
        ),
        Tp::Int(
            Some(64),
            Some(Sign::Signless)
        ),
        Tp::Float(FloatKind::F32),
        Tp::Float(FloatKind::F64),
        Tp::Int(
            Some(128),
            Some(Sign::Signless)
        ),
        Tp::Dialect("wasmssa.funcref"),
        Tp::Dialect("wasmssa.externref")
    ]))
)]
pub struct BlockOp<'a> {
    #[slot(inputs_ty)]
    pub inputs: Vec<ValueId>,
    pub body: RegionId,
    #[successor]
    pub target: BlockId,
    pub inputs_ty: Vec<Type<'a>>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept block_hand {
            input: r#"wasmssa.func @f() -> i32 {
  wasmssa.block : {
    %c = wasmssa.const 1 : i32
    wasmssa.block_return %c : i32
  }> ^bb1
^bb1(%r: i32):
  wasmssa.return %r : i32
}
"#,
            custom: r#"module {
  wasmssa.func @f() -> i32 {
    wasmssa.block : {
      %1 = wasmssa.const 1 : i32
      wasmssa.block_return %1 : i32
    }> ^bb1
  ^bb1(%0: i32):  // pred: ^bb0
    wasmssa.return %0 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "wasmssa.func"() <{functionType = () -> i32, sym_name = "f"}> ({
    "wasmssa.block"()[^bb1] ({
      %1 = "wasmssa.const"() <{value = 1 : i32}> : () -> i32
      "wasmssa.block_return"(%1) : (i32) -> ()
    }) : () -> ()
  ^bb1(%0: i32):  // pred: ^bb0
    "wasmssa.return"(%0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept block_variant_hand_cover_0 {
            input: r#"wasmssa.func @f() -> i32 {
  %c = wasmssa.const 1 : i32
  wasmssa.block(%c) : i32 : {
  ^bb0(%a: i32):
    wasmssa.block_return %a : i32
  }> ^bb1
^bb1(%r: i32):
  wasmssa.return %r : i32
}
"#,
            custom: r#"module {
  wasmssa.func @f() -> i32 {
    %0 = wasmssa.const 1 : i32
    wasmssa.block(%0) : i32 : {
    ^bb0(%arg0: i32):
      wasmssa.block_return %arg0 : i32
    }> ^bb1
  ^bb1(%1: i32):  // pred: ^bb0
    wasmssa.return %1 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "wasmssa.func"() <{functionType = () -> i32, sym_name = "f"}> ({
    %0 = "wasmssa.const"() <{value = 1 : i32}> : () -> i32
    "wasmssa.block"(%0)[^bb1] ({
    ^bb0(%arg0: i32):
      "wasmssa.block_return"(%arg0) : (i32) -> ()
    }) : (i32) -> ()
  ^bb1(%1: i32):  // pred: ^bb0
    "wasmssa.return"(%1) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
