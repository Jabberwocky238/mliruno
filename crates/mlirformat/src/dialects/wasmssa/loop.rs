#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `wasmssa.loop`: Create a nesting level that define its entry as jump target.
///
/// Represents a Wasm loop construct. This defines a nesting level with
/// a label at the entry of the region.
///
/// Example:
///
/// ```mlir
/// wasmssa.loop {
///
/// } > ^successor
/// ```
#[mlir::op(
    "wasmssa.loop",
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
pub struct LoopOp<'a> {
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
        accept loop_hand {
            input: r#"wasmssa.func @f() -> i32 {
  wasmssa.loop : {
    %c = wasmssa.const 1 : i32
    wasmssa.block_return %c : i32
  }> ^bb1
^bb1(%r: i32):
  wasmssa.return %r : i32
}
"#,
            custom: r#"module {
  wasmssa.func @f() -> i32 {
    wasmssa.loop : {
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
    "wasmssa.loop"()[^bb1] ({
      %1 = "wasmssa.const"() <{value = 1 : i32}> : () -> i32
      "wasmssa.block_return"(%1) : (i32) -> ()
    }) : () -> ()
  ^bb1(%0: i32):  // pred: ^bb0
    "wasmssa.return"(%0) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept loop_variant_hand_cover_0 {
            input: r#"wasmssa.func @f() -> i32 {
  %c = wasmssa.const 1 : i32
  wasmssa.loop(%c) : i32 : {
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
    wasmssa.loop(%0) : i32 : {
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
    "wasmssa.loop"(%0)[^bb1] ({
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
