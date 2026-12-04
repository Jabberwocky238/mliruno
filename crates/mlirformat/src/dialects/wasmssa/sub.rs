#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `wasmssa.sub`: Subtract two values
///
/// Example:
///
/// ```mlir
/// %a = wasmssa.sub %b %c : i32
/// ```
#[mlir::op(
    "wasmssa.sub",
    format = "$lhs $rhs `:` type($lhs) attr-dict",
    results(result),
    types(
        "lhs" = Tp::Or(&[
            Tp::Int(
                Some(32),
                Some(Sign::Signless)
            ),
            Tp::Int(
                Some(64),
                Some(Sign::Signless)
            ),
            Tp::Float(FloatKind::F32),
            Tp::Float(FloatKind::F64)
        ]),
        "rhs" = Tp::Or(&[
            Tp::Int(
                Some(32),
                Some(Sign::Signless)
            ),
            Tp::Int(
                Some(64),
                Some(Sign::Signless)
            ),
            Tp::Float(FloatKind::F32),
            Tp::Float(FloatKind::F64)
        ]),
        "result" = Tp::Or(&[
            Tp::Int(
                Some(32),
                Some(Sign::Signless)
            ),
            Tp::Int(
                Some(64),
                Some(Sign::Signless)
            ),
            Tp::Float(FloatKind::F32),
            Tp::Float(FloatKind::F64)
        ])
    ),
    matches("all of {lhs, rhs, result} have same type" = Same(
        What::Type,
        &[
            "lhs",
            "rhs",
            "result"
        ]
    ))
)]
pub struct SubOp<'a> {
    #[slot(result)]
    pub lhs: ValueId,
    #[slot(result)]
    pub rhs: ValueId,
    pub result: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept sub_accept_0 {
            input: r#"wasmssa.func @func_1(%arg0: !wasmssa<local ref to i32>, %arg1: !wasmssa<local ref to i32>) -> i32 {
%v0 = wasmssa.local_get %arg0 : ref to i32
%v1 = wasmssa.local_get %arg1 : ref to i32
%res = wasmssa.sub %v0 %v1 : i32
wasmssa.return %res : i32
}
"#,
            custom: r#"module {
  wasmssa.func @func_1(%arg0: !wasmssa<local ref to i32>, %arg1: !wasmssa<local ref to i32>) -> i32 {
    %0 = wasmssa.local_get %arg0 : ref to i32
    %1 = wasmssa.local_get %arg1 : ref to i32
    %2 = wasmssa.sub %0 %1 : i32
    wasmssa.return %2 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "wasmssa.func"() <{functionType = (i32, i32) -> i32, sym_name = "func_1"}> ({
  ^bb0(%arg0: !wasmssa<local ref to i32>, %arg1: !wasmssa<local ref to i32>):
    %0 = "wasmssa.local_get"(%arg0) : (!wasmssa<local ref to i32>) -> i32
    %1 = "wasmssa.local_get"(%arg1) : (!wasmssa<local ref to i32>) -> i32
    %2 = "wasmssa.sub"(%0, %1) : (i32, i32) -> i32
    "wasmssa.return"(%2) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept sub_accept_1 {
            input: r#"wasmssa.func @func_2(%arg0: !wasmssa<local ref to i64>, %arg1: !wasmssa<local ref to i64>) -> i64 {
%v0 = wasmssa.local_get %arg0 : ref to i64
%v1 = wasmssa.local_get %arg1 : ref to i64
%res = wasmssa.sub %v0 %v1 : i64
wasmssa.return %res : i64
}
"#,
            custom: r#"module {
  wasmssa.func @func_2(%arg0: !wasmssa<local ref to i64>, %arg1: !wasmssa<local ref to i64>) -> i64 {
    %0 = wasmssa.local_get %arg0 : ref to i64
    %1 = wasmssa.local_get %arg1 : ref to i64
    %2 = wasmssa.sub %0 %1 : i64
    wasmssa.return %2 : i64
  }
}

"#,
            generic: r#""builtin.module"() ({
  "wasmssa.func"() <{functionType = (i64, i64) -> i64, sym_name = "func_2"}> ({
  ^bb0(%arg0: !wasmssa<local ref to i64>, %arg1: !wasmssa<local ref to i64>):
    %0 = "wasmssa.local_get"(%arg0) : (!wasmssa<local ref to i64>) -> i64
    %1 = "wasmssa.local_get"(%arg1) : (!wasmssa<local ref to i64>) -> i64
    %2 = "wasmssa.sub"(%0, %1) : (i64, i64) -> i64
    "wasmssa.return"(%2) : (i64) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept sub_accept_2 {
            input: r#"wasmssa.func @func_3(%arg0: !wasmssa<local ref to f32>, %arg1: !wasmssa<local ref to f32>) -> f32 {
%v0 = wasmssa.local_get %arg0 : ref to f32
%v1 = wasmssa.local_get %arg1 : ref to f32
%res = wasmssa.sub %v0 %v1 : f32
wasmssa.return %res : f32
}
"#,
            custom: r#"module {
  wasmssa.func @func_3(%arg0: !wasmssa<local ref to f32>, %arg1: !wasmssa<local ref to f32>) -> f32 {
    %0 = wasmssa.local_get %arg0 : ref to f32
    %1 = wasmssa.local_get %arg1 : ref to f32
    %2 = wasmssa.sub %0 %1 : f32
    wasmssa.return %2 : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "wasmssa.func"() <{functionType = (f32, f32) -> f32, sym_name = "func_3"}> ({
  ^bb0(%arg0: !wasmssa<local ref to f32>, %arg1: !wasmssa<local ref to f32>):
    %0 = "wasmssa.local_get"(%arg0) : (!wasmssa<local ref to f32>) -> f32
    %1 = "wasmssa.local_get"(%arg1) : (!wasmssa<local ref to f32>) -> f32
    %2 = "wasmssa.sub"(%0, %1) : (f32, f32) -> f32
    "wasmssa.return"(%2) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
