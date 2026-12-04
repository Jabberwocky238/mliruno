use core::fmt;
use core::fmt::Write;
use serde::Deserialize;
use serde::Serialize;
use crate::Attribute;
use crate::Op;
use crate::Parse;
use crate::Print;
use crate::Parser;
use crate::Printer;
use crate::R;
use crate::Type;
use crate::ValueId;
use crate::mlir;

mod _syntax;
use _syntax::*;
mod _types;
pub use _types::*;
mod addf;
pub use addf::*;
mod addi;
pub use addi::*;
mod addui_extended;
pub use addui_extended::*;
mod andi;
pub use andi::*;
mod bitcast;
pub use bitcast::*;
mod ceildivsi;
pub use ceildivsi::*;
mod ceildivui;
pub use ceildivui::*;
mod cmpf;
pub use cmpf::*;
mod cmpi;
pub use cmpi::*;
mod constant;
pub use constant::*;
mod divf;
pub use divf::*;
mod divsi;
pub use divsi::*;
mod divui;
pub use divui::*;
mod extf;
pub use extf::*;
mod extsi;
pub use extsi::*;
mod extui;
pub use extui::*;
mod floordivsi;
pub use floordivsi::*;
mod flush_denormals;
pub use flush_denormals::*;
mod fptosi;
pub use fptosi::*;
mod fptoui;
pub use fptoui::*;
mod index_cast;
pub use index_cast::*;
mod index_castui;
pub use index_castui::*;
mod maximumf;
pub use maximumf::*;
mod maxnumf;
pub use maxnumf::*;
mod maxsi;
pub use maxsi::*;
mod maxui;
pub use maxui::*;
mod minimumf;
pub use minimumf::*;
mod minnumf;
pub use minnumf::*;
mod minsi;
pub use minsi::*;
mod minui;
pub use minui::*;
mod mulf;
pub use mulf::*;
mod muli;
pub use muli::*;
mod mulsi_extended;
pub use mulsi_extended::*;
mod mului_extended;
pub use mului_extended::*;
mod negf;
pub use negf::*;
mod ori;
pub use ori::*;
mod remf;
pub use remf::*;
mod remsi;
pub use remsi::*;
mod remui;
pub use remui::*;
mod select;
pub use select::*;
mod shli;
pub use shli::*;
mod shrsi;
pub use shrsi::*;
mod shrui;
pub use shrui::*;
mod sitofp;
pub use sitofp::*;
mod subf;
pub use subf::*;
mod subi;
pub use subi::*;
mod subui_extended;
pub use subui_extended::*;
mod trunci;
pub use trunci::*;
mod uitofp;
pub use uitofp::*;
mod xori;
pub use xori::*;

