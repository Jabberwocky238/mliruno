#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

///
/// Masked bit count of threads below the current lane in a wavefront.
///
/// `in0` is a 32-bit mask that is AND-ed with the relevant half of the
/// execution mask and the bits below the current lane; `in1` is added
/// to the resulting popcount:
///
/// - **lo**: `in1 + popcount(in0 & exec_lo & ((1 << min(lane_id, 32)) - 1))`
/// - **hi**: `in1 + popcount(in0 & exec_hi & ((1 << saturating_usub(lane_id, 32)) - 1))`
///
/// To obtain a unique thread index within a wave64, chain the two ops
/// with `in0 = -1` (all bits set):
///
/// Example:
/// ```mlir
/// %all_ones = arith.constant -1 : i32
/// %zero = arith.constant 0 : i32
///
/// // Count active threads below this lane in the low 32 lanes.
/// %lo = rocdl.mbcnt.lo %all_ones, %zero : (i32, i32) -> i32
///
/// // Add the count from the high 32 lanes to get the full lane index.
/// %hi = rocdl.mbcnt.hi %all_ones, %lo : (i32, i32) -> i32
/// ```
#[mlir::op(
    "rocdl.mbcnt.lo",
    format = "$in0 `,` $in1 attr-dict `:` `(` type($in0) `,` type($in1) `)` `->` type($res)",
    results(res),
    traits(
        AlwaysSpeculatableImplTrait,
        ConditionallySpeculatable
    ),
    effects(),
    kinds(
        operands = [
            K::Integer,
            K::Integer
        ],
        results = [K::Integer]
    ),
    types(
        "in0" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        ),
        "in1" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        ),
        "res" = Tp::Int(
            Some(32),
            Some(Sign::Signless)
        )
    )
)]
pub struct MbcntLoOp<'a> {
    #[slot(in0_ty)]
    pub in0: ValueId,
    #[slot(in1_ty)]
    pub in1: ValueId,
    pub arg_attrs: Option<Attribute<'a>>,
    pub res_attrs: Option<Attribute<'a>>,
    #[dtype(is = i32)]
    pub in0_ty: Type<'a>,
    #[dtype(is = i32)]
    pub in1_ty: Type<'a>,
    #[dtype(is = i32)]
    pub res: Type<'a>,
}

#[cfg(test)]
mod cases {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept mbcnt_lo_written {
            input: r#"func.func @f(%a0: i32, %a1: i32) {
  %r = "rocdl.mbcnt.lo"(%a0, %a1) : (i32, i32) -> i32
  return
}
"#,
            custom: r#"module {
  func.func @f(%arg0: i32, %arg1: i32) {
    %0 = rocdl.mbcnt.lo %arg0, %arg1 : (i32, i32) -> i32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32, i32) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: i32, %arg1: i32):
    %0 = "rocdl.mbcnt.lo"(%arg0, %arg1) : (i32, i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept mbcnt_lo_cover_0 {
            input: r#"llvm.func @rocdl.lane_id() -> i32 {
  %0 = llvm.mlir.constant(-1 : i32) : i32
  %1 = llvm.mlir.constant(0 : i32) : i32
  %2 = rocdl.mbcnt.lo %0, %1 {res_attrs = [{llvm.noundef, llvm.range = #llvm.constant_range<i32, 0, 32>}]} : (i32, i32) -> i32
  %3 = rocdl.mbcnt.hi %0, %2 {res_attrs = [{llvm.noundef, llvm.range = #llvm.constant_range<i32, 0, 64>}]} : (i32, i32) -> i32
  llvm.return %3 : i32
}
"#,
            custom: r#"module {
  llvm.func @rocdl.lane_id() -> i32 {
    %0 = llvm.mlir.constant(-1 : i32) : i32
    %1 = llvm.mlir.constant(0 : i32) : i32
    %2 = rocdl.mbcnt.lo %0, %1 {res_attrs = [{llvm.noundef, llvm.range = #llvm.constant_range<i32, 0, 32>}]} : (i32, i32) -> i32
    %3 = rocdl.mbcnt.hi %0, %2 {res_attrs = [{llvm.noundef, llvm.range = #llvm.constant_range<i32, 0, 64>}]} : (i32, i32) -> i32
    llvm.return %3 : i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i32 ()>, linkage = #llvm.linkage<external>, sym_name = "rocdl.lane_id", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %0 = "llvm.mlir.constant"() <{value = -1 : i32}> : () -> i32
    %1 = "llvm.mlir.constant"() <{value = 0 : i32}> : () -> i32
    %2 = "rocdl.mbcnt.lo"(%0, %1) <{res_attrs = [{llvm.noundef, llvm.range = #llvm.constant_range<i32, 0, 32>}]}> : (i32, i32) -> i32
    %3 = "rocdl.mbcnt.hi"(%0, %2) <{res_attrs = [{llvm.noundef, llvm.range = #llvm.constant_range<i32, 0, 64>}]}> : (i32, i32) -> i32
    "llvm.return"(%3) : (i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept mbcnt_lo_cover_1 {
            input: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32, i32) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: i32, %arg1: i32):
    %0 = "rocdl.mbcnt.lo"(%arg0, %arg1) <{arg_attrs = []}> : (i32, i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
            custom: r#"module {
  func.func @f(%arg0: i32, %arg1: i32) {
    %0 = rocdl.mbcnt.lo %arg0, %arg1 {arg_attrs = []} : (i32, i32) -> i32
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32, i32) -> (), sym_name = "f"}> ({
  ^bb0(%arg0: i32, %arg1: i32):
    %0 = "rocdl.mbcnt.lo"(%arg0, %arg1) <{arg_attrs = []}> : (i32, i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
