#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `emitc.do`: Do-while operation
///
/// The `emitc.do` operation represents a C/C++ do-while loop construct that
/// repeatedly executes a body region as long as a condition region evaluates to
/// true. The operation has two regions:
///
/// 1. A body region that contains the loop body
/// 2. A condition region that must yield a boolean value (i1)
///
/// The condition is evaluated before each iteration as follows:
/// - The condition region must contain exactly one block with:
///   1. An `emitc.expression` operation producing an i1 value
///   2. An `emitc.yield` passing through the expression result
/// - The expression's body contains the actual condition logic
///
/// The body region is executed before the first evaluation of the
/// condition. Thus, there is a guarantee that the loop will be executed
/// at least once. The loop terminates when the condition yields false.
///
/// The canonical structure of `emitc.do` is:
///
/// ```mlir
/// emitc.do {
///   // Body region (no terminator required).
///   // Loop body operations...
/// } while {
///   // Condition region (must yield i1)
///   %condition = emitc.expression : () -> i1 {
///     // Condition computation...
///     %result = ... : i1  // Last operation must produce i1
///     emitc.yield %result : i1
///   }
///   // Forward expression result
///   emitc.yield %condition : i1
/// }
/// ```
///
/// Example:
///
/// ```mlir
/// emitc.func @do_example() {
///   %counter = "emitc.variable"() <{value = 0 : i32}> : () -> !emitc.lvalue<i32>
///   %end = emitc.literal "10" : i32
///   %step = emitc.literal "1" : i32
///
///   emitc.do {
///     // Print current value
///     %val = emitc.load %counter : !emitc.lvalue<i32>
///     emitc.verbatim "printf(\"%d\\n\", {});" args %val : i32
///
///     // Increment counter
///     %new_val = emitc.add %val, %step : (i32, i32) -> i32
///     "emitc.assign"(%counter, %new_val) : (!emitc.lvalue<i32>, i32) -> ()
///   } while {
///     %condition = emitc.expression %counter, %end : (!emitc.lvalue<i32>, i32) -> i1 {
///       %current = emitc.load %counter : !emitc.lvalue<i32>
///       %cmp_res = emitc.cmp lt, %current, %end : (i32, i32) -> i1
///       emitc.yield %cmp_res : i1
///     }
///     emitc.yield %condition : i1
///   }
///   return
/// }
/// ```
/// ```c++
/// // Code emitted for the operation above.
/// void do_example() {
///   int32_t v1 = 0;
///   do {
///     int32_t v2 = v1;
///     printf("%d\n", v2);
///     int32_t v3 = v2 + 1;
///     v1 = v3;
///   } while (v1 < 10);
///   return;
/// }
/// ```
///
/// Generic form only (custom C++ syntax).
#[mlir::op(
    "emitc.do",
    default_dialect = "emitc",
    format = "$bodyRegion `while` $conditionRegion attr-dict-with-keyword",
    traits(
        HasRecursiveMemoryEffects,
        NoTerminator
    )
)]
pub struct DoOp<'a> {
    #[region(name = "bodyRegion")]
    pub body_region: RegionId,
    #[region(name = "conditionRegion")]
    pub condition_region: RegionId,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept do_doc {
            input: r#"emitc.func @do_example() {
  %counter = "emitc.variable"() <{value = 0 : i32}> : () -> !emitc.lvalue<i32>
  %end = emitc.literal "10" : i32
  %step = emitc.literal "1" : i32

  emitc.do {
    // Print current value
    %val = emitc.load %counter : !emitc.lvalue<i32>
    emitc.verbatim "printf(\"%d\\n\", {});" args %val : i32

    // Increment counter
    %new_val = emitc.add %val, %step : (i32, i32) -> i32
    "emitc.assign"(%counter, %new_val) : (!emitc.lvalue<i32>, i32) -> ()
  } while {
    %condition = emitc.expression %counter, %end : (!emitc.lvalue<i32>, i32) -> i1 {
      %current = emitc.load %counter : !emitc.lvalue<i32>
      %cmp_res = emitc.cmp lt, %current, %end : (i32, i32) -> i1
      emitc.yield %cmp_res : i1
    }
    emitc.yield %condition : i1
  }
  return
}
"#,
            custom: r#"module {
  emitc.func @do_example() {
    %0 = "emitc.variable"() <{value = 0 : i32}> : () -> !emitc.lvalue<i32>
    %1 = literal "10" : i32
    %2 = literal "1" : i32
    do {
      %3 = load %0 : <i32>
      verbatim "printf(\22%d\\n\22, {});" args %3 : i32
      %4 = add %3, %2 : (i32, i32) -> i32
      assign %4 : i32 to %0 : <i32>
    } while {
      %3 = expression %0, %1 : (!emitc.lvalue<i32>, i32) -> i1 {
        %4 = load %0 : <i32>
        %5 = cmp lt, %4, %1 : (i32, i32) -> i1
        yield %5 : i1
      }
      yield %3 : i1
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "emitc.func"() <{function_type = () -> (), sym_name = "do_example"}> ({
    %0 = "emitc.variable"() <{value = 0 : i32}> : () -> !emitc.lvalue<i32>
    %1 = "emitc.literal"() <{value = "10"}> : () -> i32
    %2 = "emitc.literal"() <{value = "1"}> : () -> i32
    "emitc.do"() ({
      %6 = "emitc.load"(%0) : (!emitc.lvalue<i32>) -> i32
      "emitc.verbatim"(%6) <{value = "printf(\22%d\\n\22, {});"}> : (i32) -> ()
      %7 = "emitc.add"(%6, %2) : (i32, i32) -> i32
      "emitc.assign"(%0, %7) : (!emitc.lvalue<i32>, i32) -> ()
    }, {
      %3 = "emitc.expression"(%0, %1) ({
      ^bb0(%arg0: !emitc.lvalue<i32>, %arg1: i32):
        %4 = "emitc.load"(%arg0) : (!emitc.lvalue<i32>) -> i32
        %5 = "emitc.cmp"(%4, %arg1) <{predicate = 2 : i64}> : (i32, i32) -> i1
        "emitc.yield"(%5) : (i1) -> ()
      }) : (!emitc.lvalue<i32>, i32) -> i1
      "emitc.yield"(%3) : (i1) -> ()
    }) : () -> ()
    "emitc.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
