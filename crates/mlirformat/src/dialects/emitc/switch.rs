#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// `emitc.switch`: Switch operation
///
/// The `emitc.switch` is a control-flow operation that branches to one of
/// the given regions based on the values of the argument and the cases.
/// The operand to a switch operation is a opaque, integral or pointer
/// wide types.
///
/// The operation always has a "default" region and any number of case regions
/// denoted by integer constants. Control-flow transfers to the case region
/// whose constant value equals the value of the argument. If the argument does
/// not equal any of the case values, control-flow transfer to the "default"
/// region.
///
/// The operation does not return any value. Moreover, case regions must be
/// explicitly terminated using the `emitc.yield` operation. Default region is
/// yielded implicitly.
///
/// Example:
///
/// ```mlir
/// // Example:
/// emitc.switch %0 : i32
/// case 2 {
///   %1 = emitc.call_opaque "func_b" () : () -> i32
///   emitc.yield
/// }
/// case 5 {
///   %2 = emitc.call_opaque "func_a" () : () -> i32
///   emitc.yield
/// }
/// default {
///   %3 = "emitc.constant"(){value = 42.0 : f32} : () -> f32
///   emitc.call_opaque "func2" (%3) : (f32) -> ()
/// }
/// ```
/// ```c++
/// // Code emitted for the operations above.
/// switch (v1) {
/// case 2: {
///   int32_t v2 = func_b();
///   break;
/// }
/// case 5: {
///   int32_t v3 = func_a();
///   break;
/// }
/// default: {
///   float v4 = 4.200000000e+01f;
///   func2(v4);
///   break;
/// }
/// }
/// ```
#[mlir::op(
    "emitc.switch",
    default_dialect = "emitc",
    format = "$arg `:` type($arg) attr-dict custom<SwitchCases>($cases, $caseRegions) `\\n` `` `default` $defaultRegion",
    traits(
        HasRecursiveMemoryEffects,
        SingleBlock,
        SingleBlockImplicitTerminator = YieldOp
    ),
    ods("cases" = C::DenseArray {
        elem: Elem::Int(64),
        order: None,
        min: None
    })
)]
pub struct SwitchOp<'a> {
    #[slot(arg_ty)]
    pub arg: ValueId,
    #[attr(dense = "i64")]
    pub cases: Attribute<'a>,
    #[region(name = "defaultRegion")]
    pub default_region: RegionId,
    #[region(name = "caseRegions")]
    pub case_regions: Vec<RegionId>,
    pub arg_ty: Type<'a>,
}

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept switch_accept_0 {
            input: r#"func.func @no_crash_emitc_switch_unsigned_condition() {
  %0 = "emitc.constant"() {value = 1 : ui32} : () -> ui32
  emitc.switch %0 : ui32
  case 2 {
    emitc.yield
  }
  default {
    emitc.yield
  }
  return
}
"#,
            custom: r#"module {
  func.func @no_crash_emitc_switch_unsigned_condition() {
    %0 = "emitc.constant"() <{value = 1 : ui32}> : () -> ui32
    emitc.switch %0 : ui32 
    case 2 {
      yield
    }
    default {
    }
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "no_crash_emitc_switch_unsigned_condition"}> ({
    %0 = "emitc.constant"() <{value = 1 : ui32}> : () -> ui32
    "emitc.switch"(%0) <{cases = array<i64: 2>}> ({
      "emitc.yield"() : () -> ()
    }, {
      "emitc.yield"() : () -> ()
    }) : (ui32) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
