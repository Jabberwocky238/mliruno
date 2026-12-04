#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Extend low bytes of a value to fit a given width.
/// For instance, signed extension from 8 low bits of the 32-bits integer value
/// 254 (0x000000FE) would produce the value -2 (0xFFFFFFFE).
///
/// This corresponds to the `extendnn` instruction of Wasm, which shouldn't be
/// confused with the `extend_inn` Wasm instruction, for which all input bits
/// are used and widened to wider output type.
/// In this operation, input and output types are the same.
///
/// Example:
///
/// ```mlir
/// %a = wasmssa.extend 16 low bits from %[[VAL_0]]: i64
/// ```
#[mlir::op(
    "wasmssa.extend",
    format = "$bitsToTake `low` `bits` `from` $input `:` type($input) attr-dict",
    results(result),
    types(
        "input" = Tp::Or(&[
            Tp::Int(
                Some(32),
                Some(Sign::Signless)
            ),
            Tp::Int(
                Some(64),
                Some(Sign::Signless)
            )
        ]),
        "result" = Tp::Or(&[
            Tp::Int(
                Some(32),
                Some(Sign::Signless)
            ),
            Tp::Int(
                Some(64),
                Some(Sign::Signless)
            )
        ])
    ),
    matches("all of {input, result} have same type" = Same(
        What::Type,
        &[
            "input",
            "result"
        ]
    ))
)]
pub struct ExtendLowBitsSOp<'a> {
    #[slot(result)]
    pub input: ValueId,
    #[attr(name = "bitsToTake")]
    pub bits_to_take: Attribute<'a>,
    pub result: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept extend_hand {
            input: r#"wasmssa.func @f() -> i32 {
  %c = wasmssa.const 10 : i32
  %r = wasmssa.extend 8 low bits from %c : i32
  wasmssa.return %r : i32
}
"#,
            custom: r#"module {
  wasmssa.func @f() -> i32 {
    %0 = wasmssa.const 10 : i32
    %1 = wasmssa.extend 8 : i64 low bits from %0 : i32
    wasmssa.return %1 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "wasmssa.func"() <{functionType = () -> i32, sym_name = "f"}> ({
    %0 = "wasmssa.const"() <{value = 10 : i32}> : () -> i32
    %1 = "wasmssa.extend"(%0) <{bitsToTake = 8 : i64}> : (i32) -> i32
    "wasmssa.return"(%1) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