#[mlir::dialect(
    "arith",
    ops = [AndI, OrI, XOrI, MaxSI, MaxUI, MinSI, MinUI, DivSI, DivUI, RemSI, RemUI, CeilDivSI, CeilDivUI, FloorDivSI, ShRSI, ShRUI, AddI, SubI, MulI, ShLI, AddF, SubF, MulF, DivF, RemF, MaximumF, MinimumF, MaxNumF, MinNumF, IndexCast, IndexCastUI, ExtSI, ExtUI, SIToFP, UIToFP, FPToSI, FPToUI, Bitcast, NegF, CmpI, CmpF, Constant, ExtF, TruncF, Select, TruncI, MulSIExtended, MulUIExtended, AddUIExtended, SubUIExtended, FlushDenormals, ConvertF, ScalingExtF, ScalingTruncF],
    materializer
)]
pub struct ArithDialect;

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept arith_combined_0 {
            input: r#"func.func @ops(f32, f32, i32, i32, f64) -> (f32, i32) {
^bb0(%arg0: f32, %arg1: f32, %arg2: i32, %arg3: i32, %arg4: f64):
  %0 = arith.subf %arg0, %arg1: f32
  %1 = arith.subi %arg2, %arg3: i32
  %2 = arith.cmpi slt, %arg2, %1 : i32
  %3 = arith.cmpi sle, %arg2, %1 : i32
  %4 = arith.cmpi sgt, %arg2, %1 : i32
  %5 = arith.cmpi ult, %arg2, %1 : i32
  %6 = arith.cmpi ule, %arg2, %1 : i32
  %7 = arith.cmpi ugt, %arg2, %1 : i32
  %8 = arith.cmpi eq, %arg2, %1 : i32
  %9 = arith.divsi %arg2, %arg3 : i32
  %10 = arith.divui %arg2, %arg3 : i32
  %11 = arith.remsi %arg2, %arg3 : i32
  %12 = arith.remui %arg2, %arg3 : i32
  %13 = arith.divf %arg0, %arg1 : f32
  %14 = arith.remf %arg0, %arg1 : f32
  %15 = arith.andi %arg2, %arg3 : i32
  %16 = arith.ori %arg2, %arg3 : i32
  %17 = arith.xori %arg2, %arg3 : i32
  %18 = arith.constant 7.9e-01 : f64
  %19 = arith.shli %arg2, %arg3 : i32
  %20 = arith.shrsi %arg2, %arg3 : i32
  %21 = arith.shrui %arg2, %arg3 : i32
  %22 = arith.constant 2.0 : tf32
  return %0, %10 : f32, i32
}
"#,
            custom: r#"module {
  func.func @ops(%arg0: f32, %arg1: f32, %arg2: i32, %arg3: i32, %arg4: f64) -> (f32, i32) {
    %0 = arith.subf %arg0, %arg1 : f32
    %1 = arith.subi %arg2, %arg3 : i32
    %2 = arith.cmpi slt, %arg2, %1 : i32
    %3 = arith.cmpi sle, %arg2, %1 : i32
    %4 = arith.cmpi sgt, %arg2, %1 : i32
    %5 = arith.cmpi ult, %arg2, %1 : i32
    %6 = arith.cmpi ule, %arg2, %1 : i32
    %7 = arith.cmpi ugt, %arg2, %1 : i32
    %8 = arith.cmpi eq, %arg2, %1 : i32
    %9 = arith.divsi %arg2, %arg3 : i32
    %10 = arith.divui %arg2, %arg3 : i32
    %11 = arith.remsi %arg2, %arg3 : i32
    %12 = arith.remui %arg2, %arg3 : i32
    %13 = arith.divf %arg0, %arg1 : f32
    %14 = arith.remf %arg0, %arg1 : f32
    %15 = arith.andi %arg2, %arg3 : i32
    %16 = arith.ori %arg2, %arg3 : i32
    %17 = arith.xori %arg2, %arg3 : i32
    %cst = arith.constant 7.900000e-01 : f64
    %18 = arith.shli %arg2, %arg3 : i32
    %19 = arith.shrsi %arg2, %arg3 : i32
    %20 = arith.shrui %arg2, %arg3 : i32
    %cst_0 = arith.constant 2.000000e+00 : tf32
    return %0, %10 : f32, i32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32, f32, i32, i32, f64) -> (f32, i32), sym_name = "ops"}> ({
  ^bb0(%arg0: f32, %arg1: f32, %arg2: i32, %arg3: i32, %arg4: f64):
    %0 = "arith.subf"(%arg0, %arg1) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
    %1 = "arith.subi"(%arg2, %arg3) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
    %2 = "arith.cmpi"(%arg2, %1) <{predicate = 2 : i64}> : (i32, i32) -> i1
    %3 = "arith.cmpi"(%arg2, %1) <{predicate = 3 : i64}> : (i32, i32) -> i1
    %4 = "arith.cmpi"(%arg2, %1) <{predicate = 4 : i64}> : (i32, i32) -> i1
    %5 = "arith.cmpi"(%arg2, %1) <{predicate = 6 : i64}> : (i32, i32) -> i1
    %6 = "arith.cmpi"(%arg2, %1) <{predicate = 7 : i64}> : (i32, i32) -> i1
    %7 = "arith.cmpi"(%arg2, %1) <{predicate = 8 : i64}> : (i32, i32) -> i1
    %8 = "arith.cmpi"(%arg2, %1) <{predicate = 0 : i64}> : (i32, i32) -> i1
    %9 = "arith.divsi"(%arg2, %arg3) : (i32, i32) -> i32
    %10 = "arith.divui"(%arg2, %arg3) : (i32, i32) -> i32
    %11 = "arith.remsi"(%arg2, %arg3) : (i32, i32) -> i32
    %12 = "arith.remui"(%arg2, %arg3) : (i32, i32) -> i32
    %13 = "arith.divf"(%arg0, %arg1) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
    %14 = "arith.remf"(%arg0, %arg1) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
    %15 = "arith.andi"(%arg2, %arg3) : (i32, i32) -> i32
    %16 = "arith.ori"(%arg2, %arg3) : (i32, i32) -> i32
    %17 = "arith.xori"(%arg2, %arg3) : (i32, i32) -> i32
    %18 = "arith.constant"() <{value = 7.900000e-01 : f64}> : () -> f64
    %19 = "arith.shli"(%arg2, %arg3) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
    %20 = "arith.shrsi"(%arg2, %arg3) : (i32, i32) -> i32
    %21 = "arith.shrui"(%arg2, %arg3) : (i32, i32) -> i32
    %22 = "arith.constant"() <{value = 2.000000e+00 : tf32}> : () -> tf32
    "func.return"(%0, %10) : (f32, i32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept arith_combined_1 {
            input: r#"func.func @vector_ops(%arg0: vector<4xf32>, %arg1: vector<4xi1>, %arg2: vector<4xi64>, %arg3: vector<4xi64>) -> vector<4xf32> {
  %0 = arith.constant dense<42.> : vector<4xf32>
  %1 = arith.addf %arg0, %0 : vector<4xf32>
  %3 = arith.divsi %arg2, %arg2 : vector<4xi64>
  %4 = arith.divui %arg2, %arg2 : vector<4xi64>
  %5 = arith.remsi %arg2, %arg2 : vector<4xi64>
  %6 = arith.remui %arg2, %arg2 : vector<4xi64>
  %7 = arith.divf %arg0, %0 : vector<4xf32>
  %8 = arith.remf %arg0, %0 : vector<4xf32>
  %9 = arith.andi %arg2, %arg3 : vector<4xi64>
  %10 = arith.ori %arg2, %arg3 : vector<4xi64>
  %11 = arith.xori %arg2, %arg3 : vector<4xi64>
  %12 = arith.shli %arg2, %arg2 : vector<4xi64>
  %13 = arith.shrsi %arg2, %arg2 : vector<4xi64>
  %14 = arith.shrui %arg2, %arg2 : vector<4xi64>
  return %1 : vector<4xf32>
}
"#,
            custom: r#"module {
  func.func @vector_ops(%arg0: vector<4xf32>, %arg1: vector<4xi1>, %arg2: vector<4xi64>, %arg3: vector<4xi64>) -> vector<4xf32> {
    %cst = arith.constant dense<4.200000e+01> : vector<4xf32>
    %0 = arith.addf %arg0, %cst : vector<4xf32>
    %1 = arith.divsi %arg2, %arg2 : vector<4xi64>
    %2 = arith.divui %arg2, %arg2 : vector<4xi64>
    %3 = arith.remsi %arg2, %arg2 : vector<4xi64>
    %4 = arith.remui %arg2, %arg2 : vector<4xi64>
    %5 = arith.divf %arg0, %cst : vector<4xf32>
    %6 = arith.remf %arg0, %cst : vector<4xf32>
    %7 = arith.andi %arg2, %arg3 : vector<4xi64>
    %8 = arith.ori %arg2, %arg3 : vector<4xi64>
    %9 = arith.xori %arg2, %arg3 : vector<4xi64>
    %10 = arith.shli %arg2, %arg2 : vector<4xi64>
    %11 = arith.shrsi %arg2, %arg2 : vector<4xi64>
    %12 = arith.shrui %arg2, %arg2 : vector<4xi64>
    return %0 : vector<4xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<4xf32>, vector<4xi1>, vector<4xi64>, vector<4xi64>) -> vector<4xf32>, sym_name = "vector_ops"}> ({
  ^bb0(%arg0: vector<4xf32>, %arg1: vector<4xi1>, %arg2: vector<4xi64>, %arg3: vector<4xi64>):
    %0 = "arith.constant"() <{value = dense<4.200000e+01> : vector<4xf32>}> : () -> vector<4xf32>
    %1 = "arith.addf"(%arg0, %0) <{fastmath = #arith.fastmath<none>}> : (vector<4xf32>, vector<4xf32>) -> vector<4xf32>
    %2 = "arith.divsi"(%arg2, %arg2) : (vector<4xi64>, vector<4xi64>) -> vector<4xi64>
    %3 = "arith.divui"(%arg2, %arg2) : (vector<4xi64>, vector<4xi64>) -> vector<4xi64>
    %4 = "arith.remsi"(%arg2, %arg2) : (vector<4xi64>, vector<4xi64>) -> vector<4xi64>
    %5 = "arith.remui"(%arg2, %arg2) : (vector<4xi64>, vector<4xi64>) -> vector<4xi64>
    %6 = "arith.divf"(%arg0, %0) <{fastmath = #arith.fastmath<none>}> : (vector<4xf32>, vector<4xf32>) -> vector<4xf32>
    %7 = "arith.remf"(%arg0, %0) <{fastmath = #arith.fastmath<none>}> : (vector<4xf32>, vector<4xf32>) -> vector<4xf32>
    %8 = "arith.andi"(%arg2, %arg3) : (vector<4xi64>, vector<4xi64>) -> vector<4xi64>
    %9 = "arith.ori"(%arg2, %arg3) : (vector<4xi64>, vector<4xi64>) -> vector<4xi64>
    %10 = "arith.xori"(%arg2, %arg3) : (vector<4xi64>, vector<4xi64>) -> vector<4xi64>
    %11 = "arith.shli"(%arg2, %arg2) <{overflowFlags = #arith.overflow<none>}> : (vector<4xi64>, vector<4xi64>) -> vector<4xi64>
    %12 = "arith.shrsi"(%arg2, %arg2) : (vector<4xi64>, vector<4xi64>) -> vector<4xi64>
    %13 = "arith.shrui"(%arg2, %arg2) : (vector<4xi64>, vector<4xi64>) -> vector<4xi64>
    "func.return"(%1) : (vector<4xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept arith_combined_2 {
            input: r#"module attributes {
  spirv.target_env = #spirv.target_env<#spirv.vce<v1.0, [], []>, #spirv.resource_limits<>>
} {

func.func @bool_shift_div_rem_scalar(%arg0 : i1, %arg1 : i1) {
  %0 = arith.shli %arg0, %arg1 : i1
  %1 = arith.shrui %arg0, %arg1 : i1
  %2 = arith.shrsi %arg0, %arg1 : i1
  %3 = arith.divui %arg0, %arg1 : i1
  %4 = arith.divsi %arg0, %arg1 : i1
  %5 = arith.remui %arg0, %arg1 : i1
  %6 = arith.remsi %arg0, %arg1 : i1
  return
}

func.func @bool_minmax_scalar(%arg0 : i1, %arg1 : i1) {
  %0 = arith.maxui %arg0, %arg1 : i1
  %1 = arith.maxsi %arg0, %arg1 : i1
  %2 = arith.minui %arg0, %arg1 : i1
  %3 = arith.minsi %arg0, %arg1 : i1
  return
}

} // end module
"#,
            custom: r#"module attributes {spirv.target_env = #spirv.target_env<#spirv.vce<v1.0, [], []>, #spirv.resource_limits<>>} {
  func.func @bool_shift_div_rem_scalar(%arg0: i1, %arg1: i1) {
    %0 = arith.shli %arg0, %arg1 : i1
    %1 = arith.shrui %arg0, %arg1 : i1
    %2 = arith.shrsi %arg0, %arg1 : i1
    %3 = arith.divui %arg0, %arg1 : i1
    %4 = arith.divsi %arg0, %arg1 : i1
    %5 = arith.remui %arg0, %arg1 : i1
    %6 = arith.remsi %arg0, %arg1 : i1
    return
  }
  func.func @bool_minmax_scalar(%arg0: i1, %arg1: i1) {
    %0 = arith.maxui %arg0, %arg1 : i1
    %1 = arith.maxsi %arg0, %arg1 : i1
    %2 = arith.minui %arg0, %arg1 : i1
    %3 = arith.minsi %arg0, %arg1 : i1
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i1, i1) -> (), sym_name = "bool_shift_div_rem_scalar"}> ({
  ^bb0(%arg2: i1, %arg3: i1):
    %4 = "arith.shli"(%arg2, %arg3) <{overflowFlags = #arith.overflow<none>}> : (i1, i1) -> i1
    %5 = "arith.shrui"(%arg2, %arg3) : (i1, i1) -> i1
    %6 = "arith.shrsi"(%arg2, %arg3) : (i1, i1) -> i1
    %7 = "arith.divui"(%arg2, %arg3) : (i1, i1) -> i1
    %8 = "arith.divsi"(%arg2, %arg3) : (i1, i1) -> i1
    %9 = "arith.remui"(%arg2, %arg3) : (i1, i1) -> i1
    %10 = "arith.remsi"(%arg2, %arg3) : (i1, i1) -> i1
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i1, i1) -> (), sym_name = "bool_minmax_scalar"}> ({
  ^bb0(%arg0: i1, %arg1: i1):
    %0 = "arith.maxui"(%arg0, %arg1) : (i1, i1) -> i1
    %1 = "arith.maxsi"(%arg0, %arg1) : (i1, i1) -> i1
    %2 = "arith.minui"(%arg0, %arg1) : (i1, i1) -> i1
    %3 = "arith.minsi"(%arg0, %arg1) : (i1, i1) -> i1
    "func.return"() : () -> ()
  }) : () -> ()
}) {spirv.target_env = #spirv.target_env<#spirv.vce<v1.0, [], []>, #spirv.resource_limits<>>} : () -> ()

"#,
        }
    }
}
