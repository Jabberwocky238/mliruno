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
pub use _syntax::*;
mod _types;
pub use _types::*;
mod truncf;
pub use truncf::*;
mod convertf;
pub use convertf::*;
mod scaling_extf;
pub use scaling_extf::*;
mod scaling_truncf;
pub use scaling_truncf::*;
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
    ops = [
        AndI<'a>,
        OrI<'a>,
        XOrI<'a>,
        MaxSI<'a>,
        MaxUI<'a>,
        MinSI<'a>,
        MinUI<'a>,
        DivSI<'a>,
        DivUI<'a>,
        RemSI<'a>,
        RemUI<'a>,
        CeilDivSI<'a>,
        CeilDivUI<'a>,
        FloorDivSI<'a>,
        ShRSI<'a>,
        ShRUI<'a>,
        AddI<'a>,
        SubI<'a>,
        MulI<'a>,
        ShLI<'a>,
        AddF<'a>,
        SubF<'a>,
        MulF<'a>,
        DivF<'a>,
        RemF<'a>,
        MaximumF<'a>,
        MinimumF<'a>,
        MaxNumF<'a>,
        MinNumF<'a>,
        IndexCast<'a>,
        IndexCastUI<'a>,
        ExtSI<'a>,
        ExtUI<'a>,
        SIToFP<'a>,
        UIToFP<'a>,
        FPToSI<'a>,
        FPToUI<'a>,
        Bitcast<'a>,
        NegF<'a>,
        CmpI<'a>,
        CmpF<'a>,
        Constant<'a>,
        ExtF<'a>,
        TruncF<'a>,
        Select<'a>,
        TruncI<'a>,
        MulSIExtended<'a>,
        MulUIExtended<'a>,
        AddUIExtended<'a>,
        SubUIExtended<'a>,
        FlushDenormals<'a>,
        ConvertF<'a>,
        ScalingExtF<'a>,
        ScalingTruncF<'a>
    ],
    interfaces = [
        ConditionallySpeculatable(
            DivUI,
            CeilDivUI,
            RemUI,
            DivSI,
            CeilDivSI,
            RemSI
        ),
        CastOpInterface(
            ExtF,
            TruncF,
            ConvertF,
            ScalingExtF,
            ScalingTruncF,
            ExtSI,
            ExtUI,
            TruncI,
            Bitcast,
            IndexCast,
            IndexCastUI,
            SIToFP,
            UIToFP,
            FPToSI,
            FPToUI
        )
    ]
)]
pub enum ArithDialect<'a> {}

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
        accept arith_dialect_cover_0 {
            input: r#"// Expect no conversions, i32 is supported.
func.func @addi_same_i32(%a : i32) -> i32 {
    %x = arith.addi %a, %a : i32
    return %x : i32
}

// Expect no conversions, index is not sized.
func.func @addi_same_index(%a : index) -> index {
    %x = arith.addi %a, %a : index
    return %x : index
}

// Expect no conversions, f64 is not an integer type.
func.func @identity_f64(%a : f64) -> f64 {
    return %a : f64
}

// Expect no conversions, i32 is supported.
func.func @addi_same_vector_i32(%a : vector<2xi32>) -> vector<2xi32> {
    %x = arith.addi %a, %a : vector<2xi32>
    return %x : vector<2xi32>
}

func.func @identity_scalar(%x : i64) -> i64 {
    return %x : i64
}

func.func @identity_vector(%x : vector<4xi64>) -> vector<4xi64> {
    return %x : vector<4xi64>
}

func.func @identity_vector2d(%x : vector<3x4xi64>) -> vector<3x4xi64> {
    return %x : vector<3x4xi64>
}

func.func @call(%a : vector<4xi64>) -> vector<4xi64> {
    %res = func.call @identity_vector(%a) : (vector<4xi64>) -> vector<4xi64>
    return %res : vector<4xi64>
}

func.func @constant_scalar() -> i64 {
    %c0 = arith.constant 0 : i64
    %c1 = arith.constant 4294967296 : i64
    %c2 = arith.constant -7 : i64
    return %c0 : i64
}

func.func @constant_vector() -> vector<3xi64> {
    %c0 = arith.constant dense<4294967296> : vector<3xi64>
    %c1 = arith.constant dense<[0, 1, -2]> : vector<3xi64>
    return %c0 : vector<3xi64>
}

func.func @addi_scalar_a_b(%a : i64, %b : i64) -> i64 {
    %x = arith.addi %a, %b : i64
    return %x : i64
}

func.func @addi_vector_a_b(%a : vector<4xi64>, %b : vector<4xi64>) -> vector<4xi64> {
    %x = arith.addi %a, %b : vector<4xi64>
    return %x : vector<4xi64>
}

func.func @subi_scalar(%a : i64, %b : i64) -> i64 {
    %x = arith.subi %a, %b : i64
    return %x : i64
}

func.func @subi_vector(%a : vector<4xi64>, %b : vector<4xi64>) -> vector<4xi64> {
    %x = arith.subi %a, %b : vector<4xi64>
    return %x : vector<4xi64>
}

func.func @cmpi_eq_scalar(%a : i64, %b : i64) -> i1 {
    %r = arith.cmpi eq, %a, %b : i64
    return %r : i1
}

func.func @cmpi_eq_vector(%a : vector<3xi64>, %b : vector<3xi64>) -> vector<3xi1> {
    %r = arith.cmpi eq, %a, %b : vector<3xi64>
    return %r : vector<3xi1>
}

func.func @cmpi_ne_scalar(%a : i64, %b : i64) -> i1 {
    %r = arith.cmpi ne, %a, %b : i64
    return %r : i1
}

func.func @cmpi_ne_vector(%a : vector<3xi64>, %b : vector<3xi64>) -> vector<3xi1> {
    %r = arith.cmpi ne, %a, %b : vector<3xi64>
    return %r : vector<3xi1>
}

func.func @cmpi_sge_scalar(%a : i64, %b : i64) -> i1 {
    %r = arith.cmpi sge, %a, %b : i64
    return %r : i1
}

func.func @cmpi_sge_vector(%a : vector<3xi64>, %b : vector<3xi64>) -> vector<3xi1> {
    %r = arith.cmpi sge, %a, %b : vector<3xi64>
    return %r : vector<3xi1>
}

func.func @cmpi_sgt_scalar(%a : i64, %b : i64) -> i1 {
    %r = arith.cmpi sgt, %a, %b : i64
    return %r : i1
}

func.func @cmpi_sle_scalar(%a : i64, %b : i64) -> i1 {
    %r = arith.cmpi sle, %a, %b : i64
    return %r : i1
}

func.func @cmpi_slt_scalar(%a : i64, %b : i64) -> i1 {
    %r = arith.cmpi slt, %a, %b : i64
    return %r : i1
}

func.func @cmpi_uge_scalar(%a : i64, %b : i64) -> i1 {
    %r = arith.cmpi uge, %a, %b : i64
    return %r : i1
}

func.func @cmpi_ugt_scalar(%a : i64, %b : i64) -> i1 {
    %r = arith.cmpi ugt, %a, %b : i64
    return %r : i1
}

func.func @cmpi_ule_scalar(%a : i64, %b : i64) -> i1 {
    %r = arith.cmpi ule, %a, %b : i64
    return %r : i1
}

func.func @cmpi_ult_scalar(%a : i64, %b : i64) -> i1 {
    %r = arith.cmpi ult, %a, %b : i64
    return %r : i1
}

func.func @extsi_scalar(%a : i16) -> i64 {
    %r = arith.extsi %a : i16 to i64
    return %r : i64
}

func.func @extsi_vector(%a : vector<3xi16>) -> vector<3xi64> {
    %r = arith.extsi %a : vector<3xi16> to vector<3xi64>
    return %r : vector<3xi64>
}

func.func @extui_scalar1(%a : i16) -> i64 {
    %r = arith.extui %a : i16 to i64
    return %r : i64
}

func.func @extui_scalar2(%a : i32) -> i64 {
    %r = arith.extui %a : i32 to i64
    return %r : i64
}

func.func @extui_vector(%a : vector<3xi16>) -> vector<3xi64> {
    %r = arith.extui %a : vector<3xi16> to vector<3xi64>
    return %r : vector<3xi64>
}

func.func @index_cast_int_to_index_scalar(%a : i64) -> index {
    %r = arith.index_cast %a : i64 to index
    return %r : index
}

func.func @index_cast_int_to_index_vector(%a : vector<3xi64>) -> vector<3xindex> {
    %r = arith.index_cast %a : vector<3xi64> to vector<3xindex>
    return %r : vector<3xindex>
}

func.func @index_castui_int_to_index_scalar(%a : i64) -> index {
    %r = arith.index_castui %a : i64 to index
    return %r : index
}

func.func @index_castui_int_to_index_vector(%a : vector<3xi64>) -> vector<3xindex> {
    %r = arith.index_castui %a : vector<3xi64> to vector<3xindex>
    return %r : vector<3xindex>
}

func.func @index_cast_index_to_int_scalar(%a : index) -> i64 {
    %r = arith.index_cast %a : index to i64
    return %r : i64
}

func.func @index_cast_index_to_int_vector(%a : vector<3xindex>) -> vector<3xi64> {
    %r = arith.index_cast %a : vector<3xindex> to vector<3xi64>
    return %r : vector<3xi64>
}

func.func @index_castui_index_to_int_scalar(%a : index) -> i64 {
    %r = arith.index_castui %a : index to i64
    return %r : i64
}

func.func @index_castui_index_to_int_vector(%a : vector<3xindex>) -> vector<3xi64> {
    %r = arith.index_castui %a : vector<3xindex> to vector<3xi64>
    return %r : vector<3xi64>
}

func.func @trunci_scalar1(%a : i64) -> i32 {
    %b = arith.trunci %a : i64 to i32
    return %b : i32
}

func.func @trunci_scalar2(%a : i64) -> i16 {
    %b = arith.trunci %a : i64 to i16
    return %b : i16
}

func.func @trunci_vector(%a : vector<3xi64>) -> vector<3xi16> {
    %b = arith.trunci %a : vector<3xi64> to vector<3xi16>
    return %b : vector<3xi16>
}

func.func @maxui_scalar(%a : i64, %b : i64) -> i64 {
    %x = arith.maxui %a, %b : i64
    return %x : i64
}

func.func @maxui_vector(%a : vector<3xi64>, %b : vector<3xi64>) -> vector<3xi64> {
    %x = arith.maxui %a, %b : vector<3xi64>
    return %x : vector<3xi64>
}

func.func @maxsi_scalar(%a : i64, %b : i64) -> i64 {
    %x = arith.maxsi %a, %b : i64
    return %x : i64
}

func.func @maxsi_vector(%a : vector<3xi64>, %b : vector<3xi64>) -> vector<3xi64> {
    %x = arith.maxsi %a, %b : vector<3xi64>
    return %x : vector<3xi64>
}

func.func @minui_scalar(%a : i64, %b : i64) -> i64 {
    %x = arith.minui %a, %b : i64
    return %x : i64
}

func.func @minui_vector(%a : vector<3xi64>, %b : vector<3xi64>) -> vector<3xi64> {
    %x = arith.minui %a, %b : vector<3xi64>
    return %x : vector<3xi64>
}

func.func @minsi_scalar(%a : i64, %b : i64) -> i64 {
    %x = arith.minsi %a, %b : i64
    return %x : i64
}

func.func @minsi_vector(%a : vector<3xi64>, %b : vector<3xi64>) -> vector<3xi64> {
    %x = arith.minsi %a, %b : vector<3xi64>
    return %x : vector<3xi64>
}

func.func @select_scalar(%a : i64, %b : i64, %c : i1) -> i64 {
    %r = arith.select %c, %a, %b : i64
    return %r : i64
}

func.func @select_vector_whole(%a : vector<3xi64>, %b : vector<3xi64>, %c : i1) -> vector<3xi64> {
    %r = arith.select %c, %a, %b : vector<3xi64>
    return %r : vector<3xi64>
}

func.func @select_vector_elementwise(%a : vector<3xi64>, %b : vector<3xi64>, %c : vector<3xi1>) -> vector<3xi64> {
    %r = arith.select %c, %a, %b : vector<3xi1>, vector<3xi64>
    return %r : vector<3xi64>
}

//
//
func.func @muli_scalar(%a : i64, %b : i64) -> i64 {
    %m = arith.muli %a, %b : i64
    return %m : i64
}

func.func @muli_vector(%a : vector<3xi64>, %b : vector<3xi64>) -> vector<3xi64> {
    %m = arith.muli %a, %b : vector<3xi64>
    return %m : vector<3xi64>
}

func.func @shli_scalar(%a : i64, %b : i64) -> i64 {
    %c = arith.shli %a, %b : i64
    return %c : i64
}

func.func @shli_vector(%a : vector<3xi64>, %b : vector<3xi64>) -> vector<3xi64> {
    %m = arith.shli %a, %b : vector<3xi64>
    return %m : vector<3xi64>
}

func.func @shrui_scalar(%a : i64, %b : i64) -> i64 {
    %c = arith.shrui %a, %b : i64
    return %c : i64
}

func.func @shrui_scalar_cst_2(%a : i64) -> i64 {
    %b = arith.constant 2 : i64
    %c = arith.shrui %a, %b : i64
    return %c : i64
}

func.func @shrui_scalar_cst_36(%a : i64) -> i64 {
    %b = arith.constant 36 : i64
    %c = arith.shrui %a, %b : i64
    return %c : i64
}

func.func @shrui_vector(%a : vector<3xi64>, %b : vector<3xi64>) -> vector<3xi64> {
    %m = arith.shrui %a, %b : vector<3xi64>
    return %m : vector<3xi64>
}

func.func @shrsi_scalar(%a : i64, %b : i64) -> i64 {
    %c = arith.shrsi %a, %b : i64
    return %c : i64
}

func.func @shrsi_vector(%a : vector<3xi64>, %b : vector<3xi64>) -> vector<3xi64> {
    %m = arith.shrsi %a, %b : vector<3xi64>
    return %m : vector<3xi64>
}

func.func @andi_scalar_a_b(%a : i64, %b : i64) -> i64 {
    %x = arith.andi %a, %b : i64
    return %x : i64
}

func.func @andi_vector_a_b(%a : vector<3xi64>, %b : vector<3xi64>) -> vector<3xi64> {
    %x = arith.andi %a, %b : vector<3xi64>
    return %x : vector<3xi64>
}

func.func @ori_scalar_a_b(%a : i64, %b : i64) -> i64 {
    %x = arith.ori %a, %b : i64
    return %x : i64
}

func.func @ori_vector_a_b(%a : vector<3xi64>, %b : vector<3xi64>) -> vector<3xi64> {
    %x = arith.ori %a, %b : vector<3xi64>
    return %x : vector<3xi64>
}

func.func @xori_scalar_a_b(%a : i64, %b : i64) -> i64 {
    %x = arith.xori %a, %b : i64
    return %x : i64
}

func.func @xori_vector_a_b(%a : vector<3xi64>, %b : vector<3xi64>) -> vector<3xi64> {
    %x = arith.xori %a, %b : vector<3xi64>
    return %x : vector<3xi64>
}

func.func @uitofp_i64_f64(%a : i64) -> f64 {
    %r = arith.uitofp %a : i64 to f64
    return %r : f64
}

func.func @uitofp_i64_f64_vector(%a : vector<3xi64>) -> vector<3xf64> {
    %r = arith.uitofp %a : vector<3xi64> to vector<3xf64>
    return %r : vector<3xf64>
}

func.func @uitofp_i64_f16(%a : i64) -> f16 {
    %r = arith.uitofp %a : i64 to f16
    return %r : f16
}

func.func @sitofp_i64_f64(%a : i64) -> f64 {
    %r = arith.sitofp %a : i64 to f64
    return %r : f64
}

func.func @sitofp_i64_f64_vector(%a : vector<3xi64>) -> vector<3xf64> {
    %r = arith.sitofp %a : vector<3xi64> to vector<3xf64>
    return %r : vector<3xf64>
}

func.func @fptoui_i64_f64(%a : f64) -> i64 {
    %r = arith.fptoui %a : f64 to i64
    return %r : i64
}

func.func @fptoui_i64_f64_vector(%a : vector<3xf64>) -> vector<3xi64> {
    %r = arith.fptoui %a : vector<3xf64> to vector<3xi64>
    return %r : vector<3xi64>
}

// This generates lines that are already verified by other patterns.
// We do not re-verify these and just check for the wrapper around fptoui by following its low part.
func.func @fptosi_i64_f64(%a : f64) -> i64 {
    %r = arith.fptosi %a : f64 to i64
    return %r : i64
}

// Same as the non-vector one, we don't re-verify.
func.func @fptosi_i64_f64_vector(%a : vector<3xf64>) -> vector<3xi64> {
    %r = arith.fptosi %a : vector<3xf64> to vector<3xi64>
    return %r : vector<3xi64>
}
"#,
            custom: r#"module {
  func.func @addi_same_i32(%arg0: i32) -> i32 {
    %0 = arith.addi %arg0, %arg0 : i32
    return %0 : i32
  }
  func.func @addi_same_index(%arg0: index) -> index {
    %0 = arith.addi %arg0, %arg0 : index
    return %0 : index
  }
  func.func @identity_f64(%arg0: f64) -> f64 {
    return %arg0 : f64
  }
  func.func @addi_same_vector_i32(%arg0: vector<2xi32>) -> vector<2xi32> {
    %0 = arith.addi %arg0, %arg0 : vector<2xi32>
    return %0 : vector<2xi32>
  }
  func.func @identity_scalar(%arg0: i64) -> i64 {
    return %arg0 : i64
  }
  func.func @identity_vector(%arg0: vector<4xi64>) -> vector<4xi64> {
    return %arg0 : vector<4xi64>
  }
  func.func @identity_vector2d(%arg0: vector<3x4xi64>) -> vector<3x4xi64> {
    return %arg0 : vector<3x4xi64>
  }
  func.func @call(%arg0: vector<4xi64>) -> vector<4xi64> {
    %0 = call @identity_vector(%arg0) : (vector<4xi64>) -> vector<4xi64>
    return %0 : vector<4xi64>
  }
  func.func @constant_scalar() -> i64 {
    %c0_i64 = arith.constant 0 : i64
    %c4294967296_i64 = arith.constant 4294967296 : i64
    %c-7_i64 = arith.constant -7 : i64
    return %c0_i64 : i64
  }
  func.func @constant_vector() -> vector<3xi64> {
    %cst = arith.constant dense<4294967296> : vector<3xi64>
    %cst_0 = arith.constant dense<[0, 1, -2]> : vector<3xi64>
    return %cst : vector<3xi64>
  }
  func.func @addi_scalar_a_b(%arg0: i64, %arg1: i64) -> i64 {
    %0 = arith.addi %arg0, %arg1 : i64
    return %0 : i64
  }
  func.func @addi_vector_a_b(%arg0: vector<4xi64>, %arg1: vector<4xi64>) -> vector<4xi64> {
    %0 = arith.addi %arg0, %arg1 : vector<4xi64>
    return %0 : vector<4xi64>
  }
  func.func @subi_scalar(%arg0: i64, %arg1: i64) -> i64 {
    %0 = arith.subi %arg0, %arg1 : i64
    return %0 : i64
  }
  func.func @subi_vector(%arg0: vector<4xi64>, %arg1: vector<4xi64>) -> vector<4xi64> {
    %0 = arith.subi %arg0, %arg1 : vector<4xi64>
    return %0 : vector<4xi64>
  }
  func.func @cmpi_eq_scalar(%arg0: i64, %arg1: i64) -> i1 {
    %0 = arith.cmpi eq, %arg0, %arg1 : i64
    return %0 : i1
  }
  func.func @cmpi_eq_vector(%arg0: vector<3xi64>, %arg1: vector<3xi64>) -> vector<3xi1> {
    %0 = arith.cmpi eq, %arg0, %arg1 : vector<3xi64>
    return %0 : vector<3xi1>
  }
  func.func @cmpi_ne_scalar(%arg0: i64, %arg1: i64) -> i1 {
    %0 = arith.cmpi ne, %arg0, %arg1 : i64
    return %0 : i1
  }
  func.func @cmpi_ne_vector(%arg0: vector<3xi64>, %arg1: vector<3xi64>) -> vector<3xi1> {
    %0 = arith.cmpi ne, %arg0, %arg1 : vector<3xi64>
    return %0 : vector<3xi1>
  }
  func.func @cmpi_sge_scalar(%arg0: i64, %arg1: i64) -> i1 {
    %0 = arith.cmpi sge, %arg0, %arg1 : i64
    return %0 : i1
  }
  func.func @cmpi_sge_vector(%arg0: vector<3xi64>, %arg1: vector<3xi64>) -> vector<3xi1> {
    %0 = arith.cmpi sge, %arg0, %arg1 : vector<3xi64>
    return %0 : vector<3xi1>
  }
  func.func @cmpi_sgt_scalar(%arg0: i64, %arg1: i64) -> i1 {
    %0 = arith.cmpi sgt, %arg0, %arg1 : i64
    return %0 : i1
  }
  func.func @cmpi_sle_scalar(%arg0: i64, %arg1: i64) -> i1 {
    %0 = arith.cmpi sle, %arg0, %arg1 : i64
    return %0 : i1
  }
  func.func @cmpi_slt_scalar(%arg0: i64, %arg1: i64) -> i1 {
    %0 = arith.cmpi slt, %arg0, %arg1 : i64
    return %0 : i1
  }
  func.func @cmpi_uge_scalar(%arg0: i64, %arg1: i64) -> i1 {
    %0 = arith.cmpi uge, %arg0, %arg1 : i64
    return %0 : i1
  }
  func.func @cmpi_ugt_scalar(%arg0: i64, %arg1: i64) -> i1 {
    %0 = arith.cmpi ugt, %arg0, %arg1 : i64
    return %0 : i1
  }
  func.func @cmpi_ule_scalar(%arg0: i64, %arg1: i64) -> i1 {
    %0 = arith.cmpi ule, %arg0, %arg1 : i64
    return %0 : i1
  }
  func.func @cmpi_ult_scalar(%arg0: i64, %arg1: i64) -> i1 {
    %0 = arith.cmpi ult, %arg0, %arg1 : i64
    return %0 : i1
  }
  func.func @extsi_scalar(%arg0: i16) -> i64 {
    %0 = arith.extsi %arg0 : i16 to i64
    return %0 : i64
  }
  func.func @extsi_vector(%arg0: vector<3xi16>) -> vector<3xi64> {
    %0 = arith.extsi %arg0 : vector<3xi16> to vector<3xi64>
    return %0 : vector<3xi64>
  }
  func.func @extui_scalar1(%arg0: i16) -> i64 {
    %0 = arith.extui %arg0 : i16 to i64
    return %0 : i64
  }
  func.func @extui_scalar2(%arg0: i32) -> i64 {
    %0 = arith.extui %arg0 : i32 to i64
    return %0 : i64
  }
  func.func @extui_vector(%arg0: vector<3xi16>) -> vector<3xi64> {
    %0 = arith.extui %arg0 : vector<3xi16> to vector<3xi64>
    return %0 : vector<3xi64>
  }
  func.func @index_cast_int_to_index_scalar(%arg0: i64) -> index {
    %0 = arith.index_cast %arg0 : i64 to index
    return %0 : index
  }
  func.func @index_cast_int_to_index_vector(%arg0: vector<3xi64>) -> vector<3xindex> {
    %0 = arith.index_cast %arg0 : vector<3xi64> to vector<3xindex>
    return %0 : vector<3xindex>
  }
  func.func @index_castui_int_to_index_scalar(%arg0: i64) -> index {
    %0 = arith.index_castui %arg0 : i64 to index
    return %0 : index
  }
  func.func @index_castui_int_to_index_vector(%arg0: vector<3xi64>) -> vector<3xindex> {
    %0 = arith.index_castui %arg0 : vector<3xi64> to vector<3xindex>
    return %0 : vector<3xindex>
  }
  func.func @index_cast_index_to_int_scalar(%arg0: index) -> i64 {
    %0 = arith.index_cast %arg0 : index to i64
    return %0 : i64
  }
  func.func @index_cast_index_to_int_vector(%arg0: vector<3xindex>) -> vector<3xi64> {
    %0 = arith.index_cast %arg0 : vector<3xindex> to vector<3xi64>
    return %0 : vector<3xi64>
  }
  func.func @index_castui_index_to_int_scalar(%arg0: index) -> i64 {
    %0 = arith.index_castui %arg0 : index to i64
    return %0 : i64
  }
  func.func @index_castui_index_to_int_vector(%arg0: vector<3xindex>) -> vector<3xi64> {
    %0 = arith.index_castui %arg0 : vector<3xindex> to vector<3xi64>
    return %0 : vector<3xi64>
  }
  func.func @trunci_scalar1(%arg0: i64) -> i32 {
    %0 = arith.trunci %arg0 : i64 to i32
    return %0 : i32
  }
  func.func @trunci_scalar2(%arg0: i64) -> i16 {
    %0 = arith.trunci %arg0 : i64 to i16
    return %0 : i16
  }
  func.func @trunci_vector(%arg0: vector<3xi64>) -> vector<3xi16> {
    %0 = arith.trunci %arg0 : vector<3xi64> to vector<3xi16>
    return %0 : vector<3xi16>
  }
  func.func @maxui_scalar(%arg0: i64, %arg1: i64) -> i64 {
    %0 = arith.maxui %arg0, %arg1 : i64
    return %0 : i64
  }
  func.func @maxui_vector(%arg0: vector<3xi64>, %arg1: vector<3xi64>) -> vector<3xi64> {
    %0 = arith.maxui %arg0, %arg1 : vector<3xi64>
    return %0 : vector<3xi64>
  }
  func.func @maxsi_scalar(%arg0: i64, %arg1: i64) -> i64 {
    %0 = arith.maxsi %arg0, %arg1 : i64
    return %0 : i64
  }
  func.func @maxsi_vector(%arg0: vector<3xi64>, %arg1: vector<3xi64>) -> vector<3xi64> {
    %0 = arith.maxsi %arg0, %arg1 : vector<3xi64>
    return %0 : vector<3xi64>
  }
  func.func @minui_scalar(%arg0: i64, %arg1: i64) -> i64 {
    %0 = arith.minui %arg0, %arg1 : i64
    return %0 : i64
  }
  func.func @minui_vector(%arg0: vector<3xi64>, %arg1: vector<3xi64>) -> vector<3xi64> {
    %0 = arith.minui %arg0, %arg1 : vector<3xi64>
    return %0 : vector<3xi64>
  }
  func.func @minsi_scalar(%arg0: i64, %arg1: i64) -> i64 {
    %0 = arith.minsi %arg0, %arg1 : i64
    return %0 : i64
  }
  func.func @minsi_vector(%arg0: vector<3xi64>, %arg1: vector<3xi64>) -> vector<3xi64> {
    %0 = arith.minsi %arg0, %arg1 : vector<3xi64>
    return %0 : vector<3xi64>
  }
  func.func @select_scalar(%arg0: i64, %arg1: i64, %arg2: i1) -> i64 {
    %0 = arith.select %arg2, %arg0, %arg1 : i64
    return %0 : i64
  }
  func.func @select_vector_whole(%arg0: vector<3xi64>, %arg1: vector<3xi64>, %arg2: i1) -> vector<3xi64> {
    %0 = arith.select %arg2, %arg0, %arg1 : vector<3xi64>
    return %0 : vector<3xi64>
  }
  func.func @select_vector_elementwise(%arg0: vector<3xi64>, %arg1: vector<3xi64>, %arg2: vector<3xi1>) -> vector<3xi64> {
    %0 = arith.select %arg2, %arg0, %arg1 : vector<3xi1>, vector<3xi64>
    return %0 : vector<3xi64>
  }
  func.func @muli_scalar(%arg0: i64, %arg1: i64) -> i64 {
    %0 = arith.muli %arg0, %arg1 : i64
    return %0 : i64
  }
  func.func @muli_vector(%arg0: vector<3xi64>, %arg1: vector<3xi64>) -> vector<3xi64> {
    %0 = arith.muli %arg0, %arg1 : vector<3xi64>
    return %0 : vector<3xi64>
  }
  func.func @shli_scalar(%arg0: i64, %arg1: i64) -> i64 {
    %0 = arith.shli %arg0, %arg1 : i64
    return %0 : i64
  }
  func.func @shli_vector(%arg0: vector<3xi64>, %arg1: vector<3xi64>) -> vector<3xi64> {
    %0 = arith.shli %arg0, %arg1 : vector<3xi64>
    return %0 : vector<3xi64>
  }
  func.func @shrui_scalar(%arg0: i64, %arg1: i64) -> i64 {
    %0 = arith.shrui %arg0, %arg1 : i64
    return %0 : i64
  }
  func.func @shrui_scalar_cst_2(%arg0: i64) -> i64 {
    %c2_i64 = arith.constant 2 : i64
    %0 = arith.shrui %arg0, %c2_i64 : i64
    return %0 : i64
  }
  func.func @shrui_scalar_cst_36(%arg0: i64) -> i64 {
    %c36_i64 = arith.constant 36 : i64
    %0 = arith.shrui %arg0, %c36_i64 : i64
    return %0 : i64
  }
  func.func @shrui_vector(%arg0: vector<3xi64>, %arg1: vector<3xi64>) -> vector<3xi64> {
    %0 = arith.shrui %arg0, %arg1 : vector<3xi64>
    return %0 : vector<3xi64>
  }
  func.func @shrsi_scalar(%arg0: i64, %arg1: i64) -> i64 {
    %0 = arith.shrsi %arg0, %arg1 : i64
    return %0 : i64
  }
  func.func @shrsi_vector(%arg0: vector<3xi64>, %arg1: vector<3xi64>) -> vector<3xi64> {
    %0 = arith.shrsi %arg0, %arg1 : vector<3xi64>
    return %0 : vector<3xi64>
  }
  func.func @andi_scalar_a_b(%arg0: i64, %arg1: i64) -> i64 {
    %0 = arith.andi %arg0, %arg1 : i64
    return %0 : i64
  }
  func.func @andi_vector_a_b(%arg0: vector<3xi64>, %arg1: vector<3xi64>) -> vector<3xi64> {
    %0 = arith.andi %arg0, %arg1 : vector<3xi64>
    return %0 : vector<3xi64>
  }
  func.func @ori_scalar_a_b(%arg0: i64, %arg1: i64) -> i64 {
    %0 = arith.ori %arg0, %arg1 : i64
    return %0 : i64
  }
  func.func @ori_vector_a_b(%arg0: vector<3xi64>, %arg1: vector<3xi64>) -> vector<3xi64> {
    %0 = arith.ori %arg0, %arg1 : vector<3xi64>
    return %0 : vector<3xi64>
  }
  func.func @xori_scalar_a_b(%arg0: i64, %arg1: i64) -> i64 {
    %0 = arith.xori %arg0, %arg1 : i64
    return %0 : i64
  }
  func.func @xori_vector_a_b(%arg0: vector<3xi64>, %arg1: vector<3xi64>) -> vector<3xi64> {
    %0 = arith.xori %arg0, %arg1 : vector<3xi64>
    return %0 : vector<3xi64>
  }
  func.func @uitofp_i64_f64(%arg0: i64) -> f64 {
    %0 = arith.uitofp %arg0 : i64 to f64
    return %0 : f64
  }
  func.func @uitofp_i64_f64_vector(%arg0: vector<3xi64>) -> vector<3xf64> {
    %0 = arith.uitofp %arg0 : vector<3xi64> to vector<3xf64>
    return %0 : vector<3xf64>
  }
  func.func @uitofp_i64_f16(%arg0: i64) -> f16 {
    %0 = arith.uitofp %arg0 : i64 to f16
    return %0 : f16
  }
  func.func @sitofp_i64_f64(%arg0: i64) -> f64 {
    %0 = arith.sitofp %arg0 : i64 to f64
    return %0 : f64
  }
  func.func @sitofp_i64_f64_vector(%arg0: vector<3xi64>) -> vector<3xf64> {
    %0 = arith.sitofp %arg0 : vector<3xi64> to vector<3xf64>
    return %0 : vector<3xf64>
  }
  func.func @fptoui_i64_f64(%arg0: f64) -> i64 {
    %0 = arith.fptoui %arg0 : f64 to i64
    return %0 : i64
  }
  func.func @fptoui_i64_f64_vector(%arg0: vector<3xf64>) -> vector<3xi64> {
    %0 = arith.fptoui %arg0 : vector<3xf64> to vector<3xi64>
    return %0 : vector<3xi64>
  }
  func.func @fptosi_i64_f64(%arg0: f64) -> i64 {
    %0 = arith.fptosi %arg0 : f64 to i64
    return %0 : i64
  }
  func.func @fptosi_i64_f64_vector(%arg0: vector<3xf64>) -> vector<3xi64> {
    %0 = arith.fptosi %arg0 : vector<3xf64> to vector<3xi64>
    return %0 : vector<3xi64>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32) -> i32, sym_name = "addi_same_i32"}> ({
  ^bb0(%arg121: i32):
    %79 = "arith.addi"(%arg121, %arg121) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
    "func.return"(%79) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (index) -> index, sym_name = "addi_same_index"}> ({
  ^bb0(%arg120: index):
    %78 = "arith.addi"(%arg120, %arg120) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
    "func.return"(%78) : (index) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f64) -> f64, sym_name = "identity_f64"}> ({
  ^bb0(%arg119: f64):
    "func.return"(%arg119) : (f64) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<2xi32>) -> vector<2xi32>, sym_name = "addi_same_vector_i32"}> ({
  ^bb0(%arg118: vector<2xi32>):
    %77 = "arith.addi"(%arg118, %arg118) <{overflowFlags = #arith.overflow<none>}> : (vector<2xi32>, vector<2xi32>) -> vector<2xi32>
    "func.return"(%77) : (vector<2xi32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i64) -> i64, sym_name = "identity_scalar"}> ({
  ^bb0(%arg117: i64):
    "func.return"(%arg117) : (i64) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4xi64>) -> vector<4xi64>, sym_name = "identity_vector"}> ({
  ^bb0(%arg116: vector<4xi64>):
    "func.return"(%arg116) : (vector<4xi64>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<3x4xi64>) -> vector<3x4xi64>, sym_name = "identity_vector2d"}> ({
  ^bb0(%arg115: vector<3x4xi64>):
    "func.return"(%arg115) : (vector<3x4xi64>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4xi64>) -> vector<4xi64>, sym_name = "call"}> ({
  ^bb0(%arg114: vector<4xi64>):
    %76 = "func.call"(%arg114) <{callee = @identity_vector}> : (vector<4xi64>) -> vector<4xi64>
    "func.return"(%76) : (vector<4xi64>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> i64, sym_name = "constant_scalar"}> ({
    %73 = "arith.constant"() <{value = 0 : i64}> : () -> i64
    %74 = "arith.constant"() <{value = 4294967296 : i64}> : () -> i64
    %75 = "arith.constant"() <{value = -7 : i64}> : () -> i64
    "func.return"(%73) : (i64) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> vector<3xi64>, sym_name = "constant_vector"}> ({
    %71 = "arith.constant"() <{value = dense<4294967296> : vector<3xi64>}> : () -> vector<3xi64>
    %72 = "arith.constant"() <{value = dense<[0, 1, -2]> : vector<3xi64>}> : () -> vector<3xi64>
    "func.return"(%71) : (vector<3xi64>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i64, i64) -> i64, sym_name = "addi_scalar_a_b"}> ({
  ^bb0(%arg112: i64, %arg113: i64):
    %70 = "arith.addi"(%arg112, %arg113) <{overflowFlags = #arith.overflow<none>}> : (i64, i64) -> i64
    "func.return"(%70) : (i64) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4xi64>, vector<4xi64>) -> vector<4xi64>, sym_name = "addi_vector_a_b"}> ({
  ^bb0(%arg110: vector<4xi64>, %arg111: vector<4xi64>):
    %69 = "arith.addi"(%arg110, %arg111) <{overflowFlags = #arith.overflow<none>}> : (vector<4xi64>, vector<4xi64>) -> vector<4xi64>
    "func.return"(%69) : (vector<4xi64>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i64, i64) -> i64, sym_name = "subi_scalar"}> ({
  ^bb0(%arg108: i64, %arg109: i64):
    %68 = "arith.subi"(%arg108, %arg109) <{overflowFlags = #arith.overflow<none>}> : (i64, i64) -> i64
    "func.return"(%68) : (i64) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4xi64>, vector<4xi64>) -> vector<4xi64>, sym_name = "subi_vector"}> ({
  ^bb0(%arg106: vector<4xi64>, %arg107: vector<4xi64>):
    %67 = "arith.subi"(%arg106, %arg107) <{overflowFlags = #arith.overflow<none>}> : (vector<4xi64>, vector<4xi64>) -> vector<4xi64>
    "func.return"(%67) : (vector<4xi64>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i64, i64) -> i1, sym_name = "cmpi_eq_scalar"}> ({
  ^bb0(%arg104: i64, %arg105: i64):
    %66 = "arith.cmpi"(%arg104, %arg105) <{predicate = 0 : i64}> : (i64, i64) -> i1
    "func.return"(%66) : (i1) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<3xi64>, vector<3xi64>) -> vector<3xi1>, sym_name = "cmpi_eq_vector"}> ({
  ^bb0(%arg102: vector<3xi64>, %arg103: vector<3xi64>):
    %65 = "arith.cmpi"(%arg102, %arg103) <{predicate = 0 : i64}> : (vector<3xi64>, vector<3xi64>) -> vector<3xi1>
    "func.return"(%65) : (vector<3xi1>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i64, i64) -> i1, sym_name = "cmpi_ne_scalar"}> ({
  ^bb0(%arg100: i64, %arg101: i64):
    %64 = "arith.cmpi"(%arg100, %arg101) <{predicate = 1 : i64}> : (i64, i64) -> i1
    "func.return"(%64) : (i1) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<3xi64>, vector<3xi64>) -> vector<3xi1>, sym_name = "cmpi_ne_vector"}> ({
  ^bb0(%arg98: vector<3xi64>, %arg99: vector<3xi64>):
    %63 = "arith.cmpi"(%arg98, %arg99) <{predicate = 1 : i64}> : (vector<3xi64>, vector<3xi64>) -> vector<3xi1>
    "func.return"(%63) : (vector<3xi1>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i64, i64) -> i1, sym_name = "cmpi_sge_scalar"}> ({
  ^bb0(%arg96: i64, %arg97: i64):
    %62 = "arith.cmpi"(%arg96, %arg97) <{predicate = 5 : i64}> : (i64, i64) -> i1
    "func.return"(%62) : (i1) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<3xi64>, vector<3xi64>) -> vector<3xi1>, sym_name = "cmpi_sge_vector"}> ({
  ^bb0(%arg94: vector<3xi64>, %arg95: vector<3xi64>):
    %61 = "arith.cmpi"(%arg94, %arg95) <{predicate = 5 : i64}> : (vector<3xi64>, vector<3xi64>) -> vector<3xi1>
    "func.return"(%61) : (vector<3xi1>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i64, i64) -> i1, sym_name = "cmpi_sgt_scalar"}> ({
  ^bb0(%arg92: i64, %arg93: i64):
    %60 = "arith.cmpi"(%arg92, %arg93) <{predicate = 4 : i64}> : (i64, i64) -> i1
    "func.return"(%60) : (i1) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i64, i64) -> i1, sym_name = "cmpi_sle_scalar"}> ({
  ^bb0(%arg90: i64, %arg91: i64):
    %59 = "arith.cmpi"(%arg90, %arg91) <{predicate = 3 : i64}> : (i64, i64) -> i1
    "func.return"(%59) : (i1) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i64, i64) -> i1, sym_name = "cmpi_slt_scalar"}> ({
  ^bb0(%arg88: i64, %arg89: i64):
    %58 = "arith.cmpi"(%arg88, %arg89) <{predicate = 2 : i64}> : (i64, i64) -> i1
    "func.return"(%58) : (i1) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i64, i64) -> i1, sym_name = "cmpi_uge_scalar"}> ({
  ^bb0(%arg86: i64, %arg87: i64):
    %57 = "arith.cmpi"(%arg86, %arg87) <{predicate = 9 : i64}> : (i64, i64) -> i1
    "func.return"(%57) : (i1) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i64, i64) -> i1, sym_name = "cmpi_ugt_scalar"}> ({
  ^bb0(%arg84: i64, %arg85: i64):
    %56 = "arith.cmpi"(%arg84, %arg85) <{predicate = 8 : i64}> : (i64, i64) -> i1
    "func.return"(%56) : (i1) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i64, i64) -> i1, sym_name = "cmpi_ule_scalar"}> ({
  ^bb0(%arg82: i64, %arg83: i64):
    %55 = "arith.cmpi"(%arg82, %arg83) <{predicate = 7 : i64}> : (i64, i64) -> i1
    "func.return"(%55) : (i1) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i64, i64) -> i1, sym_name = "cmpi_ult_scalar"}> ({
  ^bb0(%arg80: i64, %arg81: i64):
    %54 = "arith.cmpi"(%arg80, %arg81) <{predicate = 6 : i64}> : (i64, i64) -> i1
    "func.return"(%54) : (i1) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i16) -> i64, sym_name = "extsi_scalar"}> ({
  ^bb0(%arg79: i16):
    %53 = "arith.extsi"(%arg79) : (i16) -> i64
    "func.return"(%53) : (i64) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<3xi16>) -> vector<3xi64>, sym_name = "extsi_vector"}> ({
  ^bb0(%arg78: vector<3xi16>):
    %52 = "arith.extsi"(%arg78) : (vector<3xi16>) -> vector<3xi64>
    "func.return"(%52) : (vector<3xi64>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i16) -> i64, sym_name = "extui_scalar1"}> ({
  ^bb0(%arg77: i16):
    %51 = "arith.extui"(%arg77) : (i16) -> i64
    "func.return"(%51) : (i64) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32) -> i64, sym_name = "extui_scalar2"}> ({
  ^bb0(%arg76: i32):
    %50 = "arith.extui"(%arg76) : (i32) -> i64
    "func.return"(%50) : (i64) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<3xi16>) -> vector<3xi64>, sym_name = "extui_vector"}> ({
  ^bb0(%arg75: vector<3xi16>):
    %49 = "arith.extui"(%arg75) : (vector<3xi16>) -> vector<3xi64>
    "func.return"(%49) : (vector<3xi64>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i64) -> index, sym_name = "index_cast_int_to_index_scalar"}> ({
  ^bb0(%arg74: i64):
    %48 = "arith.index_cast"(%arg74) : (i64) -> index
    "func.return"(%48) : (index) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<3xi64>) -> vector<3xindex>, sym_name = "index_cast_int_to_index_vector"}> ({
  ^bb0(%arg73: vector<3xi64>):
    %47 = "arith.index_cast"(%arg73) : (vector<3xi64>) -> vector<3xindex>
    "func.return"(%47) : (vector<3xindex>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i64) -> index, sym_name = "index_castui_int_to_index_scalar"}> ({
  ^bb0(%arg72: i64):
    %46 = "arith.index_castui"(%arg72) : (i64) -> index
    "func.return"(%46) : (index) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<3xi64>) -> vector<3xindex>, sym_name = "index_castui_int_to_index_vector"}> ({
  ^bb0(%arg71: vector<3xi64>):
    %45 = "arith.index_castui"(%arg71) : (vector<3xi64>) -> vector<3xindex>
    "func.return"(%45) : (vector<3xindex>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (index) -> i64, sym_name = "index_cast_index_to_int_scalar"}> ({
  ^bb0(%arg70: index):
    %44 = "arith.index_cast"(%arg70) : (index) -> i64
    "func.return"(%44) : (i64) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<3xindex>) -> vector<3xi64>, sym_name = "index_cast_index_to_int_vector"}> ({
  ^bb0(%arg69: vector<3xindex>):
    %43 = "arith.index_cast"(%arg69) : (vector<3xindex>) -> vector<3xi64>
    "func.return"(%43) : (vector<3xi64>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (index) -> i64, sym_name = "index_castui_index_to_int_scalar"}> ({
  ^bb0(%arg68: index):
    %42 = "arith.index_castui"(%arg68) : (index) -> i64
    "func.return"(%42) : (i64) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<3xindex>) -> vector<3xi64>, sym_name = "index_castui_index_to_int_vector"}> ({
  ^bb0(%arg67: vector<3xindex>):
    %41 = "arith.index_castui"(%arg67) : (vector<3xindex>) -> vector<3xi64>
    "func.return"(%41) : (vector<3xi64>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i64) -> i32, sym_name = "trunci_scalar1"}> ({
  ^bb0(%arg66: i64):
    %40 = "arith.trunci"(%arg66) <{overflowFlags = #arith.overflow<none>}> : (i64) -> i32
    "func.return"(%40) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i64) -> i16, sym_name = "trunci_scalar2"}> ({
  ^bb0(%arg65: i64):
    %39 = "arith.trunci"(%arg65) <{overflowFlags = #arith.overflow<none>}> : (i64) -> i16
    "func.return"(%39) : (i16) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<3xi64>) -> vector<3xi16>, sym_name = "trunci_vector"}> ({
  ^bb0(%arg64: vector<3xi64>):
    %38 = "arith.trunci"(%arg64) <{overflowFlags = #arith.overflow<none>}> : (vector<3xi64>) -> vector<3xi16>
    "func.return"(%38) : (vector<3xi16>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i64, i64) -> i64, sym_name = "maxui_scalar"}> ({
  ^bb0(%arg62: i64, %arg63: i64):
    %37 = "arith.maxui"(%arg62, %arg63) : (i64, i64) -> i64
    "func.return"(%37) : (i64) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<3xi64>, vector<3xi64>) -> vector<3xi64>, sym_name = "maxui_vector"}> ({
  ^bb0(%arg60: vector<3xi64>, %arg61: vector<3xi64>):
    %36 = "arith.maxui"(%arg60, %arg61) : (vector<3xi64>, vector<3xi64>) -> vector<3xi64>
    "func.return"(%36) : (vector<3xi64>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i64, i64) -> i64, sym_name = "maxsi_scalar"}> ({
  ^bb0(%arg58: i64, %arg59: i64):
    %35 = "arith.maxsi"(%arg58, %arg59) : (i64, i64) -> i64
    "func.return"(%35) : (i64) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<3xi64>, vector<3xi64>) -> vector<3xi64>, sym_name = "maxsi_vector"}> ({
  ^bb0(%arg56: vector<3xi64>, %arg57: vector<3xi64>):
    %34 = "arith.maxsi"(%arg56, %arg57) : (vector<3xi64>, vector<3xi64>) -> vector<3xi64>
    "func.return"(%34) : (vector<3xi64>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i64, i64) -> i64, sym_name = "minui_scalar"}> ({
  ^bb0(%arg54: i64, %arg55: i64):
    %33 = "arith.minui"(%arg54, %arg55) : (i64, i64) -> i64
    "func.return"(%33) : (i64) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<3xi64>, vector<3xi64>) -> vector<3xi64>, sym_name = "minui_vector"}> ({
  ^bb0(%arg52: vector<3xi64>, %arg53: vector<3xi64>):
    %32 = "arith.minui"(%arg52, %arg53) : (vector<3xi64>, vector<3xi64>) -> vector<3xi64>
    "func.return"(%32) : (vector<3xi64>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i64, i64) -> i64, sym_name = "minsi_scalar"}> ({
  ^bb0(%arg50: i64, %arg51: i64):
    %31 = "arith.minsi"(%arg50, %arg51) : (i64, i64) -> i64
    "func.return"(%31) : (i64) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<3xi64>, vector<3xi64>) -> vector<3xi64>, sym_name = "minsi_vector"}> ({
  ^bb0(%arg48: vector<3xi64>, %arg49: vector<3xi64>):
    %30 = "arith.minsi"(%arg48, %arg49) : (vector<3xi64>, vector<3xi64>) -> vector<3xi64>
    "func.return"(%30) : (vector<3xi64>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i64, i64, i1) -> i64, sym_name = "select_scalar"}> ({
  ^bb0(%arg45: i64, %arg46: i64, %arg47: i1):
    %29 = "arith.select"(%arg47, %arg45, %arg46) : (i1, i64, i64) -> i64
    "func.return"(%29) : (i64) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<3xi64>, vector<3xi64>, i1) -> vector<3xi64>, sym_name = "select_vector_whole"}> ({
  ^bb0(%arg42: vector<3xi64>, %arg43: vector<3xi64>, %arg44: i1):
    %28 = "arith.select"(%arg44, %arg42, %arg43) : (i1, vector<3xi64>, vector<3xi64>) -> vector<3xi64>
    "func.return"(%28) : (vector<3xi64>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<3xi64>, vector<3xi64>, vector<3xi1>) -> vector<3xi64>, sym_name = "select_vector_elementwise"}> ({
  ^bb0(%arg39: vector<3xi64>, %arg40: vector<3xi64>, %arg41: vector<3xi1>):
    %27 = "arith.select"(%arg41, %arg39, %arg40) : (vector<3xi1>, vector<3xi64>, vector<3xi64>) -> vector<3xi64>
    "func.return"(%27) : (vector<3xi64>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i64, i64) -> i64, sym_name = "muli_scalar"}> ({
  ^bb0(%arg37: i64, %arg38: i64):
    %26 = "arith.muli"(%arg37, %arg38) <{overflowFlags = #arith.overflow<none>}> : (i64, i64) -> i64
    "func.return"(%26) : (i64) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<3xi64>, vector<3xi64>) -> vector<3xi64>, sym_name = "muli_vector"}> ({
  ^bb0(%arg35: vector<3xi64>, %arg36: vector<3xi64>):
    %25 = "arith.muli"(%arg35, %arg36) <{overflowFlags = #arith.overflow<none>}> : (vector<3xi64>, vector<3xi64>) -> vector<3xi64>
    "func.return"(%25) : (vector<3xi64>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i64, i64) -> i64, sym_name = "shli_scalar"}> ({
  ^bb0(%arg33: i64, %arg34: i64):
    %24 = "arith.shli"(%arg33, %arg34) <{overflowFlags = #arith.overflow<none>}> : (i64, i64) -> i64
    "func.return"(%24) : (i64) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<3xi64>, vector<3xi64>) -> vector<3xi64>, sym_name = "shli_vector"}> ({
  ^bb0(%arg31: vector<3xi64>, %arg32: vector<3xi64>):
    %23 = "arith.shli"(%arg31, %arg32) <{overflowFlags = #arith.overflow<none>}> : (vector<3xi64>, vector<3xi64>) -> vector<3xi64>
    "func.return"(%23) : (vector<3xi64>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i64, i64) -> i64, sym_name = "shrui_scalar"}> ({
  ^bb0(%arg29: i64, %arg30: i64):
    %22 = "arith.shrui"(%arg29, %arg30) : (i64, i64) -> i64
    "func.return"(%22) : (i64) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i64) -> i64, sym_name = "shrui_scalar_cst_2"}> ({
  ^bb0(%arg28: i64):
    %20 = "arith.constant"() <{value = 2 : i64}> : () -> i64
    %21 = "arith.shrui"(%arg28, %20) : (i64, i64) -> i64
    "func.return"(%21) : (i64) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i64) -> i64, sym_name = "shrui_scalar_cst_36"}> ({
  ^bb0(%arg27: i64):
    %18 = "arith.constant"() <{value = 36 : i64}> : () -> i64
    %19 = "arith.shrui"(%arg27, %18) : (i64, i64) -> i64
    "func.return"(%19) : (i64) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<3xi64>, vector<3xi64>) -> vector<3xi64>, sym_name = "shrui_vector"}> ({
  ^bb0(%arg25: vector<3xi64>, %arg26: vector<3xi64>):
    %17 = "arith.shrui"(%arg25, %arg26) : (vector<3xi64>, vector<3xi64>) -> vector<3xi64>
    "func.return"(%17) : (vector<3xi64>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i64, i64) -> i64, sym_name = "shrsi_scalar"}> ({
  ^bb0(%arg23: i64, %arg24: i64):
    %16 = "arith.shrsi"(%arg23, %arg24) : (i64, i64) -> i64
    "func.return"(%16) : (i64) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<3xi64>, vector<3xi64>) -> vector<3xi64>, sym_name = "shrsi_vector"}> ({
  ^bb0(%arg21: vector<3xi64>, %arg22: vector<3xi64>):
    %15 = "arith.shrsi"(%arg21, %arg22) : (vector<3xi64>, vector<3xi64>) -> vector<3xi64>
    "func.return"(%15) : (vector<3xi64>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i64, i64) -> i64, sym_name = "andi_scalar_a_b"}> ({
  ^bb0(%arg19: i64, %arg20: i64):
    %14 = "arith.andi"(%arg19, %arg20) : (i64, i64) -> i64
    "func.return"(%14) : (i64) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<3xi64>, vector<3xi64>) -> vector<3xi64>, sym_name = "andi_vector_a_b"}> ({
  ^bb0(%arg17: vector<3xi64>, %arg18: vector<3xi64>):
    %13 = "arith.andi"(%arg17, %arg18) : (vector<3xi64>, vector<3xi64>) -> vector<3xi64>
    "func.return"(%13) : (vector<3xi64>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i64, i64) -> i64, sym_name = "ori_scalar_a_b"}> ({
  ^bb0(%arg15: i64, %arg16: i64):
    %12 = "arith.ori"(%arg15, %arg16) : (i64, i64) -> i64
    "func.return"(%12) : (i64) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<3xi64>, vector<3xi64>) -> vector<3xi64>, sym_name = "ori_vector_a_b"}> ({
  ^bb0(%arg13: vector<3xi64>, %arg14: vector<3xi64>):
    %11 = "arith.ori"(%arg13, %arg14) : (vector<3xi64>, vector<3xi64>) -> vector<3xi64>
    "func.return"(%11) : (vector<3xi64>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i64, i64) -> i64, sym_name = "xori_scalar_a_b"}> ({
  ^bb0(%arg11: i64, %arg12: i64):
    %10 = "arith.xori"(%arg11, %arg12) : (i64, i64) -> i64
    "func.return"(%10) : (i64) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<3xi64>, vector<3xi64>) -> vector<3xi64>, sym_name = "xori_vector_a_b"}> ({
  ^bb0(%arg9: vector<3xi64>, %arg10: vector<3xi64>):
    %9 = "arith.xori"(%arg9, %arg10) : (vector<3xi64>, vector<3xi64>) -> vector<3xi64>
    "func.return"(%9) : (vector<3xi64>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i64) -> f64, sym_name = "uitofp_i64_f64"}> ({
  ^bb0(%arg8: i64):
    %8 = "arith.uitofp"(%arg8) : (i64) -> f64
    "func.return"(%8) : (f64) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<3xi64>) -> vector<3xf64>, sym_name = "uitofp_i64_f64_vector"}> ({
  ^bb0(%arg7: vector<3xi64>):
    %7 = "arith.uitofp"(%arg7) : (vector<3xi64>) -> vector<3xf64>
    "func.return"(%7) : (vector<3xf64>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i64) -> f16, sym_name = "uitofp_i64_f16"}> ({
  ^bb0(%arg6: i64):
    %6 = "arith.uitofp"(%arg6) : (i64) -> f16
    "func.return"(%6) : (f16) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i64) -> f64, sym_name = "sitofp_i64_f64"}> ({
  ^bb0(%arg5: i64):
    %5 = "arith.sitofp"(%arg5) : (i64) -> f64
    "func.return"(%5) : (f64) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<3xi64>) -> vector<3xf64>, sym_name = "sitofp_i64_f64_vector"}> ({
  ^bb0(%arg4: vector<3xi64>):
    %4 = "arith.sitofp"(%arg4) : (vector<3xi64>) -> vector<3xf64>
    "func.return"(%4) : (vector<3xf64>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f64) -> i64, sym_name = "fptoui_i64_f64"}> ({
  ^bb0(%arg3: f64):
    %3 = "arith.fptoui"(%arg3) : (f64) -> i64
    "func.return"(%3) : (i64) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<3xf64>) -> vector<3xi64>, sym_name = "fptoui_i64_f64_vector"}> ({
  ^bb0(%arg2: vector<3xf64>):
    %2 = "arith.fptoui"(%arg2) : (vector<3xf64>) -> vector<3xi64>
    "func.return"(%2) : (vector<3xi64>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f64) -> i64, sym_name = "fptosi_i64_f64"}> ({
  ^bb0(%arg1: f64):
    %1 = "arith.fptosi"(%arg1) : (f64) -> i64
    "func.return"(%1) : (i64) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<3xf64>) -> vector<3xi64>, sym_name = "fptosi_i64_f64_vector"}> ({
  ^bb0(%arg0: vector<3xf64>):
    %0 = "arith.fptosi"(%arg0) : (vector<3xf64>) -> vector<3xi64>
    "func.return"(%0) : (vector<3xi64>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept arith_dialect_cover_1 {
            input: r#"//===----------------------------------------------------------------------===//
// arith.select
//===----------------------------------------------------------------------===//

module attributes {
  spirv.target_env = #spirv.target_env<
    #spirv.vce<v1.0, [Int8, Int16, Int64, Float16, Float64, Shader], []>, #spirv.resource_limits<>>
} {

// Check integer operation conversions.
func.func @int32_scalar(%lhs: i32, %rhs: i32) {
  %0 = arith.addi %lhs, %rhs: i32
  %1 = arith.subi %lhs, %rhs: i32
  %2 = arith.muli %lhs, %rhs: i32
  %3 = arith.divsi %lhs, %rhs: i32
  %4 = arith.divui %lhs, %rhs: i32
  %5 = arith.remui %lhs, %rhs: i32
  %6 = arith.maxsi %lhs, %rhs : i32
  %7 = arith.maxui %lhs, %rhs : i32
  %8 = arith.minsi %lhs, %rhs : i32
  %9 = arith.minui %lhs, %rhs : i32
  return
}

func.func @scalar_srem(%lhs: i32, %rhs: i32) {
  %0 = arith.remsi %lhs, %rhs: i32
  return
}

// Check float unary operation conversions.
func.func @float32_unary_scalar(%arg0: f32) {
  %5 = arith.negf %arg0 : f32
  return
}

// Check float binary operation conversions.
func.func @float32_binary_scalar(%lhs: f32, %rhs: f32) {
  %0 = arith.addf %lhs, %rhs: f32
  %1 = arith.subf %lhs, %rhs: f32
  %2 = arith.mulf %lhs, %rhs: f32
  %3 = arith.divf %lhs, %rhs: f32
  %4 = arith.remf %lhs, %rhs: f32
  return
}

func.func @float32_minimumf_scalar(%arg0 : f32, %arg1 : f32) -> f32 {
  %0 = arith.minimumf %arg0, %arg1 : f32
  return %0: f32
}

func.func @float32_minnumf_scalar(%arg0 : f32, %arg1 : f32) -> f32 {
  %0 = arith.minnumf %arg0, %arg1 : f32
  return %0: f32
}

func.func @float32_maximumf_scalar(%arg0 : vector<2xf32>, %arg1 : vector<2xf32>) -> vector<2xf32> {
  %0 = arith.maximumf %arg0, %arg1 : vector<2xf32>
  return %0: vector<2xf32>
}

func.func @float32_maxnumf_scalar(%arg0 : vector<2xf32>, %arg1 : vector<2xf32>) -> vector<2xf32> {
  %0 = arith.maxnumf %arg0, %arg1 : vector<2xf32>
  return %0: vector<2xf32>
}

// Check int vector types.
func.func @int_vector234(%arg0: vector<2xi8>, %arg1: vector<4xi64>) {
  %0 = arith.divsi %arg0, %arg0: vector<2xi8>
  %1 = arith.divui %arg1, %arg1: vector<4xi64>
  return
}

func.func @vector_srem(%arg0: vector<3xi16>, %arg1: vector<3xi16>) {
  %0 = arith.remsi %arg0, %arg1: vector<3xi16>
  return
}

// Check float vector types.
func.func @float_vector234(%arg0: vector<2xf16>, %arg1: vector<3xf64>) {
  %0 = arith.addf %arg0, %arg0: vector<2xf16>
  %1 = arith.mulf %arg1, %arg1: vector<3xf64>
  return
}

func.func @one_elem_vector(%arg0: vector<1xi32>) {
  %0 = arith.addi %arg0, %arg0: vector<1xi32>
  return
}

} // end module
"#,
            custom: r#"module attributes {spirv.target_env = #spirv.target_env<#spirv.vce<v1.0, [Int8, Int16, Int64, Float16, Float64, Shader], []>, #spirv.resource_limits<>>} {
  func.func @int32_scalar(%arg0: i32, %arg1: i32) {
    %0 = arith.addi %arg0, %arg1 : i32
    %1 = arith.subi %arg0, %arg1 : i32
    %2 = arith.muli %arg0, %arg1 : i32
    %3 = arith.divsi %arg0, %arg1 : i32
    %4 = arith.divui %arg0, %arg1 : i32
    %5 = arith.remui %arg0, %arg1 : i32
    %6 = arith.maxsi %arg0, %arg1 : i32
    %7 = arith.maxui %arg0, %arg1 : i32
    %8 = arith.minsi %arg0, %arg1 : i32
    %9 = arith.minui %arg0, %arg1 : i32
    return
  }
  func.func @scalar_srem(%arg0: i32, %arg1: i32) {
    %0 = arith.remsi %arg0, %arg1 : i32
    return
  }
  func.func @float32_unary_scalar(%arg0: f32) {
    %0 = arith.negf %arg0 : f32
    return
  }
  func.func @float32_binary_scalar(%arg0: f32, %arg1: f32) {
    %0 = arith.addf %arg0, %arg1 : f32
    %1 = arith.subf %arg0, %arg1 : f32
    %2 = arith.mulf %arg0, %arg1 : f32
    %3 = arith.divf %arg0, %arg1 : f32
    %4 = arith.remf %arg0, %arg1 : f32
    return
  }
  func.func @float32_minimumf_scalar(%arg0: f32, %arg1: f32) -> f32 {
    %0 = arith.minimumf %arg0, %arg1 : f32
    return %0 : f32
  }
  func.func @float32_minnumf_scalar(%arg0: f32, %arg1: f32) -> f32 {
    %0 = arith.minnumf %arg0, %arg1 : f32
    return %0 : f32
  }
  func.func @float32_maximumf_scalar(%arg0: vector<2xf32>, %arg1: vector<2xf32>) -> vector<2xf32> {
    %0 = arith.maximumf %arg0, %arg1 : vector<2xf32>
    return %0 : vector<2xf32>
  }
  func.func @float32_maxnumf_scalar(%arg0: vector<2xf32>, %arg1: vector<2xf32>) -> vector<2xf32> {
    %0 = arith.maxnumf %arg0, %arg1 : vector<2xf32>
    return %0 : vector<2xf32>
  }
  func.func @int_vector234(%arg0: vector<2xi8>, %arg1: vector<4xi64>) {
    %0 = arith.divsi %arg0, %arg0 : vector<2xi8>
    %1 = arith.divui %arg1, %arg1 : vector<4xi64>
    return
  }
  func.func @vector_srem(%arg0: vector<3xi16>, %arg1: vector<3xi16>) {
    %0 = arith.remsi %arg0, %arg1 : vector<3xi16>
    return
  }
  func.func @float_vector234(%arg0: vector<2xf16>, %arg1: vector<3xf64>) {
    %0 = arith.addf %arg0, %arg0 : vector<2xf16>
    %1 = arith.mulf %arg1, %arg1 : vector<3xf64>
    return
  }
  func.func @one_elem_vector(%arg0: vector<1xi32>) {
    %0 = arith.addi %arg0, %arg0 : vector<1xi32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32, i32) -> (), sym_name = "int32_scalar"}> ({
  ^bb0(%arg20: i32, %arg21: i32):
    %17 = "arith.addi"(%arg20, %arg21) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
    %18 = "arith.subi"(%arg20, %arg21) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
    %19 = "arith.muli"(%arg20, %arg21) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
    %20 = "arith.divsi"(%arg20, %arg21) : (i32, i32) -> i32
    %21 = "arith.divui"(%arg20, %arg21) : (i32, i32) -> i32
    %22 = "arith.remui"(%arg20, %arg21) : (i32, i32) -> i32
    %23 = "arith.maxsi"(%arg20, %arg21) : (i32, i32) -> i32
    %24 = "arith.maxui"(%arg20, %arg21) : (i32, i32) -> i32
    %25 = "arith.minsi"(%arg20, %arg21) : (i32, i32) -> i32
    %26 = "arith.minui"(%arg20, %arg21) : (i32, i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32) -> (), sym_name = "scalar_srem"}> ({
  ^bb0(%arg18: i32, %arg19: i32):
    %16 = "arith.remsi"(%arg18, %arg19) : (i32, i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32) -> (), sym_name = "float32_unary_scalar"}> ({
  ^bb0(%arg17: f32):
    %15 = "arith.negf"(%arg17) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32, f32) -> (), sym_name = "float32_binary_scalar"}> ({
  ^bb0(%arg15: f32, %arg16: f32):
    %10 = "arith.addf"(%arg15, %arg16) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
    %11 = "arith.subf"(%arg15, %arg16) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
    %12 = "arith.mulf"(%arg15, %arg16) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
    %13 = "arith.divf"(%arg15, %arg16) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
    %14 = "arith.remf"(%arg15, %arg16) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32, f32) -> f32, sym_name = "float32_minimumf_scalar"}> ({
  ^bb0(%arg13: f32, %arg14: f32):
    %9 = "arith.minimumf"(%arg13, %arg14) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
    "func.return"(%9) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32, f32) -> f32, sym_name = "float32_minnumf_scalar"}> ({
  ^bb0(%arg11: f32, %arg12: f32):
    %8 = "arith.minnumf"(%arg11, %arg12) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
    "func.return"(%8) : (f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<2xf32>, vector<2xf32>) -> vector<2xf32>, sym_name = "float32_maximumf_scalar"}> ({
  ^bb0(%arg9: vector<2xf32>, %arg10: vector<2xf32>):
    %7 = "arith.maximumf"(%arg9, %arg10) <{fastmath = #arith.fastmath<none>}> : (vector<2xf32>, vector<2xf32>) -> vector<2xf32>
    "func.return"(%7) : (vector<2xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<2xf32>, vector<2xf32>) -> vector<2xf32>, sym_name = "float32_maxnumf_scalar"}> ({
  ^bb0(%arg7: vector<2xf32>, %arg8: vector<2xf32>):
    %6 = "arith.maxnumf"(%arg7, %arg8) <{fastmath = #arith.fastmath<none>}> : (vector<2xf32>, vector<2xf32>) -> vector<2xf32>
    "func.return"(%6) : (vector<2xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<2xi8>, vector<4xi64>) -> (), sym_name = "int_vector234"}> ({
  ^bb0(%arg5: vector<2xi8>, %arg6: vector<4xi64>):
    %4 = "arith.divsi"(%arg5, %arg5) : (vector<2xi8>, vector<2xi8>) -> vector<2xi8>
    %5 = "arith.divui"(%arg6, %arg6) : (vector<4xi64>, vector<4xi64>) -> vector<4xi64>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<3xi16>, vector<3xi16>) -> (), sym_name = "vector_srem"}> ({
  ^bb0(%arg3: vector<3xi16>, %arg4: vector<3xi16>):
    %3 = "arith.remsi"(%arg3, %arg4) : (vector<3xi16>, vector<3xi16>) -> vector<3xi16>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<2xf16>, vector<3xf64>) -> (), sym_name = "float_vector234"}> ({
  ^bb0(%arg1: vector<2xf16>, %arg2: vector<3xf64>):
    %1 = "arith.addf"(%arg1, %arg1) <{fastmath = #arith.fastmath<none>}> : (vector<2xf16>, vector<2xf16>) -> vector<2xf16>
    %2 = "arith.mulf"(%arg2, %arg2) <{fastmath = #arith.fastmath<none>}> : (vector<3xf64>, vector<3xf64>) -> vector<3xf64>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<1xi32>) -> (), sym_name = "one_elem_vector"}> ({
  ^bb0(%arg0: vector<1xi32>):
    %0 = "arith.addi"(%arg0, %arg0) <{overflowFlags = #arith.overflow<none>}> : (vector<1xi32>, vector<1xi32>) -> vector<1xi32>
    "func.return"() : () -> ()
  }) : () -> ()
}) {spirv.target_env = #spirv.target_env<#spirv.vce<v1.0, [Int8, Int16, Int64, Float16, Float64, Shader], []>, #spirv.resource_limits<>>} : () -> ()

"#,
        }
        accept arith_dialect_cover_2 {
            input: r#"//===----------------------------------------------------------------------===//
// arithmetic ops
//===----------------------------------------------------------------------===//

module attributes {
  spirv.target_env = #spirv.target_env<
    #spirv.vce<v1.0, [Int8, Int16, Int64, Float16, Float64, Shader], []>, #spirv.resource_limits<>>
} {

// Check integer operation conversions.
func.func @int32_scalar(%lhs: i32, %rhs: i32) {
  %0 = arith.addi %lhs, %rhs: i32
  %1 = arith.subi %lhs, %rhs: i32
  %2 = arith.muli %lhs, %rhs: i32
  %3 = arith.divsi %lhs, %rhs: i32
  %4 = arith.divui %lhs, %rhs: i32
  %5 = arith.remui %lhs, %rhs: i32
  return
}

func.func @int32_scalar_srem(%lhs: i32, %rhs: i32) {
  %0 = arith.remsi %lhs, %rhs: i32
  return
}

func.func @index_scalar(%lhs: index, %rhs: index) {
  %0 = arith.addi %lhs, %rhs: index
  %1 = arith.subi %lhs, %rhs: index
  %2 = arith.muli %lhs, %rhs: index
  %3 = arith.divsi %lhs, %rhs: index
  %4 = arith.divui %lhs, %rhs: index
  %5 = arith.remui %lhs, %rhs: index
  return
}

func.func @index_scalar_srem(%lhs: index, %rhs: index) {
  %0 = arith.remsi %lhs, %rhs: index
  return
}

// Check integer add-with-carry conversions.
func.func @int32_scalar_addui_extended(%lhs: i32, %rhs: i32) -> (i32, i1) {
  %sum, %overflow = arith.addui_extended %lhs, %rhs: i32, i1
  return %sum, %overflow : i32, i1
}

func.func @int32_vector_addui_extended(%lhs: vector<4xi32>, %rhs: vector<4xi32>) -> (vector<4xi32>, vector<4xi1>) {
  %sum, %overflow = arith.addui_extended %lhs, %rhs: vector<4xi32>, vector<4xi1>
  return %sum, %overflow : vector<4xi32>, vector<4xi1>
}

// Check integer subtract-with-borrow conversions.
func.func @int32_scalar_subui_extended(%lhs: i32, %rhs: i32) -> (i32, i1) {
  %diff, %borrow = arith.subui_extended %lhs, %rhs: i32, i1
  return %diff, %borrow : i32, i1
}

func.func @int32_vector_subui_extended(%lhs: vector<4xi32>, %rhs: vector<4xi32>) -> (vector<4xi32>, vector<4xi1>) {
  %diff, %borrow = arith.subui_extended %lhs, %rhs: vector<4xi32>, vector<4xi1>
  return %diff, %borrow : vector<4xi32>, vector<4xi1>
}

// Check extended signed integer multiplication conversions.
func.func @int32_scalar_mulsi_extended(%lhs: i32, %rhs: i32) -> (i32, i32) {
  %low, %high = arith.mulsi_extended %lhs, %rhs: i32
  return %low, %high : i32, i32
}

func.func @int32_vector_mulsi_extended(%lhs: vector<4xi32>, %rhs: vector<4xi32>) -> (vector<4xi32>, vector<4xi32>) {
  %low, %high = arith.mulsi_extended %lhs, %rhs: vector<4xi32>
  return %low, %high : vector<4xi32>, vector<4xi32>
}

// Check extended unsigned integer multiplication conversions.
func.func @int32_scalar_mului_extended(%lhs: i32, %rhs: i32) -> (i32, i32) {
  %low, %high = arith.mului_extended %lhs, %rhs: i32
  return %low, %high : i32, i32
}

func.func @int32_vector_mului_extended(%lhs: vector<4xi32>, %rhs: vector<4xi32>) -> (vector<4xi32>, vector<4xi32>) {
  %low, %high = arith.mului_extended %lhs, %rhs: vector<4xi32>
  return %low, %high : vector<4xi32>, vector<4xi32>
}

// Check float unary operation conversions.
func.func @float32_unary_scalar(%arg0: f32) {
  %0 = arith.negf %arg0 : f32
  return
}

// Check float binary operation conversions.
func.func @float32_binary_scalar(%lhs: f32, %rhs: f32) {
  %0 = arith.addf %lhs, %rhs: f32
  %1 = arith.subf %lhs, %rhs: f32
  %2 = arith.mulf %lhs, %rhs: f32
  %3 = arith.divf %lhs, %rhs: f32
  %4 = arith.remf %lhs, %rhs: f32
  return
}

// Check int vector types.
func.func @int_vector234(%arg0: vector<2xi8>, %arg1: vector<4xi64>) {
  %0 = arith.divsi %arg0, %arg0: vector<2xi8>
  %1 = arith.divui %arg1, %arg1: vector<4xi64>
  return
}

func.func @index_vector(%arg0: vector<4xindex>) {
  %0 = arith.remui %arg0, %arg0: vector<4xindex>
  return
}

func.func @vector_srem(%arg0: vector<3xi16>, %arg1: vector<3xi16>) {
  %0 = arith.remsi %arg0, %arg1: vector<3xi16>
  return
}

// Check float vector types.
func.func @float_vector234(%arg0: vector<2xf16>, %arg1: vector<3xf64>) {
  %0 = arith.addf %arg0, %arg0: vector<2xf16>
  %1 = arith.mulf %arg1, %arg1: vector<3xf64>
  return
}

func.func @one_elem_vector(%arg0: vector<1xi32>) {
  %0 = arith.addi %arg0, %arg0: vector<1xi32>
  return
}

} // end module
"#,
            custom: r#"module attributes {spirv.target_env = #spirv.target_env<#spirv.vce<v1.0, [Int8, Int16, Int64, Float16, Float64, Shader], []>, #spirv.resource_limits<>>} {
  func.func @int32_scalar(%arg0: i32, %arg1: i32) {
    %0 = arith.addi %arg0, %arg1 : i32
    %1 = arith.subi %arg0, %arg1 : i32
    %2 = arith.muli %arg0, %arg1 : i32
    %3 = arith.divsi %arg0, %arg1 : i32
    %4 = arith.divui %arg0, %arg1 : i32
    %5 = arith.remui %arg0, %arg1 : i32
    return
  }
  func.func @int32_scalar_srem(%arg0: i32, %arg1: i32) {
    %0 = arith.remsi %arg0, %arg1 : i32
    return
  }
  func.func @index_scalar(%arg0: index, %arg1: index) {
    %0 = arith.addi %arg0, %arg1 : index
    %1 = arith.subi %arg0, %arg1 : index
    %2 = arith.muli %arg0, %arg1 : index
    %3 = arith.divsi %arg0, %arg1 : index
    %4 = arith.divui %arg0, %arg1 : index
    %5 = arith.remui %arg0, %arg1 : index
    return
  }
  func.func @index_scalar_srem(%arg0: index, %arg1: index) {
    %0 = arith.remsi %arg0, %arg1 : index
    return
  }
  func.func @int32_scalar_addui_extended(%arg0: i32, %arg1: i32) -> (i32, i1) {
    %sum, %overflow = arith.addui_extended %arg0, %arg1 : i32, i1
    return %sum, %overflow : i32, i1
  }
  func.func @int32_vector_addui_extended(%arg0: vector<4xi32>, %arg1: vector<4xi32>) -> (vector<4xi32>, vector<4xi1>) {
    %sum, %overflow = arith.addui_extended %arg0, %arg1 : vector<4xi32>, vector<4xi1>
    return %sum, %overflow : vector<4xi32>, vector<4xi1>
  }
  func.func @int32_scalar_subui_extended(%arg0: i32, %arg1: i32) -> (i32, i1) {
    %diff, %borrow = arith.subui_extended %arg0, %arg1 : i32, i1
    return %diff, %borrow : i32, i1
  }
  func.func @int32_vector_subui_extended(%arg0: vector<4xi32>, %arg1: vector<4xi32>) -> (vector<4xi32>, vector<4xi1>) {
    %diff, %borrow = arith.subui_extended %arg0, %arg1 : vector<4xi32>, vector<4xi1>
    return %diff, %borrow : vector<4xi32>, vector<4xi1>
  }
  func.func @int32_scalar_mulsi_extended(%arg0: i32, %arg1: i32) -> (i32, i32) {
    %low, %high = arith.mulsi_extended %arg0, %arg1 : i32
    return %low, %high : i32, i32
  }
  func.func @int32_vector_mulsi_extended(%arg0: vector<4xi32>, %arg1: vector<4xi32>) -> (vector<4xi32>, vector<4xi32>) {
    %low, %high = arith.mulsi_extended %arg0, %arg1 : vector<4xi32>
    return %low, %high : vector<4xi32>, vector<4xi32>
  }
  func.func @int32_scalar_mului_extended(%arg0: i32, %arg1: i32) -> (i32, i32) {
    %low, %high = arith.mului_extended %arg0, %arg1 : i32
    return %low, %high : i32, i32
  }
  func.func @int32_vector_mului_extended(%arg0: vector<4xi32>, %arg1: vector<4xi32>) -> (vector<4xi32>, vector<4xi32>) {
    %low, %high = arith.mului_extended %arg0, %arg1 : vector<4xi32>
    return %low, %high : vector<4xi32>, vector<4xi32>
  }
  func.func @float32_unary_scalar(%arg0: f32) {
    %0 = arith.negf %arg0 : f32
    return
  }
  func.func @float32_binary_scalar(%arg0: f32, %arg1: f32) {
    %0 = arith.addf %arg0, %arg1 : f32
    %1 = arith.subf %arg0, %arg1 : f32
    %2 = arith.mulf %arg0, %arg1 : f32
    %3 = arith.divf %arg0, %arg1 : f32
    %4 = arith.remf %arg0, %arg1 : f32
    return
  }
  func.func @int_vector234(%arg0: vector<2xi8>, %arg1: vector<4xi64>) {
    %0 = arith.divsi %arg0, %arg0 : vector<2xi8>
    %1 = arith.divui %arg1, %arg1 : vector<4xi64>
    return
  }
  func.func @index_vector(%arg0: vector<4xindex>) {
    %0 = arith.remui %arg0, %arg0 : vector<4xindex>
    return
  }
  func.func @vector_srem(%arg0: vector<3xi16>, %arg1: vector<3xi16>) {
    %0 = arith.remsi %arg0, %arg1 : vector<3xi16>
    return
  }
  func.func @float_vector234(%arg0: vector<2xf16>, %arg1: vector<3xf64>) {
    %0 = arith.addf %arg0, %arg0 : vector<2xf16>
    %1 = arith.mulf %arg1, %arg1 : vector<3xf64>
    return
  }
  func.func @one_elem_vector(%arg0: vector<1xi32>) {
    %0 = arith.addi %arg0, %arg0 : vector<1xi32>
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32, i32) -> (), sym_name = "int32_scalar"}> ({
  ^bb0(%arg33: i32, %arg34: i32):
    %29 = "arith.addi"(%arg33, %arg34) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
    %30 = "arith.subi"(%arg33, %arg34) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
    %31 = "arith.muli"(%arg33, %arg34) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
    %32 = "arith.divsi"(%arg33, %arg34) : (i32, i32) -> i32
    %33 = "arith.divui"(%arg33, %arg34) : (i32, i32) -> i32
    %34 = "arith.remui"(%arg33, %arg34) : (i32, i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32) -> (), sym_name = "int32_scalar_srem"}> ({
  ^bb0(%arg31: i32, %arg32: i32):
    %28 = "arith.remsi"(%arg31, %arg32) : (i32, i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (index, index) -> (), sym_name = "index_scalar"}> ({
  ^bb0(%arg29: index, %arg30: index):
    %22 = "arith.addi"(%arg29, %arg30) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
    %23 = "arith.subi"(%arg29, %arg30) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
    %24 = "arith.muli"(%arg29, %arg30) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
    %25 = "arith.divsi"(%arg29, %arg30) : (index, index) -> index
    %26 = "arith.divui"(%arg29, %arg30) : (index, index) -> index
    %27 = "arith.remui"(%arg29, %arg30) : (index, index) -> index
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (index, index) -> (), sym_name = "index_scalar_srem"}> ({
  ^bb0(%arg27: index, %arg28: index):
    %21 = "arith.remsi"(%arg27, %arg28) : (index, index) -> index
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32) -> (i32, i1), sym_name = "int32_scalar_addui_extended"}> ({
  ^bb0(%arg25: i32, %arg26: i32):
    %20:2 = "arith.addui_extended"(%arg25, %arg26) : (i32, i32) -> (i32, i1)
    "func.return"(%20#0, %20#1) : (i32, i1) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4xi32>, vector<4xi32>) -> (vector<4xi32>, vector<4xi1>), sym_name = "int32_vector_addui_extended"}> ({
  ^bb0(%arg23: vector<4xi32>, %arg24: vector<4xi32>):
    %19:2 = "arith.addui_extended"(%arg23, %arg24) : (vector<4xi32>, vector<4xi32>) -> (vector<4xi32>, vector<4xi1>)
    "func.return"(%19#0, %19#1) : (vector<4xi32>, vector<4xi1>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32) -> (i32, i1), sym_name = "int32_scalar_subui_extended"}> ({
  ^bb0(%arg21: i32, %arg22: i32):
    %18:2 = "arith.subui_extended"(%arg21, %arg22) : (i32, i32) -> (i32, i1)
    "func.return"(%18#0, %18#1) : (i32, i1) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4xi32>, vector<4xi32>) -> (vector<4xi32>, vector<4xi1>), sym_name = "int32_vector_subui_extended"}> ({
  ^bb0(%arg19: vector<4xi32>, %arg20: vector<4xi32>):
    %17:2 = "arith.subui_extended"(%arg19, %arg20) : (vector<4xi32>, vector<4xi32>) -> (vector<4xi32>, vector<4xi1>)
    "func.return"(%17#0, %17#1) : (vector<4xi32>, vector<4xi1>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32) -> (i32, i32), sym_name = "int32_scalar_mulsi_extended"}> ({
  ^bb0(%arg17: i32, %arg18: i32):
    %16:2 = "arith.mulsi_extended"(%arg17, %arg18) : (i32, i32) -> (i32, i32)
    "func.return"(%16#0, %16#1) : (i32, i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4xi32>, vector<4xi32>) -> (vector<4xi32>, vector<4xi32>), sym_name = "int32_vector_mulsi_extended"}> ({
  ^bb0(%arg15: vector<4xi32>, %arg16: vector<4xi32>):
    %15:2 = "arith.mulsi_extended"(%arg15, %arg16) : (vector<4xi32>, vector<4xi32>) -> (vector<4xi32>, vector<4xi32>)
    "func.return"(%15#0, %15#1) : (vector<4xi32>, vector<4xi32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32) -> (i32, i32), sym_name = "int32_scalar_mului_extended"}> ({
  ^bb0(%arg13: i32, %arg14: i32):
    %14:2 = "arith.mului_extended"(%arg13, %arg14) : (i32, i32) -> (i32, i32)
    "func.return"(%14#0, %14#1) : (i32, i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4xi32>, vector<4xi32>) -> (vector<4xi32>, vector<4xi32>), sym_name = "int32_vector_mului_extended"}> ({
  ^bb0(%arg11: vector<4xi32>, %arg12: vector<4xi32>):
    %13:2 = "arith.mului_extended"(%arg11, %arg12) : (vector<4xi32>, vector<4xi32>) -> (vector<4xi32>, vector<4xi32>)
    "func.return"(%13#0, %13#1) : (vector<4xi32>, vector<4xi32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32) -> (), sym_name = "float32_unary_scalar"}> ({
  ^bb0(%arg10: f32):
    %12 = "arith.negf"(%arg10) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f32, f32) -> (), sym_name = "float32_binary_scalar"}> ({
  ^bb0(%arg8: f32, %arg9: f32):
    %7 = "arith.addf"(%arg8, %arg9) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
    %8 = "arith.subf"(%arg8, %arg9) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
    %9 = "arith.mulf"(%arg8, %arg9) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
    %10 = "arith.divf"(%arg8, %arg9) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
    %11 = "arith.remf"(%arg8, %arg9) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<2xi8>, vector<4xi64>) -> (), sym_name = "int_vector234"}> ({
  ^bb0(%arg6: vector<2xi8>, %arg7: vector<4xi64>):
    %5 = "arith.divsi"(%arg6, %arg6) : (vector<2xi8>, vector<2xi8>) -> vector<2xi8>
    %6 = "arith.divui"(%arg7, %arg7) : (vector<4xi64>, vector<4xi64>) -> vector<4xi64>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4xindex>) -> (), sym_name = "index_vector"}> ({
  ^bb0(%arg5: vector<4xindex>):
    %4 = "arith.remui"(%arg5, %arg5) : (vector<4xindex>, vector<4xindex>) -> vector<4xindex>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<3xi16>, vector<3xi16>) -> (), sym_name = "vector_srem"}> ({
  ^bb0(%arg3: vector<3xi16>, %arg4: vector<3xi16>):
    %3 = "arith.remsi"(%arg3, %arg4) : (vector<3xi16>, vector<3xi16>) -> vector<3xi16>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<2xf16>, vector<3xf64>) -> (), sym_name = "float_vector234"}> ({
  ^bb0(%arg1: vector<2xf16>, %arg2: vector<3xf64>):
    %1 = "arith.addf"(%arg1, %arg1) <{fastmath = #arith.fastmath<none>}> : (vector<2xf16>, vector<2xf16>) -> vector<2xf16>
    %2 = "arith.mulf"(%arg2, %arg2) <{fastmath = #arith.fastmath<none>}> : (vector<3xf64>, vector<3xf64>) -> vector<3xf64>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<1xi32>) -> (), sym_name = "one_elem_vector"}> ({
  ^bb0(%arg0: vector<1xi32>):
    %0 = "arith.addi"(%arg0, %arg0) <{overflowFlags = #arith.overflow<none>}> : (vector<1xi32>, vector<1xi32>) -> vector<1xi32>
    "func.return"() : () -> ()
  }) : () -> ()
}) {spirv.target_env = #spirv.target_env<#spirv.vce<v1.0, [Int8, Int16, Int64, Float16, Float64, Shader], []>, #spirv.resource_limits<>>} : () -> ()

"#,
        }
        accept arith_dialect_cover_3 {
            input: r#"#DenseVector = #sparse_tensor.encoding<{ map = (d0) -> (d0 : dense) }>

#trait = {
  indexing_maps = [
    affine_map<(i) -> (i)>,  // a
    affine_map<(i) -> (i)>,  // b
    affine_map<(i) -> (i)>   // x (out)
  ],
  iterator_types = ["parallel"],
  doc = "x(i) = a(i) ops b(i)"
}

func.func @vops(%arga: tensor<1024xf32, #DenseVector>,
                %argb: tensor<1024xf32, #DenseVector>) -> tensor<1024xf32> {
  %init = tensor.empty() : tensor<1024xf32>
  %o = arith.constant 1.0 : f32
  %c = arith.constant 2.0 : f32
  %i = arith.constant 255 : i64
  %s = arith.constant 4 : i32
  %t = arith.constant 1 : i32
  %0 = linalg.generic #trait
    ins(%arga, %argb: tensor<1024xf32, #DenseVector>, tensor<1024xf32, #DenseVector>)
    outs(%init: tensor<1024xf32>) {
      ^bb(%a: f32, %b: f32, %x: f32):
        %0 = math.absf %a : f32
        %1 = math.ceil %0 : f32
        %2 = math.floor %1 : f32
        %3 = math.sqrt %2 : f32
        %4 = math.expm1 %3 : f32
        %5 = math.sin %4 : f32
        %6 = math.tanh %5 : f32
        %7 = arith.negf %6 : f32
        %8 = arith.mulf %7, %b : f32
        %9 = arith.divf %8, %c : f32
        %10 = arith.addf %9, %c : f32
        %11 = arith.subf %10, %o : f32
        %12 = arith.extf %11 : f32 to f64
        %13 = arith.bitcast %12 : f64 to i64
        %14 = arith.addi %13, %13 : i64
        %15 = arith.andi %14, %i : i64
        %16 = arith.trunci %15 : i64 to i16
        %17 = arith.extsi %16 : i16 to i32
	%18 = arith.shrsi %17, %s : i32
	%19 = arith.shrui %18, %s : i32
	%20 = arith.shli %19, %t : i32
        %21 = arith.uitofp %20 : i32 to f32
        linalg.yield %21 : f32
  } -> tensor<1024xf32>
  return %0 : tensor<1024xf32>
}
"#,
            custom: r#"#map = affine_map<(d0) -> (d0)>
#sparse = #sparse_tensor.encoding<{ map = (d0) -> (d0 : dense) }>
module {
  func.func @vops(%arg0: tensor<1024xf32, #sparse>, %arg1: tensor<1024xf32, #sparse>) -> tensor<1024xf32> {
    %0 = tensor.empty() : tensor<1024xf32>
    %cst = arith.constant 1.000000e+00 : f32
    %cst_0 = arith.constant 2.000000e+00 : f32
    %c255_i64 = arith.constant 255 : i64
    %c4_i32 = arith.constant 4 : i32
    %c1_i32 = arith.constant 1 : i32
    %1 = linalg.generic {doc = "x(i) = a(i) ops b(i)", indexing_maps = [#map, #map, #map], iterator_types = ["parallel"]} ins(%arg0, %arg1 : tensor<1024xf32, #sparse>, tensor<1024xf32, #sparse>) outs(%0 : tensor<1024xf32>) {
    ^bb0(%in: f32, %in_1: f32, %out: f32):
      %2 = math.absf %in : f32
      %3 = math.ceil %2 : f32
      %4 = math.floor %3 : f32
      %5 = math.sqrt %4 : f32
      %6 = math.expm1 %5 : f32
      %7 = math.sin %6 : f32
      %8 = math.tanh %7 : f32
      %9 = arith.negf %8 : f32
      %10 = arith.mulf %9, %in_1 : f32
      %11 = arith.divf %10, %cst_0 : f32
      %12 = arith.addf %11, %cst_0 : f32
      %13 = arith.subf %12, %cst : f32
      %14 = arith.extf %13 : f32 to f64
      %15 = arith.bitcast %14 : f64 to i64
      %16 = arith.addi %15, %15 : i64
      %17 = arith.andi %16, %c255_i64 : i64
      %18 = arith.trunci %17 : i64 to i16
      %19 = arith.extsi %18 : i16 to i32
      %20 = arith.shrsi %19, %c4_i32 : i32
      %21 = arith.shrui %20, %c4_i32 : i32
      %22 = arith.shli %21, %c1_i32 : i32
      %23 = arith.uitofp %22 : i32 to f32
      linalg.yield %23 : f32
    } -> tensor<1024xf32>
    return %1 : tensor<1024xf32>
  }
}

"#,
            generic: r#"#map = affine_map<(d0) -> (d0)>
#sparse = #sparse_tensor.encoding<{ map = (d0) -> (d0 : dense) }>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<1024xf32, #sparse>, tensor<1024xf32, #sparse>) -> tensor<1024xf32>, sym_name = "vops"}> ({
  ^bb0(%arg0: tensor<1024xf32, #sparse>, %arg1: tensor<1024xf32, #sparse>):
    %0 = "tensor.empty"() : () -> tensor<1024xf32>
    %1 = "arith.constant"() <{value = 1.000000e+00 : f32}> : () -> f32
    %2 = "arith.constant"() <{value = 2.000000e+00 : f32}> : () -> f32
    %3 = "arith.constant"() <{value = 255 : i64}> : () -> i64
    %4 = "arith.constant"() <{value = 4 : i32}> : () -> i32
    %5 = "arith.constant"() <{value = 1 : i32}> : () -> i32
    %6 = "linalg.generic"(%arg0, %arg1, %0) <{doc = "x(i) = a(i) ops b(i)", indexing_maps = [#map, #map, #map], iterator_types = [#linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg2: f32, %arg3: f32, %arg4: f32):
      %7 = "math.absf"(%arg2) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      %8 = "math.ceil"(%7) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      %9 = "math.floor"(%8) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      %10 = "math.sqrt"(%9) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      %11 = "math.expm1"(%10) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      %12 = "math.sin"(%11) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      %13 = "math.tanh"(%12) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      %14 = "arith.negf"(%13) <{fastmath = #arith.fastmath<none>}> : (f32) -> f32
      %15 = "arith.mulf"(%14, %arg3) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %16 = "arith.divf"(%15, %2) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %17 = "arith.addf"(%16, %2) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %18 = "arith.subf"(%17, %1) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      %19 = "arith.extf"(%18) : (f32) -> f64
      %20 = "arith.bitcast"(%19) : (f64) -> i64
      %21 = "arith.addi"(%20, %20) <{overflowFlags = #arith.overflow<none>}> : (i64, i64) -> i64
      %22 = "arith.andi"(%21, %3) : (i64, i64) -> i64
      %23 = "arith.trunci"(%22) <{overflowFlags = #arith.overflow<none>}> : (i64) -> i16
      %24 = "arith.extsi"(%23) : (i16) -> i32
      %25 = "arith.shrsi"(%24, %4) : (i32, i32) -> i32
      %26 = "arith.shrui"(%25, %4) : (i32, i32) -> i32
      %27 = "arith.shli"(%26, %5) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      %28 = "arith.uitofp"(%27) : (i32) -> f32
      "linalg.yield"(%28) : (f32) -> ()
    }) : (tensor<1024xf32, #sparse>, tensor<1024xf32, #sparse>, tensor<1024xf32>) -> tensor<1024xf32>
    "func.return"(%6) : (tensor<1024xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept arith_dialect_cover_4 {
            input: r#"#map = affine_map<(d0, d1) -> (d0, d1)>
func.func @specialize_add_int(%arg0: tensor<?x?xi32>, %arg1: tensor<?x?xi32>, %arg2: tensor<?x?xi32>) -> tensor<?x?xi32> {
  %0 = linalg.generic {indexing_maps = [#map, #map, #map], iterator_types = ["parallel", "parallel"]} ins(%arg0, %arg1 : tensor<?x?xi32>, tensor<?x?xi32>) outs(%arg2 : tensor<?x?xi32>) {
  ^bb0(%in: i32, %in_0: i32, %out: i32):
    %1 = arith.addi %in, %in_0 : i32
    linalg.yield %1 : i32
  } -> tensor<?x?xi32>
  return %0 : tensor<?x?xi32>
}

func.func @specialize_sub_int(%arg0: tensor<?x?xi32>, %arg1: tensor<?x?xi32>, %arg2: tensor<?x?xi32>) -> tensor<?x?xi32> {
  %0 = linalg.generic {indexing_maps = [#map, #map, #map], iterator_types = ["parallel", "parallel"]} ins(%arg0, %arg1 : tensor<?x?xi32>, tensor<?x?xi32>) outs(%arg2 : tensor<?x?xi32>) {
  ^bb0(%in: i32, %in_0: i32, %out: i32):
    %1 = arith.subi %in, %in_0 : i32
    linalg.yield %1 : i32
  } -> tensor<?x?xi32>
  return %0 : tensor<?x?xi32>
}

func.func @specialize_mul_int(%arg0: tensor<?x?xi32>, %arg1: tensor<?x?xi32>, %arg2: tensor<?x?xi32>) -> tensor<?x?xi32> {
  %0 = linalg.generic {indexing_maps = [#map, #map, #map], iterator_types = ["parallel", "parallel"]} ins(%arg0, %arg1 : tensor<?x?xi32>, tensor<?x?xi32>) outs(%arg2 : tensor<?x?xi32>) {
  ^bb0(%in: i32, %in_0: i32, %out: i32):
    %1 = arith.muli %in, %in_0 : i32
    linalg.yield %1 : i32
  } -> tensor<?x?xi32>
  return %0 : tensor<?x?xi32>
}

func.func @specialize_div_int(%arg0: tensor<?x?xi32>, %arg1: tensor<?x?xi32>, %arg2: tensor<?x?xi32>) -> tensor<?x?xi32> {
  %0 = linalg.generic {indexing_maps = [#map, #map, #map], iterator_types = ["parallel", "parallel"]} ins(%arg0, %arg1 : tensor<?x?xi32>, tensor<?x?xi32>) outs(%arg2 : tensor<?x?xi32>) {
  ^bb0(%in: i32, %in_0: i32, %out: i32):
    %1 = arith.divsi %in, %in_0 : i32
    linalg.yield %1 : i32
  } -> tensor<?x?xi32>
  return %0 : tensor<?x?xi32>
}

func.func @specialize_div_unsigned_int(%arg0: tensor<?x?xi32>, %arg1: tensor<?x?xi32>, %arg2: tensor<?x?xi32>) -> tensor<?x?xi32> {
  %0 = linalg.generic {indexing_maps = [#map, #map, #map], iterator_types = ["parallel", "parallel"]} ins(%arg0, %arg1 : tensor<?x?xi32>, tensor<?x?xi32>) outs(%arg2 : tensor<?x?xi32>) {
  ^bb0(%in: i32, %in_0: i32, %out: i32):
    %1 = arith.divui %in, %in_0 : i32
    linalg.yield %1 : i32
  } -> tensor<?x?xi32>
  return %0 : tensor<?x?xi32>
}

func.func @specialize_max_int(%arg0: tensor<?x?xi32>, %arg1: tensor<?x?xi32>, %arg2: tensor<?x?xi32>) -> tensor<?x?xi32> {
  %0 = linalg.generic {indexing_maps = [#map, #map, #map], iterator_types = ["parallel", "parallel"]} ins(%arg0, %arg1 : tensor<?x?xi32>, tensor<?x?xi32>) outs(%arg2 : tensor<?x?xi32>) {
  ^bb0(%in: i32, %in_0: i32, %out: i32):
    %1 = arith.maxsi %in, %in_0 : i32
    linalg.yield %1 : i32
  } -> tensor<?x?xi32>
  return %0 : tensor<?x?xi32>
}

func.func @specialize_min_int(%arg0: tensor<?x?xi32>, %arg1: tensor<?x?xi32>, %arg2: tensor<?x?xi32>) -> tensor<?x?xi32> {
  %0 = linalg.generic {indexing_maps = [#map, #map, #map], iterator_types = ["parallel", "parallel"]} ins(%arg0, %arg1 : tensor<?x?xi32>, tensor<?x?xi32>) outs(%arg2 : tensor<?x?xi32>) {
  ^bb0(%in: i32, %in_0: i32, %out: i32):
    %1 = arith.minsi %in, %in_0 : i32
    linalg.yield %1 : i32
  } -> tensor<?x?xi32>
  return %0 : tensor<?x?xi32>
}

func.func @specialize_add_float(%arg0: tensor<?x?xf32>, %arg1: tensor<?x?xf32>, %arg2: tensor<?x?xf32>) -> tensor<?x?xf32> {
  %0 = linalg.generic {indexing_maps = [#map, #map, #map], iterator_types = ["parallel", "parallel"]} ins(%arg0, %arg1 : tensor<?x?xf32>, tensor<?x?xf32>) outs(%arg2 : tensor<?x?xf32>) {
  ^bb0(%in: f32, %in_0: f32, %out: f32):
    %1 = arith.addf %in, %in_0 : f32
    linalg.yield %1 : f32
  } -> tensor<?x?xf32>
  return %0 : tensor<?x?xf32>
}

func.func @specialize_sub_float(%arg0: tensor<?x?xf32>, %arg1: tensor<?x?xf32>, %arg2: tensor<?x?xf32>) -> tensor<?x?xf32> {
  %0 = linalg.generic {indexing_maps = [#map, #map, #map], iterator_types = ["parallel", "parallel"]} ins(%arg0, %arg1 : tensor<?x?xf32>, tensor<?x?xf32>) outs(%arg2 : tensor<?x?xf32>) {
  ^bb0(%in: f32, %in_0: f32, %out: f32):
    %1 = arith.subf %in, %in_0 : f32
    linalg.yield %1 : f32
  } -> tensor<?x?xf32>
  return %0 : tensor<?x?xf32>
}

func.func @specialize_mul_float(%arg0: tensor<?x?xf32>, %arg1: tensor<?x?xf32>, %arg2: tensor<?x?xf32>) -> tensor<?x?xf32> {
  %0 = linalg.generic {indexing_maps = [#map, #map, #map], iterator_types = ["parallel", "parallel"]} ins(%arg0, %arg1 : tensor<?x?xf32>, tensor<?x?xf32>) outs(%arg2 : tensor<?x?xf32>) {
  ^bb0(%in: f32, %in_0: f32, %out: f32):
    %1 = arith.mulf %in, %in_0 : f32
    linalg.yield %1 : f32
  } -> tensor<?x?xf32>
  return %0 : tensor<?x?xf32>
}

func.func @specialize_div_float(%arg0: tensor<?x?xf32>, %arg1: tensor<?x?xf32>, %arg2: tensor<?x?xf32>) -> tensor<?x?xf32> {
  %0 = linalg.generic {indexing_maps = [#map, #map, #map], iterator_types = ["parallel", "parallel"]} ins(%arg0, %arg1 : tensor<?x?xf32>, tensor<?x?xf32>) outs(%arg2 : tensor<?x?xf32>) {
  ^bb0(%in: f32, %in_0: f32, %out: f32):
    %1 = arith.divf %in, %in_0 : f32
    linalg.yield %1 : f32
  } -> tensor<?x?xf32>
  return %0 : tensor<?x?xf32>
}

func.func @specialize_max_float(%arg0: tensor<?x?xf32>, %arg1: tensor<?x?xf32>, %arg2: tensor<?x?xf32>) -> tensor<?x?xf32> {
  %0 = linalg.generic {indexing_maps = [#map, #map, #map], iterator_types = ["parallel", "parallel"]} ins(%arg0, %arg1 : tensor<?x?xf32>, tensor<?x?xf32>) outs(%arg2 : tensor<?x?xf32>) {
  ^bb0(%in: f32, %in_0: f32, %out: f32):
    %1 = arith.maximumf %in, %in_0 : f32
    linalg.yield %1 : f32
  } -> tensor<?x?xf32>
  return %0 : tensor<?x?xf32>
}

func.func @specialize_min_float(%arg0: tensor<?x?xf32>, %arg1: tensor<?x?xf32>, %arg2: tensor<?x?xf32>) -> tensor<?x?xf32> {
  %0 = linalg.generic {indexing_maps = [#map, #map, #map], iterator_types = ["parallel", "parallel"]} ins(%arg0, %arg1 : tensor<?x?xf32>, tensor<?x?xf32>) outs(%arg2 : tensor<?x?xf32>) {
  ^bb0(%in: f32, %in_0: f32, %out: f32):
    %1 = arith.minimumf %in, %in_0 : f32
    linalg.yield %1 : f32
  } -> tensor<?x?xf32>
  return %0 : tensor<?x?xf32>
}

func.func @specialize_powf_float(%arg0: tensor<?x?xf32>, %arg1: tensor<?x?xf32>, %arg2: tensor<?x?xf32>) -> tensor<?x?xf32> {
  %0 = linalg.generic {indexing_maps = [#map, #map, #map], iterator_types = ["parallel", "parallel"]} ins(%arg0, %arg1 : tensor<?x?xf32>, tensor<?x?xf32>) outs(%arg2 : tensor<?x?xf32>) {
  ^bb0(%in: f32, %in_0: f32, %out: f32):
    %1 = math.powf %in, %in_0 : f32
    linalg.yield %1 : f32
  } -> tensor<?x?xf32>
  return %0 : tensor<?x?xf32>
}

func.func @specialize_add_complex(%arg0: tensor<?x?xcomplex<f32>>, %arg1: tensor<?x?xcomplex<f32>>, %arg2: tensor<?x?xcomplex<f32>>) -> tensor<?x?xcomplex<f32>> {
  %0 = linalg.generic {indexing_maps = [#map, #map, #map], iterator_types = ["parallel", "parallel"]} ins(%arg0, %arg1 : tensor<?x?xcomplex<f32>>, tensor<?x?xcomplex<f32>>) outs(%arg2 : tensor<?x?xcomplex<f32>>) {
  ^bb0(%in: complex<f32>, %in_0: complex<f32>, %out: complex<f32>):
    %1 = complex.add %in, %in_0 : complex<f32>
    linalg.yield %1 : complex<f32>
  } -> tensor<?x?xcomplex<f32>>
  return %0 : tensor<?x?xcomplex<f32>>
}

func.func @specialize_sub_complex(%arg0: tensor<?x?xcomplex<f32>>, %arg1: tensor<?x?xcomplex<f32>>, %arg2: tensor<?x?xcomplex<f32>>) -> tensor<?x?xcomplex<f32>> {
  %0 = linalg.generic {indexing_maps = [#map, #map, #map], iterator_types = ["parallel", "parallel"]} ins(%arg0, %arg1 : tensor<?x?xcomplex<f32>>, tensor<?x?xcomplex<f32>>) outs(%arg2 : tensor<?x?xcomplex<f32>>) {
  ^bb0(%in: complex<f32>, %in_0: complex<f32>, %out: complex<f32>):
    %1 = complex.sub %in, %in_0 : complex<f32>
    linalg.yield %1 : complex<f32>
  } -> tensor<?x?xcomplex<f32>>
  return %0 : tensor<?x?xcomplex<f32>>
}

func.func @specialize_mul_complex(%arg0: tensor<?x?xcomplex<f32>>, %arg1: tensor<?x?xcomplex<f32>>, %arg2: tensor<?x?xcomplex<f32>>) -> tensor<?x?xcomplex<f32>> {
  %0 = linalg.generic {indexing_maps = [#map, #map, #map], iterator_types = ["parallel", "parallel"]} ins(%arg0, %arg1 : tensor<?x?xcomplex<f32>>, tensor<?x?xcomplex<f32>>) outs(%arg2 : tensor<?x?xcomplex<f32>>) {
  ^bb0(%in: complex<f32>, %in_0: complex<f32>, %out: complex<f32>):
    %1 = complex.mul %in, %in_0 : complex<f32>
    linalg.yield %1 : complex<f32>
  } -> tensor<?x?xcomplex<f32>>
  return %0 : tensor<?x?xcomplex<f32>>
}

func.func @specialize_div_complex(%arg0: tensor<?x?xcomplex<f32>>, %arg1: tensor<?x?xcomplex<f32>>, %arg2: tensor<?x?xcomplex<f32>>) -> tensor<?x?xcomplex<f32>> {
  %0 = linalg.generic {indexing_maps = [#map, #map, #map], iterator_types = ["parallel", "parallel"]} ins(%arg0, %arg1 : tensor<?x?xcomplex<f32>>, tensor<?x?xcomplex<f32>>) outs(%arg2 : tensor<?x?xcomplex<f32>>) {
  ^bb0(%in: complex<f32>, %in_0: complex<f32>, %out: complex<f32>):
    %1 = complex.div %in, %in_0 : complex<f32>
    linalg.yield %1 : complex<f32>
  } -> tensor<?x?xcomplex<f32>>
  return %0 : tensor<?x?xcomplex<f32>>
}

func.func @specialize_add_bool(%arg0: tensor<?x?xi1>, %arg1: tensor<?x?xi1>, %arg2: tensor<?x?xi1>) -> tensor<?x?xi1> {
  %0 = linalg.generic {indexing_maps = [#map, #map, #map], iterator_types = ["parallel", "parallel"]} ins(%arg0, %arg1 : tensor<?x?xi1>, tensor<?x?xi1>) outs(%arg2 : tensor<?x?xi1>) {
  ^bb0(%in: i1, %in_0: i1, %out: i1):
    %1 = arith.ori %in, %in_0 : i1
    linalg.yield %1 : i1
  } -> tensor<?x?xi1>
  return %0 : tensor<?x?xi1>
}

func.func @specialize_mul_bool(%arg0: tensor<?x?xi1>, %arg1: tensor<?x?xi1>, %arg2: tensor<?x?xi1>) -> tensor<?x?xi1> {
  %0 = linalg.generic {indexing_maps = [#map, #map, #map], iterator_types = ["parallel", "parallel"]} ins(%arg0, %arg1 : tensor<?x?xi1>, tensor<?x?xi1>) outs(%arg2 : tensor<?x?xi1>) {
  ^bb0(%in: i1, %in_0: i1, %out: i1):
    %1 = arith.andi %in, %in_0 : i1
    linalg.yield %1 : i1
  } -> tensor<?x?xi1>
  return %0 : tensor<?x?xi1>
}

func.func @specialize_sub_swapped_operands(%arg0: tensor<?x?xf32>, %arg1: tensor<?x?xf32>, %arg2: tensor<?x?xf32>) -> tensor<?x?xf32> {
  %0 = linalg.generic {indexing_maps = [#map, #map, #map], iterator_types = ["parallel", "parallel"]} ins(%arg0, %arg1 : tensor<?x?xf32>, tensor<?x?xf32>) outs(%arg2 : tensor<?x?xf32>) {
  ^bb0(%in: f32, %in_0: f32, %out: f32):
    %1 = arith.subf %in_0, %in : f32
    linalg.yield %1 : f32
  } -> tensor<?x?xf32>
  return %0 : tensor<?x?xf32>
}

module attributes {transform.with_named_sequence} {
  transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
    %0 = transform.structured.match interface{LinalgOp} in %arg0 : (!transform.any_op) -> !transform.any_op
    %1 = transform.structured.specialize %0 : (!transform.any_op) -> !transform.any_op
    transform.yield
  }
}
"#,
            custom: r#"#map = affine_map<(d0, d1) -> (d0, d1)>
module {
  func.func @specialize_add_int(%arg0: tensor<?x?xi32>, %arg1: tensor<?x?xi32>, %arg2: tensor<?x?xi32>) -> tensor<?x?xi32> {
    %0 = linalg.generic {indexing_maps = [#map, #map, #map], iterator_types = ["parallel", "parallel"]} ins(%arg0, %arg1 : tensor<?x?xi32>, tensor<?x?xi32>) outs(%arg2 : tensor<?x?xi32>) {
    ^bb0(%in: i32, %in_0: i32, %out: i32):
      %1 = arith.addi %in, %in_0 : i32
      linalg.yield %1 : i32
    } -> tensor<?x?xi32>
    return %0 : tensor<?x?xi32>
  }
  func.func @specialize_sub_int(%arg0: tensor<?x?xi32>, %arg1: tensor<?x?xi32>, %arg2: tensor<?x?xi32>) -> tensor<?x?xi32> {
    %0 = linalg.generic {indexing_maps = [#map, #map, #map], iterator_types = ["parallel", "parallel"]} ins(%arg0, %arg1 : tensor<?x?xi32>, tensor<?x?xi32>) outs(%arg2 : tensor<?x?xi32>) {
    ^bb0(%in: i32, %in_0: i32, %out: i32):
      %1 = arith.subi %in, %in_0 : i32
      linalg.yield %1 : i32
    } -> tensor<?x?xi32>
    return %0 : tensor<?x?xi32>
  }
  func.func @specialize_mul_int(%arg0: tensor<?x?xi32>, %arg1: tensor<?x?xi32>, %arg2: tensor<?x?xi32>) -> tensor<?x?xi32> {
    %0 = linalg.generic {indexing_maps = [#map, #map, #map], iterator_types = ["parallel", "parallel"]} ins(%arg0, %arg1 : tensor<?x?xi32>, tensor<?x?xi32>) outs(%arg2 : tensor<?x?xi32>) {
    ^bb0(%in: i32, %in_0: i32, %out: i32):
      %1 = arith.muli %in, %in_0 : i32
      linalg.yield %1 : i32
    } -> tensor<?x?xi32>
    return %0 : tensor<?x?xi32>
  }
  func.func @specialize_div_int(%arg0: tensor<?x?xi32>, %arg1: tensor<?x?xi32>, %arg2: tensor<?x?xi32>) -> tensor<?x?xi32> {
    %0 = linalg.generic {indexing_maps = [#map, #map, #map], iterator_types = ["parallel", "parallel"]} ins(%arg0, %arg1 : tensor<?x?xi32>, tensor<?x?xi32>) outs(%arg2 : tensor<?x?xi32>) {
    ^bb0(%in: i32, %in_0: i32, %out: i32):
      %1 = arith.divsi %in, %in_0 : i32
      linalg.yield %1 : i32
    } -> tensor<?x?xi32>
    return %0 : tensor<?x?xi32>
  }
  func.func @specialize_div_unsigned_int(%arg0: tensor<?x?xi32>, %arg1: tensor<?x?xi32>, %arg2: tensor<?x?xi32>) -> tensor<?x?xi32> {
    %0 = linalg.generic {indexing_maps = [#map, #map, #map], iterator_types = ["parallel", "parallel"]} ins(%arg0, %arg1 : tensor<?x?xi32>, tensor<?x?xi32>) outs(%arg2 : tensor<?x?xi32>) {
    ^bb0(%in: i32, %in_0: i32, %out: i32):
      %1 = arith.divui %in, %in_0 : i32
      linalg.yield %1 : i32
    } -> tensor<?x?xi32>
    return %0 : tensor<?x?xi32>
  }
  func.func @specialize_max_int(%arg0: tensor<?x?xi32>, %arg1: tensor<?x?xi32>, %arg2: tensor<?x?xi32>) -> tensor<?x?xi32> {
    %0 = linalg.generic {indexing_maps = [#map, #map, #map], iterator_types = ["parallel", "parallel"]} ins(%arg0, %arg1 : tensor<?x?xi32>, tensor<?x?xi32>) outs(%arg2 : tensor<?x?xi32>) {
    ^bb0(%in: i32, %in_0: i32, %out: i32):
      %1 = arith.maxsi %in, %in_0 : i32
      linalg.yield %1 : i32
    } -> tensor<?x?xi32>
    return %0 : tensor<?x?xi32>
  }
  func.func @specialize_min_int(%arg0: tensor<?x?xi32>, %arg1: tensor<?x?xi32>, %arg2: tensor<?x?xi32>) -> tensor<?x?xi32> {
    %0 = linalg.generic {indexing_maps = [#map, #map, #map], iterator_types = ["parallel", "parallel"]} ins(%arg0, %arg1 : tensor<?x?xi32>, tensor<?x?xi32>) outs(%arg2 : tensor<?x?xi32>) {
    ^bb0(%in: i32, %in_0: i32, %out: i32):
      %1 = arith.minsi %in, %in_0 : i32
      linalg.yield %1 : i32
    } -> tensor<?x?xi32>
    return %0 : tensor<?x?xi32>
  }
  func.func @specialize_add_float(%arg0: tensor<?x?xf32>, %arg1: tensor<?x?xf32>, %arg2: tensor<?x?xf32>) -> tensor<?x?xf32> {
    %0 = linalg.generic {indexing_maps = [#map, #map, #map], iterator_types = ["parallel", "parallel"]} ins(%arg0, %arg1 : tensor<?x?xf32>, tensor<?x?xf32>) outs(%arg2 : tensor<?x?xf32>) {
    ^bb0(%in: f32, %in_0: f32, %out: f32):
      %1 = arith.addf %in, %in_0 : f32
      linalg.yield %1 : f32
    } -> tensor<?x?xf32>
    return %0 : tensor<?x?xf32>
  }
  func.func @specialize_sub_float(%arg0: tensor<?x?xf32>, %arg1: tensor<?x?xf32>, %arg2: tensor<?x?xf32>) -> tensor<?x?xf32> {
    %0 = linalg.generic {indexing_maps = [#map, #map, #map], iterator_types = ["parallel", "parallel"]} ins(%arg0, %arg1 : tensor<?x?xf32>, tensor<?x?xf32>) outs(%arg2 : tensor<?x?xf32>) {
    ^bb0(%in: f32, %in_0: f32, %out: f32):
      %1 = arith.subf %in, %in_0 : f32
      linalg.yield %1 : f32
    } -> tensor<?x?xf32>
    return %0 : tensor<?x?xf32>
  }
  func.func @specialize_mul_float(%arg0: tensor<?x?xf32>, %arg1: tensor<?x?xf32>, %arg2: tensor<?x?xf32>) -> tensor<?x?xf32> {
    %0 = linalg.generic {indexing_maps = [#map, #map, #map], iterator_types = ["parallel", "parallel"]} ins(%arg0, %arg1 : tensor<?x?xf32>, tensor<?x?xf32>) outs(%arg2 : tensor<?x?xf32>) {
    ^bb0(%in: f32, %in_0: f32, %out: f32):
      %1 = arith.mulf %in, %in_0 : f32
      linalg.yield %1 : f32
    } -> tensor<?x?xf32>
    return %0 : tensor<?x?xf32>
  }
  func.func @specialize_div_float(%arg0: tensor<?x?xf32>, %arg1: tensor<?x?xf32>, %arg2: tensor<?x?xf32>) -> tensor<?x?xf32> {
    %0 = linalg.generic {indexing_maps = [#map, #map, #map], iterator_types = ["parallel", "parallel"]} ins(%arg0, %arg1 : tensor<?x?xf32>, tensor<?x?xf32>) outs(%arg2 : tensor<?x?xf32>) {
    ^bb0(%in: f32, %in_0: f32, %out: f32):
      %1 = arith.divf %in, %in_0 : f32
      linalg.yield %1 : f32
    } -> tensor<?x?xf32>
    return %0 : tensor<?x?xf32>
  }
  func.func @specialize_max_float(%arg0: tensor<?x?xf32>, %arg1: tensor<?x?xf32>, %arg2: tensor<?x?xf32>) -> tensor<?x?xf32> {
    %0 = linalg.generic {indexing_maps = [#map, #map, #map], iterator_types = ["parallel", "parallel"]} ins(%arg0, %arg1 : tensor<?x?xf32>, tensor<?x?xf32>) outs(%arg2 : tensor<?x?xf32>) {
    ^bb0(%in: f32, %in_0: f32, %out: f32):
      %1 = arith.maximumf %in, %in_0 : f32
      linalg.yield %1 : f32
    } -> tensor<?x?xf32>
    return %0 : tensor<?x?xf32>
  }
  func.func @specialize_min_float(%arg0: tensor<?x?xf32>, %arg1: tensor<?x?xf32>, %arg2: tensor<?x?xf32>) -> tensor<?x?xf32> {
    %0 = linalg.generic {indexing_maps = [#map, #map, #map], iterator_types = ["parallel", "parallel"]} ins(%arg0, %arg1 : tensor<?x?xf32>, tensor<?x?xf32>) outs(%arg2 : tensor<?x?xf32>) {
    ^bb0(%in: f32, %in_0: f32, %out: f32):
      %1 = arith.minimumf %in, %in_0 : f32
      linalg.yield %1 : f32
    } -> tensor<?x?xf32>
    return %0 : tensor<?x?xf32>
  }
  func.func @specialize_powf_float(%arg0: tensor<?x?xf32>, %arg1: tensor<?x?xf32>, %arg2: tensor<?x?xf32>) -> tensor<?x?xf32> {
    %0 = linalg.generic {indexing_maps = [#map, #map, #map], iterator_types = ["parallel", "parallel"]} ins(%arg0, %arg1 : tensor<?x?xf32>, tensor<?x?xf32>) outs(%arg2 : tensor<?x?xf32>) {
    ^bb0(%in: f32, %in_0: f32, %out: f32):
      %1 = math.powf %in, %in_0 : f32
      linalg.yield %1 : f32
    } -> tensor<?x?xf32>
    return %0 : tensor<?x?xf32>
  }
  func.func @specialize_add_complex(%arg0: tensor<?x?xcomplex<f32>>, %arg1: tensor<?x?xcomplex<f32>>, %arg2: tensor<?x?xcomplex<f32>>) -> tensor<?x?xcomplex<f32>> {
    %0 = linalg.generic {indexing_maps = [#map, #map, #map], iterator_types = ["parallel", "parallel"]} ins(%arg0, %arg1 : tensor<?x?xcomplex<f32>>, tensor<?x?xcomplex<f32>>) outs(%arg2 : tensor<?x?xcomplex<f32>>) {
    ^bb0(%in: complex<f32>, %in_0: complex<f32>, %out: complex<f32>):
      %1 = complex.add %in, %in_0 : complex<f32>
      linalg.yield %1 : complex<f32>
    } -> tensor<?x?xcomplex<f32>>
    return %0 : tensor<?x?xcomplex<f32>>
  }
  func.func @specialize_sub_complex(%arg0: tensor<?x?xcomplex<f32>>, %arg1: tensor<?x?xcomplex<f32>>, %arg2: tensor<?x?xcomplex<f32>>) -> tensor<?x?xcomplex<f32>> {
    %0 = linalg.generic {indexing_maps = [#map, #map, #map], iterator_types = ["parallel", "parallel"]} ins(%arg0, %arg1 : tensor<?x?xcomplex<f32>>, tensor<?x?xcomplex<f32>>) outs(%arg2 : tensor<?x?xcomplex<f32>>) {
    ^bb0(%in: complex<f32>, %in_0: complex<f32>, %out: complex<f32>):
      %1 = complex.sub %in, %in_0 : complex<f32>
      linalg.yield %1 : complex<f32>
    } -> tensor<?x?xcomplex<f32>>
    return %0 : tensor<?x?xcomplex<f32>>
  }
  func.func @specialize_mul_complex(%arg0: tensor<?x?xcomplex<f32>>, %arg1: tensor<?x?xcomplex<f32>>, %arg2: tensor<?x?xcomplex<f32>>) -> tensor<?x?xcomplex<f32>> {
    %0 = linalg.generic {indexing_maps = [#map, #map, #map], iterator_types = ["parallel", "parallel"]} ins(%arg0, %arg1 : tensor<?x?xcomplex<f32>>, tensor<?x?xcomplex<f32>>) outs(%arg2 : tensor<?x?xcomplex<f32>>) {
    ^bb0(%in: complex<f32>, %in_0: complex<f32>, %out: complex<f32>):
      %1 = complex.mul %in, %in_0 : complex<f32>
      linalg.yield %1 : complex<f32>
    } -> tensor<?x?xcomplex<f32>>
    return %0 : tensor<?x?xcomplex<f32>>
  }
  func.func @specialize_div_complex(%arg0: tensor<?x?xcomplex<f32>>, %arg1: tensor<?x?xcomplex<f32>>, %arg2: tensor<?x?xcomplex<f32>>) -> tensor<?x?xcomplex<f32>> {
    %0 = linalg.generic {indexing_maps = [#map, #map, #map], iterator_types = ["parallel", "parallel"]} ins(%arg0, %arg1 : tensor<?x?xcomplex<f32>>, tensor<?x?xcomplex<f32>>) outs(%arg2 : tensor<?x?xcomplex<f32>>) {
    ^bb0(%in: complex<f32>, %in_0: complex<f32>, %out: complex<f32>):
      %1 = complex.div %in, %in_0 : complex<f32>
      linalg.yield %1 : complex<f32>
    } -> tensor<?x?xcomplex<f32>>
    return %0 : tensor<?x?xcomplex<f32>>
  }
  func.func @specialize_add_bool(%arg0: tensor<?x?xi1>, %arg1: tensor<?x?xi1>, %arg2: tensor<?x?xi1>) -> tensor<?x?xi1> {
    %0 = linalg.generic {indexing_maps = [#map, #map, #map], iterator_types = ["parallel", "parallel"]} ins(%arg0, %arg1 : tensor<?x?xi1>, tensor<?x?xi1>) outs(%arg2 : tensor<?x?xi1>) {
    ^bb0(%in: i1, %in_0: i1, %out: i1):
      %1 = arith.ori %in, %in_0 : i1
      linalg.yield %1 : i1
    } -> tensor<?x?xi1>
    return %0 : tensor<?x?xi1>
  }
  func.func @specialize_mul_bool(%arg0: tensor<?x?xi1>, %arg1: tensor<?x?xi1>, %arg2: tensor<?x?xi1>) -> tensor<?x?xi1> {
    %0 = linalg.generic {indexing_maps = [#map, #map, #map], iterator_types = ["parallel", "parallel"]} ins(%arg0, %arg1 : tensor<?x?xi1>, tensor<?x?xi1>) outs(%arg2 : tensor<?x?xi1>) {
    ^bb0(%in: i1, %in_0: i1, %out: i1):
      %1 = arith.andi %in, %in_0 : i1
      linalg.yield %1 : i1
    } -> tensor<?x?xi1>
    return %0 : tensor<?x?xi1>
  }
  func.func @specialize_sub_swapped_operands(%arg0: tensor<?x?xf32>, %arg1: tensor<?x?xf32>, %arg2: tensor<?x?xf32>) -> tensor<?x?xf32> {
    %0 = linalg.generic {indexing_maps = [#map, #map, #map], iterator_types = ["parallel", "parallel"]} ins(%arg0, %arg1 : tensor<?x?xf32>, tensor<?x?xf32>) outs(%arg2 : tensor<?x?xf32>) {
    ^bb0(%in: f32, %in_0: f32, %out: f32):
      %1 = arith.subf %in_0, %in : f32
      linalg.yield %1 : f32
    } -> tensor<?x?xf32>
    return %0 : tensor<?x?xf32>
  }
  module attributes {transform.with_named_sequence} {
    transform.named_sequence @__transform_main(%arg0: !transform.any_op {transform.readonly}) {
      %0 = transform.structured.match interface{LinalgOp} in %arg0 : (!transform.any_op) -> !transform.any_op
      %1 = transform.structured.specialize %0 : (!transform.any_op) -> !transform.any_op
      transform.yield 
    }
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1) -> (d0, d1)>
"builtin.module"() ({
  "func.func"() <{function_type = (tensor<?x?xi32>, tensor<?x?xi32>, tensor<?x?xi32>) -> tensor<?x?xi32>, sym_name = "specialize_add_int"}> ({
  ^bb0(%arg121: tensor<?x?xi32>, %arg122: tensor<?x?xi32>, %arg123: tensor<?x?xi32>):
    %42 = "linalg.generic"(%arg121, %arg122, %arg123) <{indexing_maps = [#map, #map, #map], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg124: i32, %arg125: i32, %arg126: i32):
      %43 = "arith.addi"(%arg124, %arg125) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      "linalg.yield"(%43) : (i32) -> ()
    }) : (tensor<?x?xi32>, tensor<?x?xi32>, tensor<?x?xi32>) -> tensor<?x?xi32>
    "func.return"(%42) : (tensor<?x?xi32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?x?xi32>, tensor<?x?xi32>, tensor<?x?xi32>) -> tensor<?x?xi32>, sym_name = "specialize_sub_int"}> ({
  ^bb0(%arg115: tensor<?x?xi32>, %arg116: tensor<?x?xi32>, %arg117: tensor<?x?xi32>):
    %40 = "linalg.generic"(%arg115, %arg116, %arg117) <{indexing_maps = [#map, #map, #map], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg118: i32, %arg119: i32, %arg120: i32):
      %41 = "arith.subi"(%arg118, %arg119) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      "linalg.yield"(%41) : (i32) -> ()
    }) : (tensor<?x?xi32>, tensor<?x?xi32>, tensor<?x?xi32>) -> tensor<?x?xi32>
    "func.return"(%40) : (tensor<?x?xi32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?x?xi32>, tensor<?x?xi32>, tensor<?x?xi32>) -> tensor<?x?xi32>, sym_name = "specialize_mul_int"}> ({
  ^bb0(%arg109: tensor<?x?xi32>, %arg110: tensor<?x?xi32>, %arg111: tensor<?x?xi32>):
    %38 = "linalg.generic"(%arg109, %arg110, %arg111) <{indexing_maps = [#map, #map, #map], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg112: i32, %arg113: i32, %arg114: i32):
      %39 = "arith.muli"(%arg112, %arg113) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
      "linalg.yield"(%39) : (i32) -> ()
    }) : (tensor<?x?xi32>, tensor<?x?xi32>, tensor<?x?xi32>) -> tensor<?x?xi32>
    "func.return"(%38) : (tensor<?x?xi32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?x?xi32>, tensor<?x?xi32>, tensor<?x?xi32>) -> tensor<?x?xi32>, sym_name = "specialize_div_int"}> ({
  ^bb0(%arg103: tensor<?x?xi32>, %arg104: tensor<?x?xi32>, %arg105: tensor<?x?xi32>):
    %36 = "linalg.generic"(%arg103, %arg104, %arg105) <{indexing_maps = [#map, #map, #map], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg106: i32, %arg107: i32, %arg108: i32):
      %37 = "arith.divsi"(%arg106, %arg107) : (i32, i32) -> i32
      "linalg.yield"(%37) : (i32) -> ()
    }) : (tensor<?x?xi32>, tensor<?x?xi32>, tensor<?x?xi32>) -> tensor<?x?xi32>
    "func.return"(%36) : (tensor<?x?xi32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?x?xi32>, tensor<?x?xi32>, tensor<?x?xi32>) -> tensor<?x?xi32>, sym_name = "specialize_div_unsigned_int"}> ({
  ^bb0(%arg97: tensor<?x?xi32>, %arg98: tensor<?x?xi32>, %arg99: tensor<?x?xi32>):
    %34 = "linalg.generic"(%arg97, %arg98, %arg99) <{indexing_maps = [#map, #map, #map], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg100: i32, %arg101: i32, %arg102: i32):
      %35 = "arith.divui"(%arg100, %arg101) : (i32, i32) -> i32
      "linalg.yield"(%35) : (i32) -> ()
    }) : (tensor<?x?xi32>, tensor<?x?xi32>, tensor<?x?xi32>) -> tensor<?x?xi32>
    "func.return"(%34) : (tensor<?x?xi32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?x?xi32>, tensor<?x?xi32>, tensor<?x?xi32>) -> tensor<?x?xi32>, sym_name = "specialize_max_int"}> ({
  ^bb0(%arg91: tensor<?x?xi32>, %arg92: tensor<?x?xi32>, %arg93: tensor<?x?xi32>):
    %32 = "linalg.generic"(%arg91, %arg92, %arg93) <{indexing_maps = [#map, #map, #map], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg94: i32, %arg95: i32, %arg96: i32):
      %33 = "arith.maxsi"(%arg94, %arg95) : (i32, i32) -> i32
      "linalg.yield"(%33) : (i32) -> ()
    }) : (tensor<?x?xi32>, tensor<?x?xi32>, tensor<?x?xi32>) -> tensor<?x?xi32>
    "func.return"(%32) : (tensor<?x?xi32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?x?xi32>, tensor<?x?xi32>, tensor<?x?xi32>) -> tensor<?x?xi32>, sym_name = "specialize_min_int"}> ({
  ^bb0(%arg85: tensor<?x?xi32>, %arg86: tensor<?x?xi32>, %arg87: tensor<?x?xi32>):
    %30 = "linalg.generic"(%arg85, %arg86, %arg87) <{indexing_maps = [#map, #map, #map], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg88: i32, %arg89: i32, %arg90: i32):
      %31 = "arith.minsi"(%arg88, %arg89) : (i32, i32) -> i32
      "linalg.yield"(%31) : (i32) -> ()
    }) : (tensor<?x?xi32>, tensor<?x?xi32>, tensor<?x?xi32>) -> tensor<?x?xi32>
    "func.return"(%30) : (tensor<?x?xi32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?x?xf32>, tensor<?x?xf32>, tensor<?x?xf32>) -> tensor<?x?xf32>, sym_name = "specialize_add_float"}> ({
  ^bb0(%arg79: tensor<?x?xf32>, %arg80: tensor<?x?xf32>, %arg81: tensor<?x?xf32>):
    %28 = "linalg.generic"(%arg79, %arg80, %arg81) <{indexing_maps = [#map, #map, #map], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg82: f32, %arg83: f32, %arg84: f32):
      %29 = "arith.addf"(%arg82, %arg83) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%29) : (f32) -> ()
    }) : (tensor<?x?xf32>, tensor<?x?xf32>, tensor<?x?xf32>) -> tensor<?x?xf32>
    "func.return"(%28) : (tensor<?x?xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?x?xf32>, tensor<?x?xf32>, tensor<?x?xf32>) -> tensor<?x?xf32>, sym_name = "specialize_sub_float"}> ({
  ^bb0(%arg73: tensor<?x?xf32>, %arg74: tensor<?x?xf32>, %arg75: tensor<?x?xf32>):
    %26 = "linalg.generic"(%arg73, %arg74, %arg75) <{indexing_maps = [#map, #map, #map], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg76: f32, %arg77: f32, %arg78: f32):
      %27 = "arith.subf"(%arg76, %arg77) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%27) : (f32) -> ()
    }) : (tensor<?x?xf32>, tensor<?x?xf32>, tensor<?x?xf32>) -> tensor<?x?xf32>
    "func.return"(%26) : (tensor<?x?xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?x?xf32>, tensor<?x?xf32>, tensor<?x?xf32>) -> tensor<?x?xf32>, sym_name = "specialize_mul_float"}> ({
  ^bb0(%arg67: tensor<?x?xf32>, %arg68: tensor<?x?xf32>, %arg69: tensor<?x?xf32>):
    %24 = "linalg.generic"(%arg67, %arg68, %arg69) <{indexing_maps = [#map, #map, #map], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg70: f32, %arg71: f32, %arg72: f32):
      %25 = "arith.mulf"(%arg70, %arg71) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%25) : (f32) -> ()
    }) : (tensor<?x?xf32>, tensor<?x?xf32>, tensor<?x?xf32>) -> tensor<?x?xf32>
    "func.return"(%24) : (tensor<?x?xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?x?xf32>, tensor<?x?xf32>, tensor<?x?xf32>) -> tensor<?x?xf32>, sym_name = "specialize_div_float"}> ({
  ^bb0(%arg61: tensor<?x?xf32>, %arg62: tensor<?x?xf32>, %arg63: tensor<?x?xf32>):
    %22 = "linalg.generic"(%arg61, %arg62, %arg63) <{indexing_maps = [#map, #map, #map], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg64: f32, %arg65: f32, %arg66: f32):
      %23 = "arith.divf"(%arg64, %arg65) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%23) : (f32) -> ()
    }) : (tensor<?x?xf32>, tensor<?x?xf32>, tensor<?x?xf32>) -> tensor<?x?xf32>
    "func.return"(%22) : (tensor<?x?xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?x?xf32>, tensor<?x?xf32>, tensor<?x?xf32>) -> tensor<?x?xf32>, sym_name = "specialize_max_float"}> ({
  ^bb0(%arg55: tensor<?x?xf32>, %arg56: tensor<?x?xf32>, %arg57: tensor<?x?xf32>):
    %20 = "linalg.generic"(%arg55, %arg56, %arg57) <{indexing_maps = [#map, #map, #map], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg58: f32, %arg59: f32, %arg60: f32):
      %21 = "arith.maximumf"(%arg58, %arg59) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%21) : (f32) -> ()
    }) : (tensor<?x?xf32>, tensor<?x?xf32>, tensor<?x?xf32>) -> tensor<?x?xf32>
    "func.return"(%20) : (tensor<?x?xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?x?xf32>, tensor<?x?xf32>, tensor<?x?xf32>) -> tensor<?x?xf32>, sym_name = "specialize_min_float"}> ({
  ^bb0(%arg49: tensor<?x?xf32>, %arg50: tensor<?x?xf32>, %arg51: tensor<?x?xf32>):
    %18 = "linalg.generic"(%arg49, %arg50, %arg51) <{indexing_maps = [#map, #map, #map], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg52: f32, %arg53: f32, %arg54: f32):
      %19 = "arith.minimumf"(%arg52, %arg53) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%19) : (f32) -> ()
    }) : (tensor<?x?xf32>, tensor<?x?xf32>, tensor<?x?xf32>) -> tensor<?x?xf32>
    "func.return"(%18) : (tensor<?x?xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?x?xf32>, tensor<?x?xf32>, tensor<?x?xf32>) -> tensor<?x?xf32>, sym_name = "specialize_powf_float"}> ({
  ^bb0(%arg43: tensor<?x?xf32>, %arg44: tensor<?x?xf32>, %arg45: tensor<?x?xf32>):
    %16 = "linalg.generic"(%arg43, %arg44, %arg45) <{indexing_maps = [#map, #map, #map], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg46: f32, %arg47: f32, %arg48: f32):
      %17 = "math.powf"(%arg46, %arg47) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%17) : (f32) -> ()
    }) : (tensor<?x?xf32>, tensor<?x?xf32>, tensor<?x?xf32>) -> tensor<?x?xf32>
    "func.return"(%16) : (tensor<?x?xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?x?xcomplex<f32>>, tensor<?x?xcomplex<f32>>, tensor<?x?xcomplex<f32>>) -> tensor<?x?xcomplex<f32>>, sym_name = "specialize_add_complex"}> ({
  ^bb0(%arg37: tensor<?x?xcomplex<f32>>, %arg38: tensor<?x?xcomplex<f32>>, %arg39: tensor<?x?xcomplex<f32>>):
    %14 = "linalg.generic"(%arg37, %arg38, %arg39) <{indexing_maps = [#map, #map, #map], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg40: complex<f32>, %arg41: complex<f32>, %arg42: complex<f32>):
      %15 = "complex.add"(%arg40, %arg41) <{fastmath = #arith.fastmath<none>}> : (complex<f32>, complex<f32>) -> complex<f32>
      "linalg.yield"(%15) : (complex<f32>) -> ()
    }) : (tensor<?x?xcomplex<f32>>, tensor<?x?xcomplex<f32>>, tensor<?x?xcomplex<f32>>) -> tensor<?x?xcomplex<f32>>
    "func.return"(%14) : (tensor<?x?xcomplex<f32>>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?x?xcomplex<f32>>, tensor<?x?xcomplex<f32>>, tensor<?x?xcomplex<f32>>) -> tensor<?x?xcomplex<f32>>, sym_name = "specialize_sub_complex"}> ({
  ^bb0(%arg31: tensor<?x?xcomplex<f32>>, %arg32: tensor<?x?xcomplex<f32>>, %arg33: tensor<?x?xcomplex<f32>>):
    %12 = "linalg.generic"(%arg31, %arg32, %arg33) <{indexing_maps = [#map, #map, #map], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg34: complex<f32>, %arg35: complex<f32>, %arg36: complex<f32>):
      %13 = "complex.sub"(%arg34, %arg35) <{fastmath = #arith.fastmath<none>}> : (complex<f32>, complex<f32>) -> complex<f32>
      "linalg.yield"(%13) : (complex<f32>) -> ()
    }) : (tensor<?x?xcomplex<f32>>, tensor<?x?xcomplex<f32>>, tensor<?x?xcomplex<f32>>) -> tensor<?x?xcomplex<f32>>
    "func.return"(%12) : (tensor<?x?xcomplex<f32>>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?x?xcomplex<f32>>, tensor<?x?xcomplex<f32>>, tensor<?x?xcomplex<f32>>) -> tensor<?x?xcomplex<f32>>, sym_name = "specialize_mul_complex"}> ({
  ^bb0(%arg25: tensor<?x?xcomplex<f32>>, %arg26: tensor<?x?xcomplex<f32>>, %arg27: tensor<?x?xcomplex<f32>>):
    %10 = "linalg.generic"(%arg25, %arg26, %arg27) <{indexing_maps = [#map, #map, #map], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg28: complex<f32>, %arg29: complex<f32>, %arg30: complex<f32>):
      %11 = "complex.mul"(%arg28, %arg29) <{fastmath = #arith.fastmath<none>}> : (complex<f32>, complex<f32>) -> complex<f32>
      "linalg.yield"(%11) : (complex<f32>) -> ()
    }) : (tensor<?x?xcomplex<f32>>, tensor<?x?xcomplex<f32>>, tensor<?x?xcomplex<f32>>) -> tensor<?x?xcomplex<f32>>
    "func.return"(%10) : (tensor<?x?xcomplex<f32>>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?x?xcomplex<f32>>, tensor<?x?xcomplex<f32>>, tensor<?x?xcomplex<f32>>) -> tensor<?x?xcomplex<f32>>, sym_name = "specialize_div_complex"}> ({
  ^bb0(%arg19: tensor<?x?xcomplex<f32>>, %arg20: tensor<?x?xcomplex<f32>>, %arg21: tensor<?x?xcomplex<f32>>):
    %8 = "linalg.generic"(%arg19, %arg20, %arg21) <{indexing_maps = [#map, #map, #map], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg22: complex<f32>, %arg23: complex<f32>, %arg24: complex<f32>):
      %9 = "complex.div"(%arg22, %arg23) <{fastmath = #arith.fastmath<none>}> : (complex<f32>, complex<f32>) -> complex<f32>
      "linalg.yield"(%9) : (complex<f32>) -> ()
    }) : (tensor<?x?xcomplex<f32>>, tensor<?x?xcomplex<f32>>, tensor<?x?xcomplex<f32>>) -> tensor<?x?xcomplex<f32>>
    "func.return"(%8) : (tensor<?x?xcomplex<f32>>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?x?xi1>, tensor<?x?xi1>, tensor<?x?xi1>) -> tensor<?x?xi1>, sym_name = "specialize_add_bool"}> ({
  ^bb0(%arg13: tensor<?x?xi1>, %arg14: tensor<?x?xi1>, %arg15: tensor<?x?xi1>):
    %6 = "linalg.generic"(%arg13, %arg14, %arg15) <{indexing_maps = [#map, #map, #map], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg16: i1, %arg17: i1, %arg18: i1):
      %7 = "arith.ori"(%arg16, %arg17) : (i1, i1) -> i1
      "linalg.yield"(%7) : (i1) -> ()
    }) : (tensor<?x?xi1>, tensor<?x?xi1>, tensor<?x?xi1>) -> tensor<?x?xi1>
    "func.return"(%6) : (tensor<?x?xi1>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?x?xi1>, tensor<?x?xi1>, tensor<?x?xi1>) -> tensor<?x?xi1>, sym_name = "specialize_mul_bool"}> ({
  ^bb0(%arg7: tensor<?x?xi1>, %arg8: tensor<?x?xi1>, %arg9: tensor<?x?xi1>):
    %4 = "linalg.generic"(%arg7, %arg8, %arg9) <{indexing_maps = [#map, #map, #map], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg10: i1, %arg11: i1, %arg12: i1):
      %5 = "arith.andi"(%arg10, %arg11) : (i1, i1) -> i1
      "linalg.yield"(%5) : (i1) -> ()
    }) : (tensor<?x?xi1>, tensor<?x?xi1>, tensor<?x?xi1>) -> tensor<?x?xi1>
    "func.return"(%4) : (tensor<?x?xi1>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (tensor<?x?xf32>, tensor<?x?xf32>, tensor<?x?xf32>) -> tensor<?x?xf32>, sym_name = "specialize_sub_swapped_operands"}> ({
  ^bb0(%arg1: tensor<?x?xf32>, %arg2: tensor<?x?xf32>, %arg3: tensor<?x?xf32>):
    %2 = "linalg.generic"(%arg1, %arg2, %arg3) <{indexing_maps = [#map, #map, #map], iterator_types = [#linalg.iterator_type<parallel>, #linalg.iterator_type<parallel>], operandSegmentSizes = array<i32: 2, 1>}> ({
    ^bb0(%arg4: f32, %arg5: f32, %arg6: f32):
      %3 = "arith.subf"(%arg5, %arg4) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
      "linalg.yield"(%3) : (f32) -> ()
    }) : (tensor<?x?xf32>, tensor<?x?xf32>, tensor<?x?xf32>) -> tensor<?x?xf32>
    "func.return"(%2) : (tensor<?x?xf32>) -> ()
  }) : () -> ()
  "builtin.module"() ({
    "transform.named_sequence"() <{arg_attrs = [{transform.readonly}], function_type = (!transform.any_op) -> (), sym_name = "__transform_main"}> ({
    ^bb0(%arg0: !transform.any_op):
      %0 = "transform.structured.match"(%arg0) <{interface = 0 : i32}> : (!transform.any_op) -> !transform.any_op
      %1 = "transform.structured.specialize"(%0) <{emit_category = false}> : (!transform.any_op) -> !transform.any_op
      "transform.yield"() : () -> ()
    }) : () -> ()
  }) {transform.with_named_sequence} : () -> ()
}) : () -> ()

"#,
        }
        accept arith_dialect_cover_5 {
            input: r#"module {
  func.func @main() {
    %c10000000 = arith.constant 10000000 : index
    %false = arith.constant false
    %c32768 = arith.constant 32768 : index
    %c31_i32 = arith.constant 31 : i32
    %c-1_i32 = arith.constant -1 : i32
    %c5_i32 = arith.constant 5 : i32
    %c0_i32 = arith.constant 0 : i32
    %c0 = arith.constant 0 : index
    %c8 = arith.constant 8 : index
    %c64 = arith.constant 64 : index
    %c2 = arith.constant 2 : index
    %c32768_i32 = arith.constant 32768 : i32
    %c128 = arith.constant 128 : index
    %c1 = arith.constant 1 : index
    %0 = llvm.mlir.constant(1 : i64) : i64
    %1 = llvm.mlir.constant(128 : i64) : i64
    %2 = llvm.mlir.constant(0 : i64) : i64
    %f0 = arith.constant 0.0 : f16
    %f123 = arith.constant 1.123 : f16
    
    %srcMemref_host = memref.alloc() : memref<128x128xf16>
    %dstMemref_host = memref.alloc() : memref<128x128xf16>
    scf.for %arg0 = %c0 to %c128 step %c1 {
      scf.for %arg1 = %c0 to %c64 step %c1 {
        %d1 = arith.index_cast %arg0 : index to i32
        %d2 = arith.index_cast %arg1 : index to i32
        %d3 = arith.sitofp %d1 : i32 to f16
        %d4 = arith.sitofp %d2 : i32 to f16
        %d5 = arith.addf %d3, %f123 : f16
        %d6 = arith.constant 3.12 : f16
        %d7 = arith.mulf %d5, %d6 : f16
        %d8 = arith.addf %d7, %d5 : f16
        %d9 = arith.constant 0.178 : f16
        %d10 = arith.divf %d9, %d8 : f16
        memref.store %d10, %srcMemref_host[%arg0, %arg1] : memref<128x128xf16>
        memref.store %f0, %dstMemref_host[%arg0, %arg1] : memref<128x128xf16>
      }
    }

    %s1 = gpu.wait async
    %srcMemref, %s2 = gpu.alloc async [%s1] () : memref<128x128xf16>
    %dstMemref, %s3 = gpu.alloc async [%s2] () : memref<128x128xf16>
    %s4 = gpu.memcpy async [%s3] %srcMemref, %srcMemref_host : memref<128x128xf16>, memref<128x128xf16>
    %s5 = gpu.memcpy async [%s4] %dstMemref, %dstMemref_host : memref<128x128xf16>, memref<128x128xf16>

    %expand_shape = memref.expand_shape %srcMemref [[0, 1], [2, 3]] output_shape [2, 64, 2, 64] : memref<128x128xf16> into memref<2x64x2x64xf16>
    %transpose = memref.transpose %expand_shape (d0, d1, d2, d3) -> (d0, d2, d1, d3) : memref<2x64x2x64xf16> to memref<2x2x64x64xf16, strided<[8192, 64, 128, 1]>>
    %cast = memref.cast %transpose : memref<2x2x64x64xf16, strided<[8192, 64, 128, 1]>> to memref<*xf16>
    %24 = nvgpu.tma.create.descriptor %cast box[%c2, %c2, %c64, %c64] : memref<*xf16> -> <tensor = memref<2x2x64x64xf16, 3>, swizzle = none, l2promo = none, oob = zero, interleave = none>
    
    gpu.launch 
      blocks(%arg2, %arg3, %arg4) in (%arg8 = %c1, %arg9 = %c1, %arg10 = %c1) 
      threads(%arg5, %arg6, %arg7) in (%arg11 = %c128, %arg12 = %c1, %arg13 = %c1) 
      dynamic_shared_memory_size %c32768_i32 
    {
      %26 = gpu.dynamic_shared_memory : memref<?xi8, #gpu.address_space<workgroup>>
      %view = memref.view %26[%c0][] : memref<?xi8, #gpu.address_space<workgroup>> to memref<2x2x64x64xf16, #gpu.address_space<workgroup>>
      %27 = nvgpu.mbarrier.create -> <memorySpace = #gpu.address_space<workgroup>>
      %thread_id_x = gpu.thread_id x
      %28 = arith.index_cast %thread_id_x : index to i32
      %29 = arith.shrui %28, %c5_i32 : i32
      %30 = nvvm.shfl.sync idx %c-1_i32, %29, %c0_i32, %c31_i32 : i32 -> i32
      %31 = arith.cmpi eq, %30, %c0_i32 : i32
      %32 = nvvm.elect.sync -> i1
      %33 = arith.andi %31, %32 : i1
      scf.if %33 {
        nvgpu.mbarrier.init %27[%c0], %c1 : <memorySpace = #gpu.address_space<workgroup>>
      }
      %34 = nvvm.shfl.sync idx %c-1_i32, %29, %c0_i32, %c31_i32 : i32 -> i32
      %35 = arith.cmpi eq, %34, %c0_i32 : i32
      %36 = nvvm.elect.sync -> i1
      %37 = arith.andi %35, %36 : i1
      scf.if %37 {
        nvgpu.mbarrier.arrive.expect_tx %27[%c0], %c32768 : <memorySpace = #gpu.address_space<workgroup>>
        nvgpu.tma.async.load %24[%c0, %c0, %c0, %c0], %27[%c0] to %view : <tensor = memref<2x2x64x64xf16, 3>, swizzle = none, l2promo = none, oob = zero, interleave = none>, <memorySpace = #gpu.address_space<workgroup>> -> memref<2x2x64x64xf16, #gpu.address_space<workgroup>>
      }
      nvgpu.mbarrier.try_wait.parity %27[%c0], %false, %c10000000 : <memorySpace = #gpu.address_space<workgroup>>
      scf.for %arg14 = %c0 to %c2 step %c1 {
        scf.for %arg15 = %c0 to %c2 step %c1 {
          %38 = arith.muli %arg14, %c64 : index
          %39 = arith.muli %arg15, %c64 : index
          %subview = memref.subview %view[%arg14, %arg15, 0, 0] [1, 1, 64, 64] [1, 1, 1, 1] : memref<2x2x64x64xf16, #gpu.address_space<workgroup>> to memref<64x64xf16, strided<[64, 1], offset: ?>, #gpu.address_space<workgroup>>
          %subview_0 = memref.subview %dstMemref[%38, %39] [64, 64] [1, 1] : memref<128x128xf16> to memref<64x64xf16, strided<[128, 1], offset: ?>>
          %block_dim_x = gpu.block_dim x
          %thread_id_y = gpu.thread_id y
          %40 = arith.muli %thread_id_y, %block_dim_x : index
          %41 = arith.addi %thread_id_x, %40 : index
          %block_dim_y = gpu.block_dim y
          %42 = arith.muli %block_dim_x, %block_dim_y : index
          %thread_id_z = gpu.thread_id z
          %43 = arith.muli %thread_id_z, %42 : index
          %44 = arith.addi %41, %43 : index
          %45 = arith.cmpi eq, %44, %c0 : index
          scf.if %45 {
            scf.for %arg16 = %c0 to %c64 step %c1 {
              scf.for %arg17 = %c0 to %c64 step %c1 {
                %46 = memref.load %subview[%arg16, %arg17] : memref<64x64xf16, strided<[64, 1], offset: ?>, #gpu.address_space<workgroup>>
                memref.store %46, %subview_0[%arg16, %arg17] : memref<64x64xf16, strided<[128, 1], offset: ?>>
              }
            }
          }
          gpu.barrier
        }
      }
      gpu.terminator
    }

    %s6 = gpu.memcpy async [%s5] %dstMemref_host, %dstMemref  : memref<128x128xf16>, memref<128x128xf16>
    gpu.wait [%s6]

   %errorCount, %correctCount =  scf.for %arg0 = %c0 to %c128 step %c1 iter_args(%ec1 = %c0, %cc1 = %c0) -> (index,index) {
      %ec2, %cc2 = scf.for %arg1 = %c0 to %c64 step %c1 iter_args(%ec2 = %ec1, %cc2 = %cc1) -> (index, index) { 
        %v1 = memref.load %dstMemref_host[%arg0, %arg1] : memref<128x128xf16>
        %v2 = memref.load %srcMemref_host[%arg0, %arg1] : memref<128x128xf16>
        %p = arith.cmpf one, %v1, %v2 : f16        
        %ec3, %cc3 = scf.if %p -> (index, index) {
          %ec3 = arith.addi %ec2, %c1 : index
          scf.yield %ec3, %cc2 : index, index
        } else {
          %cc3 = arith.addi %cc2, %c1 : index
          scf.yield %ec2, %cc3 : index, index
        }
      scf.yield %ec3, %cc3 : index,index
      }
      scf.yield %ec2, %cc2 : index,index
    }
    
    vector.print str "Correct Results :"
    vector.print %correctCount : index
    vector.print str "Incorrect Results :"
    vector.print %errorCount : index
    return
  }
}
"#,
            custom: r#"module {
  func.func @main() {
    %c10000000 = arith.constant 10000000 : index
    %false = arith.constant false
    %c32768 = arith.constant 32768 : index
    %c31_i32 = arith.constant 31 : i32
    %c-1_i32 = arith.constant -1 : i32
    %c5_i32 = arith.constant 5 : i32
    %c0_i32 = arith.constant 0 : i32
    %c0 = arith.constant 0 : index
    %c8 = arith.constant 8 : index
    %c64 = arith.constant 64 : index
    %c2 = arith.constant 2 : index
    %c32768_i32 = arith.constant 32768 : i32
    %c128 = arith.constant 128 : index
    %c1 = arith.constant 1 : index
    %0 = llvm.mlir.constant(1 : i64) : i64
    %1 = llvm.mlir.constant(128 : i64) : i64
    %2 = llvm.mlir.constant(0 : i64) : i64
    %cst = arith.constant 0.000000e+00 : f16
    %cst_0 = arith.constant 1.123050e+00 : f16
    %alloc = memref.alloc() : memref<128x128xf16>
    %alloc_1 = memref.alloc() : memref<128x128xf16>
    scf.for %arg0 = %c0 to %c128 step %c1 {
      scf.for %arg1 = %c0 to %c64 step %c1 {
        %9 = arith.index_cast %arg0 : index to i32
        %10 = arith.index_cast %arg1 : index to i32
        %11 = arith.sitofp %9 : i32 to f16
        %12 = arith.sitofp %10 : i32 to f16
        %13 = arith.addf %11, %cst_0 : f16
        %cst_4 = arith.constant 3.119140e+00 : f16
        %14 = arith.mulf %13, %cst_4 : f16
        %15 = arith.addf %14, %13 : f16
        %cst_5 = arith.constant 1.779790e-01 : f16
        %16 = arith.divf %cst_5, %15 : f16
        memref.store %16, %alloc[%arg0, %arg1] : memref<128x128xf16>
        memref.store %cst, %alloc_1[%arg0, %arg1] : memref<128x128xf16>
      }
    }
    %3 = gpu.wait async
    %memref, %asyncToken = gpu.alloc async [%3] () : memref<128x128xf16>
    %memref_2, %asyncToken_3 = gpu.alloc async [%asyncToken] () : memref<128x128xf16>
    %4 = gpu.memcpy async [%asyncToken_3] %memref, %alloc : memref<128x128xf16>, memref<128x128xf16>
    %5 = gpu.memcpy async [%4] %memref_2, %alloc_1 : memref<128x128xf16>, memref<128x128xf16>
    %expand_shape = memref.expand_shape %memref [[0, 1], [2, 3]] output_shape [2, 64, 2, 64] : memref<128x128xf16> into memref<2x64x2x64xf16>
    %transpose = memref.transpose %expand_shape (d0, d1, d2, d3) -> (d0, d2, d1, d3) : memref<2x64x2x64xf16> to memref<2x2x64x64xf16, strided<[8192, 64, 128, 1]>>
    %cast = memref.cast %transpose : memref<2x2x64x64xf16, strided<[8192, 64, 128, 1]>> to memref<*xf16>
    %6 = nvgpu.tma.create.descriptor %cast box[%c2, %c2, %c64, %c64] : memref<*xf16> -> <tensor = memref<2x2x64x64xf16, 3>, swizzle = none, l2promo = none, oob = zero, interleave = none>
    gpu.launch blocks(%arg0, %arg1, %arg2) in (%arg6 = %c1, %arg7 = %c1, %arg8 = %c1) threads(%arg3, %arg4, %arg5) in (%arg9 = %c128, %arg10 = %c1, %arg11 = %c1) dynamic_shared_memory_size %c32768_i32 {
      %9 = gpu.dynamic_shared_memory : memref<?xi8, #gpu.address_space<workgroup>>
      %view = memref.view %9[%c0][] : memref<?xi8, #gpu.address_space<workgroup>> to memref<2x2x64x64xf16, #gpu.address_space<workgroup>>
      %10 = nvgpu.mbarrier.create -> <memorySpace = #gpu.address_space<workgroup>>
      %thread_id_x = gpu.thread_id x
      %11 = arith.index_cast %thread_id_x : index to i32
      %12 = arith.shrui %11, %c5_i32 : i32
      %13 = nvvm.shfl.sync idx %c-1_i32, %12, %c0_i32, %c31_i32 : i32 -> i32
      %14 = arith.cmpi eq, %13, %c0_i32 : i32
      %15 = nvvm.elect.sync -> i1
      %16 = arith.andi %14, %15 : i1
      scf.if %16 {
        nvgpu.mbarrier.init %10[%c0], %c1 : <memorySpace = #gpu.address_space<workgroup>>
      }
      %17 = nvvm.shfl.sync idx %c-1_i32, %12, %c0_i32, %c31_i32 : i32 -> i32
      %18 = arith.cmpi eq, %17, %c0_i32 : i32
      %19 = nvvm.elect.sync -> i1
      %20 = arith.andi %18, %19 : i1
      scf.if %20 {
        nvgpu.mbarrier.arrive.expect_tx %10[%c0], %c32768 : <memorySpace = #gpu.address_space<workgroup>>
        nvgpu.tma.async.load %6[%c0, %c0, %c0, %c0], %10[%c0] to %view : <tensor = memref<2x2x64x64xf16, 3>, swizzle = none, l2promo = none, oob = zero, interleave = none>, <memorySpace = #gpu.address_space<workgroup>> -> memref<2x2x64x64xf16, #gpu.address_space<workgroup>>
      }
      nvgpu.mbarrier.try_wait.parity %10[%c0], %false, %c10000000 : <memorySpace = #gpu.address_space<workgroup>>
      scf.for %arg12 = %c0 to %c2 step %c1 {
        scf.for %arg13 = %c0 to %c2 step %c1 {
          %21 = arith.muli %arg12, %c64 : index
          %22 = arith.muli %arg13, %c64 : index
          %subview = memref.subview %view[%arg12, %arg13, 0, 0] [1, 1, 64, 64] [1, 1, 1, 1] : memref<2x2x64x64xf16, #gpu.address_space<workgroup>> to memref<64x64xf16, strided<[64, 1], offset: ?>, #gpu.address_space<workgroup>>
          %subview_4 = memref.subview %memref_2[%21, %22] [64, 64] [1, 1] : memref<128x128xf16> to memref<64x64xf16, strided<[128, 1], offset: ?>>
          %block_dim_x = gpu.block_dim x
          %thread_id_y = gpu.thread_id y
          %23 = arith.muli %thread_id_y, %block_dim_x : index
          %24 = arith.addi %thread_id_x, %23 : index
          %block_dim_y = gpu.block_dim y
          %25 = arith.muli %block_dim_x, %block_dim_y : index
          %thread_id_z = gpu.thread_id z
          %26 = arith.muli %thread_id_z, %25 : index
          %27 = arith.addi %24, %26 : index
          %28 = arith.cmpi eq, %27, %c0 : index
          scf.if %28 {
            scf.for %arg14 = %c0 to %c64 step %c1 {
              scf.for %arg15 = %c0 to %c64 step %c1 {
                %29 = memref.load %subview[%arg14, %arg15] : memref<64x64xf16, strided<[64, 1], offset: ?>, #gpu.address_space<workgroup>>
                memref.store %29, %subview_4[%arg14, %arg15] : memref<64x64xf16, strided<[128, 1], offset: ?>>
              }
            }
          }
          gpu.barrier
        }
      }
      gpu.terminator
    }
    %7 = gpu.memcpy async [%5] %alloc_1, %memref_2 : memref<128x128xf16>, memref<128x128xf16>
    gpu.wait [%7]
    %8:2 = scf.for %arg0 = %c0 to %c128 step %c1 iter_args(%arg1 = %c0, %arg2 = %c0) -> (index, index) {
      %9:2 = scf.for %arg3 = %c0 to %c64 step %c1 iter_args(%arg4 = %arg1, %arg5 = %arg2) -> (index, index) {
        %10 = memref.load %alloc_1[%arg0, %arg3] : memref<128x128xf16>
        %11 = memref.load %alloc[%arg0, %arg3] : memref<128x128xf16>
        %12 = arith.cmpf one, %10, %11 : f16
        %13:2 = scf.if %12 -> (index, index) {
          %14 = arith.addi %arg4, %c1 : index
          scf.yield %14, %arg5 : index, index
        } else {
          %14 = arith.addi %arg5, %c1 : index
          scf.yield %arg4, %14 : index, index
        }
        scf.yield %13#0, %13#1 : index, index
      }
      scf.yield %9#0, %9#1 : index, index
    }
    vector.print str "Correct Results :"
    vector.print %8#1 : index
    vector.print str "Incorrect Results :"
    vector.print %8#0 : index
    return
  }
}

"#,
            generic: r#"#map = affine_map<(d0, d1, d2, d3) -> (d0, d2, d1, d3)>
"builtin.module"() ({
  "func.func"() <{function_type = () -> (), sym_name = "main"}> ({
    %0 = "arith.constant"() <{value = 10000000 : index}> : () -> index
    %1 = "arith.constant"() <{value = false}> : () -> i1
    %2 = "arith.constant"() <{value = 32768 : index}> : () -> index
    %3 = "arith.constant"() <{value = 31 : i32}> : () -> i32
    %4 = "arith.constant"() <{value = -1 : i32}> : () -> i32
    %5 = "arith.constant"() <{value = 5 : i32}> : () -> i32
    %6 = "arith.constant"() <{value = 0 : i32}> : () -> i32
    %7 = "arith.constant"() <{value = 0 : index}> : () -> index
    %8 = "arith.constant"() <{value = 8 : index}> : () -> index
    %9 = "arith.constant"() <{value = 64 : index}> : () -> index
    %10 = "arith.constant"() <{value = 2 : index}> : () -> index
    %11 = "arith.constant"() <{value = 32768 : i32}> : () -> i32
    %12 = "arith.constant"() <{value = 128 : index}> : () -> index
    %13 = "arith.constant"() <{value = 1 : index}> : () -> index
    %14 = "llvm.mlir.constant"() <{value = 1 : i64}> : () -> i64
    %15 = "llvm.mlir.constant"() <{value = 128 : i64}> : () -> i64
    %16 = "llvm.mlir.constant"() <{value = 0 : i64}> : () -> i64
    %17 = "arith.constant"() <{value = 0.000000e+00 : f16}> : () -> f16
    %18 = "arith.constant"() <{value = 1.123050e+00 : f16}> : () -> f16
    %19 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<128x128xf16>
    %20 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<128x128xf16>
    "scf.for"(%7, %12, %13) ({
    ^bb0(%arg22: index):
      "scf.for"(%7, %9, %13) ({
      ^bb0(%arg23: index):
        %68 = "arith.index_cast"(%arg22) : (index) -> i32
        %69 = "arith.index_cast"(%arg23) : (index) -> i32
        %70 = "arith.sitofp"(%68) : (i32) -> f16
        %71 = "arith.sitofp"(%69) : (i32) -> f16
        %72 = "arith.addf"(%70, %18) <{fastmath = #arith.fastmath<none>}> : (f16, f16) -> f16
        %73 = "arith.constant"() <{value = 3.119140e+00 : f16}> : () -> f16
        %74 = "arith.mulf"(%72, %73) <{fastmath = #arith.fastmath<none>}> : (f16, f16) -> f16
        %75 = "arith.addf"(%74, %72) <{fastmath = #arith.fastmath<none>}> : (f16, f16) -> f16
        %76 = "arith.constant"() <{value = 1.779790e-01 : f16}> : () -> f16
        %77 = "arith.divf"(%76, %75) <{fastmath = #arith.fastmath<none>}> : (f16, f16) -> f16
        "memref.store"(%77, %19, %arg22, %arg23) : (f16, memref<128x128xf16>, index, index) -> ()
        "memref.store"(%17, %20, %arg22, %arg23) : (f16, memref<128x128xf16>, index, index) -> ()
        "scf.yield"() : () -> ()
      }) : (index, index, index) -> ()
      "scf.yield"() : () -> ()
    }) : (index, index, index) -> ()
    %21 = "gpu.wait"() : () -> !gpu.async.token
    %22:2 = "gpu.alloc"(%21) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (!gpu.async.token) -> (memref<128x128xf16>, !gpu.async.token)
    %23:2 = "gpu.alloc"(%22#1) <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (!gpu.async.token) -> (memref<128x128xf16>, !gpu.async.token)
    %24 = "gpu.memcpy"(%23#1, %22#0, %19) : (!gpu.async.token, memref<128x128xf16>, memref<128x128xf16>) -> !gpu.async.token
    %25 = "gpu.memcpy"(%24, %23#0, %20) : (!gpu.async.token, memref<128x128xf16>, memref<128x128xf16>) -> !gpu.async.token
    %26 = "memref.expand_shape"(%22#0) <{reassociation = [[0, 1], [2, 3]], static_output_shape = array<i64: 2, 64, 2, 64>}> : (memref<128x128xf16>) -> memref<2x64x2x64xf16>
    %27 = "memref.transpose"(%26) <{permutation = #map}> : (memref<2x64x2x64xf16>) -> memref<2x2x64x64xf16, strided<[8192, 64, 128, 1]>>
    %28 = "memref.cast"(%27) : (memref<2x2x64x64xf16, strided<[8192, 64, 128, 1]>>) -> memref<*xf16>
    %29 = "nvgpu.tma.create.descriptor"(%28, %10, %10, %9, %9) : (memref<*xf16>, index, index, index, index) -> !nvgpu.tensormap.descriptor<tensor = memref<2x2x64x64xf16, 3>, swizzle = none, l2promo = none, oob = zero, interleave = none>
    "gpu.launch"(%13, %13, %13, %12, %13, %13, %11) <{operandSegmentSizes = array<i32: 0, 1, 1, 1, 1, 1, 1, 0, 0, 0, 1>}> ({
    ^bb0(%arg6: index, %arg7: index, %arg8: index, %arg9: index, %arg10: index, %arg11: index, %arg12: index, %arg13: index, %arg14: index, %arg15: index, %arg16: index, %arg17: index):
      %39 = "gpu.dynamic_shared_memory"() : () -> memref<?xi8, #gpu.address_space<workgroup>>
      %40 = "memref.view"(%39, %7) : (memref<?xi8, #gpu.address_space<workgroup>>, index) -> memref<2x2x64x64xf16, #gpu.address_space<workgroup>>
      %41 = "nvgpu.mbarrier.create"() : () -> !nvgpu.mbarrier.group<memorySpace = #gpu.address_space<workgroup>>
      %42 = "gpu.thread_id"() <{dimension = #gpu<dim x>}> : () -> index
      %43 = "arith.index_cast"(%42) : (index) -> i32
      %44 = "arith.shrui"(%43, %5) : (i32, i32) -> i32
      %45 = "nvvm.shfl.sync"(%4, %44, %6, %3) <{kind = #nvvm<shfl_kind idx>}> : (i32, i32, i32, i32) -> i32
      %46 = "arith.cmpi"(%45, %6) <{predicate = 0 : i64}> : (i32, i32) -> i1
      %47 = "nvvm.elect.sync"() : () -> i1
      %48 = "arith.andi"(%46, %47) : (i1, i1) -> i1
      "scf.if"(%48) ({
        "nvgpu.mbarrier.init"(%41, %13, %7) : (!nvgpu.mbarrier.group<memorySpace = #gpu.address_space<workgroup>>, index, index) -> ()
        "scf.yield"() : () -> ()
      }, {
      }) : (i1) -> ()
      %49 = "nvvm.shfl.sync"(%4, %44, %6, %3) <{kind = #nvvm<shfl_kind idx>}> : (i32, i32, i32, i32) -> i32
      %50 = "arith.cmpi"(%49, %6) <{predicate = 0 : i64}> : (i32, i32) -> i1
      %51 = "nvvm.elect.sync"() : () -> i1
      %52 = "arith.andi"(%50, %51) : (i1, i1) -> i1
      "scf.if"(%52) ({
        "nvgpu.mbarrier.arrive.expect_tx"(%41, %2, %7) : (!nvgpu.mbarrier.group<memorySpace = #gpu.address_space<workgroup>>, index, index) -> ()
        "nvgpu.tma.async.load"(%40, %41, %29, %7, %7, %7, %7, %7) <{operandSegmentSizes = array<i32: 1, 1, 1, 4, 1, 0, 0>}> : (memref<2x2x64x64xf16, #gpu.address_space<workgroup>>, !nvgpu.mbarrier.group<memorySpace = #gpu.address_space<workgroup>>, !nvgpu.tensormap.descriptor<tensor = memref<2x2x64x64xf16, 3>, swizzle = none, l2promo = none, oob = zero, interleave = none>, index, index, index, index, index) -> ()
        "scf.yield"() : () -> ()
      }, {
      }) : (i1) -> ()
      "nvgpu.mbarrier.try_wait.parity"(%41, %1, %0, %7) : (!nvgpu.mbarrier.group<memorySpace = #gpu.address_space<workgroup>>, i1, index, index) -> ()
      "scf.for"(%7, %10, %13) ({
      ^bb0(%arg18: index):
        "scf.for"(%7, %10, %13) ({
        ^bb0(%arg19: index):
          %53 = "arith.muli"(%arg18, %9) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
          %54 = "arith.muli"(%arg19, %9) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
          %55 = "memref.subview"(%40, %arg18, %arg19) <{operandSegmentSizes = array<i32: 1, 2, 0, 0>, static_offsets = array<i64: -9223372036854775808, -9223372036854775808, 0, 0>, static_sizes = array<i64: 1, 1, 64, 64>, static_strides = array<i64: 1, 1, 1, 1>}> : (memref<2x2x64x64xf16, #gpu.address_space<workgroup>>, index, index) -> memref<64x64xf16, strided<[64, 1], offset: ?>, #gpu.address_space<workgroup>>
          %56 = "memref.subview"(%23#0, %53, %54) <{operandSegmentSizes = array<i32: 1, 2, 0, 0>, static_offsets = array<i64: -9223372036854775808, -9223372036854775808>, static_sizes = array<i64: 64, 64>, static_strides = array<i64: 1, 1>}> : (memref<128x128xf16>, index, index) -> memref<64x64xf16, strided<[128, 1], offset: ?>>
          %57 = "gpu.block_dim"() <{dimension = #gpu<dim x>}> : () -> index
          %58 = "gpu.thread_id"() <{dimension = #gpu<dim y>}> : () -> index
          %59 = "arith.muli"(%58, %57) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
          %60 = "arith.addi"(%42, %59) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
          %61 = "gpu.block_dim"() <{dimension = #gpu<dim y>}> : () -> index
          %62 = "arith.muli"(%57, %61) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
          %63 = "gpu.thread_id"() <{dimension = #gpu<dim z>}> : () -> index
          %64 = "arith.muli"(%63, %62) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
          %65 = "arith.addi"(%60, %64) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
          %66 = "arith.cmpi"(%65, %7) <{predicate = 0 : i64}> : (index, index) -> i1
          "scf.if"(%66) ({
            "scf.for"(%7, %9, %13) ({
            ^bb0(%arg20: index):
              "scf.for"(%7, %9, %13) ({
              ^bb0(%arg21: index):
                %67 = "memref.load"(%55, %arg20, %arg21) : (memref<64x64xf16, strided<[64, 1], offset: ?>, #gpu.address_space<workgroup>>, index, index) -> f16
                "memref.store"(%67, %56, %arg20, %arg21) : (f16, memref<64x64xf16, strided<[128, 1], offset: ?>>, index, index) -> ()
                "scf.yield"() : () -> ()
              }) : (index, index, index) -> ()
              "scf.yield"() : () -> ()
            }) : (index, index, index) -> ()
            "scf.yield"() : () -> ()
          }, {
          }) : (i1) -> ()
          "gpu.barrier"() <{scope = #gpu.barrier_scope<workgroup>}> : () -> ()
          "scf.yield"() : () -> ()
        }) : (index, index, index) -> ()
        "scf.yield"() : () -> ()
      }) : (index, index, index) -> ()
      "gpu.terminator"() : () -> ()
    }) : (index, index, index, index, index, index, i32) -> ()
    %30 = "gpu.memcpy"(%25, %20, %23#0) : (!gpu.async.token, memref<128x128xf16>, memref<128x128xf16>) -> !gpu.async.token
    "gpu.wait"(%30) : (!gpu.async.token) -> ()
    %31:2 = "scf.for"(%7, %12, %13, %7, %7) ({
    ^bb0(%arg0: index, %arg1: index, %arg2: index):
      %32:2 = "scf.for"(%7, %9, %13, %arg1, %arg2) ({
      ^bb0(%arg3: index, %arg4: index, %arg5: index):
        %33 = "memref.load"(%20, %arg0, %arg3) : (memref<128x128xf16>, index, index) -> f16
        %34 = "memref.load"(%19, %arg0, %arg3) : (memref<128x128xf16>, index, index) -> f16
        %35 = "arith.cmpf"(%33, %34) <{fastmath = #arith.fastmath<none>, predicate = 6 : i64}> : (f16, f16) -> i1
        %36:2 = "scf.if"(%35) ({
          %38 = "arith.addi"(%arg4, %13) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
          "scf.yield"(%38, %arg5) : (index, index) -> ()
        }, {
          %37 = "arith.addi"(%arg5, %13) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
          "scf.yield"(%arg4, %37) : (index, index) -> ()
        }) : (i1) -> (index, index)
        "scf.yield"(%36#0, %36#1) : (index, index) -> ()
      }) : (index, index, index, index, index) -> (index, index)
      "scf.yield"(%32#0, %32#1) : (index, index) -> ()
    }) : (index, index, index, index, index) -> (index, index)
    "vector.print"() <{punctuation = #vector.punctuation<newline>, stringLiteral = "Correct Results :"}> : () -> ()
    "vector.print"(%31#1) <{punctuation = #vector.punctuation<newline>}> : (index) -> ()
    "vector.print"() <{punctuation = #vector.punctuation<newline>, stringLiteral = "Incorrect Results :"}> : () -> ()
    "vector.print"(%31#0) <{punctuation = #vector.punctuation<newline>}> : (index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept arith_dialect_cover_6 {
            input: r#"func.func @not_with_maybe_overflow(%arg0 : i32) -> (i32, i32, i32, i32, i32, i32, i64, i1, i1, i1, i1) {
    %ci32_smax = arith.constant 0x7fffffff : i32
    %c1 = arith.constant 1 : i32
    %c4 = arith.constant 4 : i32
    %0 = arith.minui %arg0, %ci32_smax : i32
    %1 = arith.addi %0, %c1 : i32
    %2 = arith.divsi %1, %c4 : i32
    %3 = arith.ceildivsi %1, %c4 : i32
    %4 = arith.floordivsi %1, %c4 : i32
    %5 = arith.remsi %1, %c4 : i32
    %6 = arith.minsi %1, %c4 : i32
    %7 = arith.maxsi %1, %c4 : i32
    %8 = arith.extsi %1 : i32 to i64
    %9 = arith.cmpi sle, %1, %c4 : i32
    %10 = arith.cmpi slt, %1, %c4 : i32
    %11 = arith.cmpi sge, %1, %c4 : i32
    %12 = arith.cmpi sgt, %1, %c4 : i32
    func.return %2, %3, %4, %5, %6, %7, %8, %9, %10, %11, %12 : i32, i32, i32, i32, i32, i32, i64, i1, i1, i1, i1
}

func.func @yes_with_no_overflow(%arg0 : i32) -> (i32, i32, i32, i32, i32, i32, i64, i1, i1, i1, i1) {
    %ci32_almost_smax = arith.constant 0x7ffffffe : i32
    %c1 = arith.constant 1 : i32
    %c4 = arith.constant 4 : i32
    %0 = arith.minui %arg0, %ci32_almost_smax : i32
    %1 = arith.addi %0, %c1 : i32
    %2 = arith.divsi %1, %c4 : i32
    %3 = arith.ceildivsi %1, %c4 : i32
    %4 = arith.floordivsi %1, %c4 : i32
    %5 = arith.remsi %1, %c4 : i32
    %6 = arith.minsi %1, %c4 : i32
    %7 = arith.maxsi %1, %c4 : i32
    %8 = arith.extsi %1 : i32 to i64
    %9 = arith.cmpi sle, %1, %c4 : i32
    %10 = arith.cmpi slt, %1, %c4 : i32
    %11 = arith.cmpi sge, %1, %c4 : i32
    %12 = arith.cmpi sgt, %1, %c4 : i32
    func.return %2, %3, %4, %5, %6, %7, %8, %9, %10, %11, %12 : i32, i32, i32, i32, i32, i32, i64, i1, i1, i1, i1
}

func.func @preserves_structure(%arg0 : memref<8xindex>) {
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %c4 = arith.constant 4 : index
    %c8 = arith.constant 8 : index
    scf.for %arg1 = %c0 to %c8 step %c1 {
        %v = arith.remsi %arg1, %c4 : index
        %w = arith.addi %v, %v : index
        %test = arith.cmpi sle, %w, %c4 : index
        scf.if %test {
            memref.store %w, %arg0[%arg1] : memref<8xindex>
        }
    }
    func.return
}

func.func private @external() -> i8

func.func @dead_code() -> i8 {
  %0 = call @external() : () -> i8
  %1 = arith.floordivsi %0, %0 : i8
  return %1 : i8
}

// Make sure not crash.
func.func @no_integer_or_index(%arg0: vector<1xi32>) -> vector<1xi1> {
  %cst_0 = arith.constant dense<[0]> : vector<1xi32> 
  %cmp = arith.cmpi slt, %cst_0, %arg0 : vector<1xi32>
  return %cmp : vector<1xi1>
}

func.func @gpu_func(%arg0: memref<2x32xf32>, %arg1: memref<2x32xf32>, %arg2: memref<32xf32>, %arg3: f32, %arg4: !gpu.async.token, %arg5: index, %arg6: index) -> memref<2x32xf32> {
  %c1 = arith.constant 1 : index  
  %2 = gpu.launch async [%arg4] blocks(%arg7, %arg8, %arg9) in (%arg13 = %c1, %arg14 = %c1, %arg15 = %c1) threads(%arg10, %arg11, %arg12) in (%arg16 = %c1, %arg17 = %c1, %arg18 = %c1) {
    gpu.terminator
  } 
  return %arg1 : memref<2x32xf32> 
}
"#,
            custom: r#"module {
  func.func @not_with_maybe_overflow(%arg0: i32) -> (i32, i32, i32, i32, i32, i32, i64, i1, i1, i1, i1) {
    %c2147483647_i32 = arith.constant 2147483647 : i32
    %c1_i32 = arith.constant 1 : i32
    %c4_i32 = arith.constant 4 : i32
    %0 = arith.minui %arg0, %c2147483647_i32 : i32
    %1 = arith.addi %0, %c1_i32 : i32
    %2 = arith.divsi %1, %c4_i32 : i32
    %3 = arith.ceildivsi %1, %c4_i32 : i32
    %4 = arith.floordivsi %1, %c4_i32 : i32
    %5 = arith.remsi %1, %c4_i32 : i32
    %6 = arith.minsi %1, %c4_i32 : i32
    %7 = arith.maxsi %1, %c4_i32 : i32
    %8 = arith.extsi %1 : i32 to i64
    %9 = arith.cmpi sle, %1, %c4_i32 : i32
    %10 = arith.cmpi slt, %1, %c4_i32 : i32
    %11 = arith.cmpi sge, %1, %c4_i32 : i32
    %12 = arith.cmpi sgt, %1, %c4_i32 : i32
    return %2, %3, %4, %5, %6, %7, %8, %9, %10, %11, %12 : i32, i32, i32, i32, i32, i32, i64, i1, i1, i1, i1
  }
  func.func @yes_with_no_overflow(%arg0: i32) -> (i32, i32, i32, i32, i32, i32, i64, i1, i1, i1, i1) {
    %c2147483646_i32 = arith.constant 2147483646 : i32
    %c1_i32 = arith.constant 1 : i32
    %c4_i32 = arith.constant 4 : i32
    %0 = arith.minui %arg0, %c2147483646_i32 : i32
    %1 = arith.addi %0, %c1_i32 : i32
    %2 = arith.divsi %1, %c4_i32 : i32
    %3 = arith.ceildivsi %1, %c4_i32 : i32
    %4 = arith.floordivsi %1, %c4_i32 : i32
    %5 = arith.remsi %1, %c4_i32 : i32
    %6 = arith.minsi %1, %c4_i32 : i32
    %7 = arith.maxsi %1, %c4_i32 : i32
    %8 = arith.extsi %1 : i32 to i64
    %9 = arith.cmpi sle, %1, %c4_i32 : i32
    %10 = arith.cmpi slt, %1, %c4_i32 : i32
    %11 = arith.cmpi sge, %1, %c4_i32 : i32
    %12 = arith.cmpi sgt, %1, %c4_i32 : i32
    return %2, %3, %4, %5, %6, %7, %8, %9, %10, %11, %12 : i32, i32, i32, i32, i32, i32, i64, i1, i1, i1, i1
  }
  func.func @preserves_structure(%arg0: memref<8xindex>) {
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %c4 = arith.constant 4 : index
    %c8 = arith.constant 8 : index
    scf.for %arg1 = %c0 to %c8 step %c1 {
      %0 = arith.remsi %arg1, %c4 : index
      %1 = arith.addi %0, %0 : index
      %2 = arith.cmpi sle, %1, %c4 : index
      scf.if %2 {
        memref.store %1, %arg0[%arg1] : memref<8xindex>
      }
    }
    return
  }
  func.func private @external() -> i8
  func.func @dead_code() -> i8 {
    %0 = call @external() : () -> i8
    %1 = arith.floordivsi %0, %0 : i8
    return %1 : i8
  }
  func.func @no_integer_or_index(%arg0: vector<1xi32>) -> vector<1xi1> {
    %cst = arith.constant dense<0> : vector<1xi32>
    %0 = arith.cmpi slt, %cst, %arg0 : vector<1xi32>
    return %0 : vector<1xi1>
  }
  func.func @gpu_func(%arg0: memref<2x32xf32>, %arg1: memref<2x32xf32>, %arg2: memref<32xf32>, %arg3: f32, %arg4: !gpu.async.token, %arg5: index, %arg6: index) -> memref<2x32xf32> {
    %c1 = arith.constant 1 : index
    %0 = gpu.launch async [%arg4] blocks(%arg7, %arg8, %arg9) in (%arg13 = %c1, %arg14 = %c1, %arg15 = %c1) threads(%arg10, %arg11, %arg12) in (%arg16 = %c1, %arg17 = %c1, %arg18 = %c1) {
      gpu.terminator
    }
    return %arg1 : memref<2x32xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32) -> (i32, i32, i32, i32, i32, i32, i64, i1, i1, i1, i1), sym_name = "not_with_maybe_overflow"}> ({
  ^bb0(%arg23: i32):
    %29 = "arith.constant"() <{value = 2147483647 : i32}> : () -> i32
    %30 = "arith.constant"() <{value = 1 : i32}> : () -> i32
    %31 = "arith.constant"() <{value = 4 : i32}> : () -> i32
    %32 = "arith.minui"(%arg23, %29) : (i32, i32) -> i32
    %33 = "arith.addi"(%32, %30) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
    %34 = "arith.divsi"(%33, %31) : (i32, i32) -> i32
    %35 = "arith.ceildivsi"(%33, %31) : (i32, i32) -> i32
    %36 = "arith.floordivsi"(%33, %31) : (i32, i32) -> i32
    %37 = "arith.remsi"(%33, %31) : (i32, i32) -> i32
    %38 = "arith.minsi"(%33, %31) : (i32, i32) -> i32
    %39 = "arith.maxsi"(%33, %31) : (i32, i32) -> i32
    %40 = "arith.extsi"(%33) : (i32) -> i64
    %41 = "arith.cmpi"(%33, %31) <{predicate = 3 : i64}> : (i32, i32) -> i1
    %42 = "arith.cmpi"(%33, %31) <{predicate = 2 : i64}> : (i32, i32) -> i1
    %43 = "arith.cmpi"(%33, %31) <{predicate = 5 : i64}> : (i32, i32) -> i1
    %44 = "arith.cmpi"(%33, %31) <{predicate = 4 : i64}> : (i32, i32) -> i1
    "func.return"(%34, %35, %36, %37, %38, %39, %40, %41, %42, %43, %44) : (i32, i32, i32, i32, i32, i32, i64, i1, i1, i1, i1) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32) -> (i32, i32, i32, i32, i32, i32, i64, i1, i1, i1, i1), sym_name = "yes_with_no_overflow"}> ({
  ^bb0(%arg22: i32):
    %13 = "arith.constant"() <{value = 2147483646 : i32}> : () -> i32
    %14 = "arith.constant"() <{value = 1 : i32}> : () -> i32
    %15 = "arith.constant"() <{value = 4 : i32}> : () -> i32
    %16 = "arith.minui"(%arg22, %13) : (i32, i32) -> i32
    %17 = "arith.addi"(%16, %14) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
    %18 = "arith.divsi"(%17, %15) : (i32, i32) -> i32
    %19 = "arith.ceildivsi"(%17, %15) : (i32, i32) -> i32
    %20 = "arith.floordivsi"(%17, %15) : (i32, i32) -> i32
    %21 = "arith.remsi"(%17, %15) : (i32, i32) -> i32
    %22 = "arith.minsi"(%17, %15) : (i32, i32) -> i32
    %23 = "arith.maxsi"(%17, %15) : (i32, i32) -> i32
    %24 = "arith.extsi"(%17) : (i32) -> i64
    %25 = "arith.cmpi"(%17, %15) <{predicate = 3 : i64}> : (i32, i32) -> i1
    %26 = "arith.cmpi"(%17, %15) <{predicate = 2 : i64}> : (i32, i32) -> i1
    %27 = "arith.cmpi"(%17, %15) <{predicate = 5 : i64}> : (i32, i32) -> i1
    %28 = "arith.cmpi"(%17, %15) <{predicate = 4 : i64}> : (i32, i32) -> i1
    "func.return"(%18, %19, %20, %21, %22, %23, %24, %25, %26, %27, %28) : (i32, i32, i32, i32, i32, i32, i64, i1, i1, i1, i1) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<8xindex>) -> (), sym_name = "preserves_structure"}> ({
  ^bb0(%arg20: memref<8xindex>):
    %6 = "arith.constant"() <{value = 0 : index}> : () -> index
    %7 = "arith.constant"() <{value = 1 : index}> : () -> index
    %8 = "arith.constant"() <{value = 4 : index}> : () -> index
    %9 = "arith.constant"() <{value = 8 : index}> : () -> index
    "scf.for"(%6, %9, %7) ({
    ^bb0(%arg21: index):
      %10 = "arith.remsi"(%arg21, %8) : (index, index) -> index
      %11 = "arith.addi"(%10, %10) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
      %12 = "arith.cmpi"(%11, %8) <{predicate = 3 : i64}> : (index, index) -> i1
      "scf.if"(%12) ({
        "memref.store"(%11, %arg20, %arg21) : (index, memref<8xindex>, index) -> ()
        "scf.yield"() : () -> ()
      }, {
      }) : (i1) -> ()
      "scf.yield"() : () -> ()
    }) : (index, index, index) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> i8, sym_name = "external", sym_visibility = "private"}> ({
  }) : () -> ()
  "func.func"() <{function_type = () -> i8, sym_name = "dead_code"}> ({
    %4 = "func.call"() <{callee = @external}> : () -> i8
    %5 = "arith.floordivsi"(%4, %4) : (i8, i8) -> i8
    "func.return"(%5) : (i8) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<1xi32>) -> vector<1xi1>, sym_name = "no_integer_or_index"}> ({
  ^bb0(%arg19: vector<1xi32>):
    %2 = "arith.constant"() <{value = dense<0> : vector<1xi32>}> : () -> vector<1xi32>
    %3 = "arith.cmpi"(%2, %arg19) <{predicate = 2 : i64}> : (vector<1xi32>, vector<1xi32>) -> vector<1xi1>
    "func.return"(%3) : (vector<1xi1>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (memref<2x32xf32>, memref<2x32xf32>, memref<32xf32>, f32, !gpu.async.token, index, index) -> memref<2x32xf32>, sym_name = "gpu_func"}> ({
  ^bb0(%arg0: memref<2x32xf32>, %arg1: memref<2x32xf32>, %arg2: memref<32xf32>, %arg3: f32, %arg4: !gpu.async.token, %arg5: index, %arg6: index):
    %0 = "arith.constant"() <{value = 1 : index}> : () -> index
    %1 = "gpu.launch"(%arg4, %0, %0, %0, %0, %0, %0) <{operandSegmentSizes = array<i32: 1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0>}> ({
    ^bb0(%arg7: index, %arg8: index, %arg9: index, %arg10: index, %arg11: index, %arg12: index, %arg13: index, %arg14: index, %arg15: index, %arg16: index, %arg17: index, %arg18: index):
      "gpu.terminator"() : () -> ()
    }) : (!gpu.async.token, index, index, index, index, index, index) -> !gpu.async.token
    "func.return"(%arg1) : (memref<2x32xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept arith_dialect_cover_7 {
            input: r#"//===----------------------------------------------------------------------===//
// arithmetic ops
//===----------------------------------------------------------------------===//

func.func @int32_scalar(%lhs: i32, %rhs: i32) {
  %0 = arith.addi %lhs, %rhs: i32
  %1 = arith.subi %lhs, %rhs: i32
  %2 = arith.muli %lhs, %rhs: i32
  %3 = arith.divsi %lhs, %rhs: i32
  %4 = arith.divui %lhs, %rhs: i32
  %5 = arith.remui %lhs, %rhs: i32
  return
}

func.func @int32_scalar_srem(%lhs: i32, %rhs: i32) {
  %0 = arith.remsi %lhs, %rhs: i32
  return
}

func.func @scalar_ceildivui(%lhs: i32, %rhs: i32) -> i32 {
  %0 = arith.ceildivui %lhs, %rhs : i32
  return %0 : i32
}

func.func @scalar_ceildivsi(%lhs: i32, %rhs: i32) -> i32 {
  %0 = arith.ceildivsi %lhs, %rhs : i32
  return %0 : i32
}

func.func @scalar_floordivsi(%lhs: i32, %rhs: i32) -> i32 {
  %0 = arith.floordivsi %lhs, %rhs : i32
  return %0 : i32
}

func.func @vector_ceildivsi(%lhs: vector<4xi32>, %rhs: vector<4xi32>) -> vector<4xi32> {
  %0 = arith.ceildivsi %lhs, %rhs : vector<4xi32>
  return %0 : vector<4xi32>
}
"#,
            custom: r#"module {
  func.func @int32_scalar(%arg0: i32, %arg1: i32) {
    %0 = arith.addi %arg0, %arg1 : i32
    %1 = arith.subi %arg0, %arg1 : i32
    %2 = arith.muli %arg0, %arg1 : i32
    %3 = arith.divsi %arg0, %arg1 : i32
    %4 = arith.divui %arg0, %arg1 : i32
    %5 = arith.remui %arg0, %arg1 : i32
    return
  }
  func.func @int32_scalar_srem(%arg0: i32, %arg1: i32) {
    %0 = arith.remsi %arg0, %arg1 : i32
    return
  }
  func.func @scalar_ceildivui(%arg0: i32, %arg1: i32) -> i32 {
    %0 = arith.ceildivui %arg0, %arg1 : i32
    return %0 : i32
  }
  func.func @scalar_ceildivsi(%arg0: i32, %arg1: i32) -> i32 {
    %0 = arith.ceildivsi %arg0, %arg1 : i32
    return %0 : i32
  }
  func.func @scalar_floordivsi(%arg0: i32, %arg1: i32) -> i32 {
    %0 = arith.floordivsi %arg0, %arg1 : i32
    return %0 : i32
  }
  func.func @vector_ceildivsi(%arg0: vector<4xi32>, %arg1: vector<4xi32>) -> vector<4xi32> {
    %0 = arith.ceildivsi %arg0, %arg1 : vector<4xi32>
    return %0 : vector<4xi32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (i32, i32) -> (), sym_name = "int32_scalar"}> ({
  ^bb0(%arg10: i32, %arg11: i32):
    %5 = "arith.addi"(%arg10, %arg11) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
    %6 = "arith.subi"(%arg10, %arg11) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
    %7 = "arith.muli"(%arg10, %arg11) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
    %8 = "arith.divsi"(%arg10, %arg11) : (i32, i32) -> i32
    %9 = "arith.divui"(%arg10, %arg11) : (i32, i32) -> i32
    %10 = "arith.remui"(%arg10, %arg11) : (i32, i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32) -> (), sym_name = "int32_scalar_srem"}> ({
  ^bb0(%arg8: i32, %arg9: i32):
    %4 = "arith.remsi"(%arg8, %arg9) : (i32, i32) -> i32
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32) -> i32, sym_name = "scalar_ceildivui"}> ({
  ^bb0(%arg6: i32, %arg7: i32):
    %3 = "arith.ceildivui"(%arg6, %arg7) : (i32, i32) -> i32
    "func.return"(%3) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32) -> i32, sym_name = "scalar_ceildivsi"}> ({
  ^bb0(%arg4: i32, %arg5: i32):
    %2 = "arith.ceildivsi"(%arg4, %arg5) : (i32, i32) -> i32
    "func.return"(%2) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32, i32) -> i32, sym_name = "scalar_floordivsi"}> ({
  ^bb0(%arg2: i32, %arg3: i32):
    %1 = "arith.floordivsi"(%arg2, %arg3) : (i32, i32) -> i32
    "func.return"(%1) : (i32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4xi32>, vector<4xi32>) -> vector<4xi32>, sym_name = "vector_ceildivsi"}> ({
  ^bb0(%arg0: vector<4xi32>, %arg1: vector<4xi32>):
    %0 = "arith.ceildivsi"(%arg0, %arg1) : (vector<4xi32>, vector<4xi32>) -> vector<4xi32>
    "func.return"(%0) : (vector<4xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept arith_dialect_cover_8 {
            input: r#"// TODO: Run only on Linux until we figure out how to build
// mlir_apfloat_wrappers in a platform-independent way.

// Case 1: All floating-point arithmetics is lowered through APFloat.

// Case 2: Only unsupported arithmetics (f8E4M3FN) is lowered through APFloat.
//         Arithmetics on f32 is lowered directly to LLVM.

// Put rhs into separate function so that it won't be constant-folded.
func.func @foo() -> (f8E4M3FN, f32) {
  %cst1 = arith.constant 2.2 : f8E4M3FN
  %cst2 = arith.constant 2.2 : f32
  return %cst1, %cst2 : f8E4M3FN, f32
}

// Put the denormal in a separate function so that the flush_denormals folder
// does not collapse it before we reach the runtime.
// 2^-9 = 0.001953125 is the smallest positive f8E4M3FN denormal.
func.func @denormal_f8() -> f8E4M3FN {
  %cst = arith.constant 0.001953125 : f8E4M3FN
  return %cst : f8E4M3FN
}

func.func @entry() {
  %a1 = arith.constant 1.4 : f8E4M3FN
  %a2 = arith.constant 1.4 : f32
  %b1, %b2 = func.call @foo() : () -> (f8E4M3FN, f32)

  vector.print %b2 : f32

  %c1 = arith.addf %a1, %b1 : f8E4M3FN  // not supported by LLVM
  vector.print %c1 : f8E4M3FN

  %c2 = arith.addf %a2, %b2 : f32       // supported by LLVM
  vector.print %c2 : f32

  %cvt = arith.truncf %b2 : f32 to f8E4M3FN
  vector.print %cvt : f8E4M3FN

  %negated = arith.negf %cvt : f8E4M3FN
  vector.print %negated : f8E4M3FN

  %min = arith.minimumf %cvt, %negated : f8E4M3FN
  vector.print %min : f8E4M3FN

  %cmp1 = arith.cmpf "olt", %cvt, %c1 : f8E4M3FN
  vector.print %cmp1 : i1

  // Bit pattern: 01, interpreted as signed integer: 1
  %cvt_int_signed = arith.fptosi %cvt : f8E4M3FN to i2
  vector.print %cvt_int_signed : i2

  // Bit pattern: 10, interpreted as signed integer: -2
  %cvt_int_unsigned = arith.fptoui %cvt : f8E4M3FN to i2
  vector.print %cvt_int_unsigned : i2

  // Bit pattern: 1...11110111, interpreted as signed: -9
  // Closest f4E2M1FN value: -6.0
  %c9 = arith.constant -9 : i16
  %cvt_from_signed_int = arith.sitofp %c9 : i16 to f4E2M1FN
  vector.print %cvt_from_signed_int : f4E2M1FN

  // Bit pattern: 1...11110111, interpreted as unsigned: 65527
  // Closest f4E2M1FN value: 6.0
  %cvt_from_unsigned_int = arith.uitofp %c9 : i16 to f4E2M1FN
  vector.print %cvt_from_unsigned_int : f4E2M1FN

  // flush_denormals on an f8E4M3FN denormal: returns +0.0.
  %denormal = func.call @denormal_f8() : () -> f8E4M3FN
  %flushed_denormal = arith.flush_denormals %denormal : f8E4M3FN
  vector.print %flushed_denormal : f8E4M3FN

  // flush_denormals on a normal f8E4M3FN value (%cvt == 2.25): passes through.
  %flushed_normal = arith.flush_denormals %cvt : f8E4M3FN
  vector.print %flushed_normal : f8E4M3FN

  return
}
"#,
            custom: r#"module {
  func.func @foo() -> (f8E4M3FN, f32) {
    %cst = arith.constant 2.250000e+00 : f8E4M3FN
    %cst_0 = arith.constant 2.200000e+00 : f32
    return %cst, %cst_0 : f8E4M3FN, f32
  }
  func.func @denormal_f8() -> f8E4M3FN {
    %cst = arith.constant 1.953130e-03 : f8E4M3FN
    return %cst : f8E4M3FN
  }
  func.func @entry() {
    %cst = arith.constant 1.375000e+00 : f8E4M3FN
    %cst_0 = arith.constant 1.400000e+00 : f32
    %0:2 = call @foo() : () -> (f8E4M3FN, f32)
    vector.print %0#1 : f32
    %1 = arith.addf %cst, %0#0 : f8E4M3FN
    vector.print %1 : f8E4M3FN
    %2 = arith.addf %cst_0, %0#1 : f32
    vector.print %2 : f32
    %3 = arith.truncf %0#1 : f32 to f8E4M3FN
    vector.print %3 : f8E4M3FN
    %4 = arith.negf %3 : f8E4M3FN
    vector.print %4 : f8E4M3FN
    %5 = arith.minimumf %3, %4 : f8E4M3FN
    vector.print %5 : f8E4M3FN
    %6 = arith.cmpf olt, %3, %1 : f8E4M3FN
    vector.print %6 : i1
    %7 = arith.fptosi %3 : f8E4M3FN to i2
    vector.print %7 : i2
    %8 = arith.fptoui %3 : f8E4M3FN to i2
    vector.print %8 : i2
    %c-9_i16 = arith.constant -9 : i16
    %9 = arith.sitofp %c-9_i16 : i16 to f4E2M1FN
    vector.print %9 : f4E2M1FN
    %10 = arith.uitofp %c-9_i16 : i16 to f4E2M1FN
    vector.print %10 : f4E2M1FN
    %11 = call @denormal_f8() : () -> f8E4M3FN
    %12 = arith.flush_denormals %11 : f8E4M3FN
    vector.print %12 : f8E4M3FN
    %13 = arith.flush_denormals %3 : f8E4M3FN
    vector.print %13 : f8E4M3FN
    return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = () -> (f8E4M3FN, f32), sym_name = "foo"}> ({
    %18 = "arith.constant"() <{value = 2.250000e+00 : f8E4M3FN}> : () -> f8E4M3FN
    %19 = "arith.constant"() <{value = 2.200000e+00 : f32}> : () -> f32
    "func.return"(%18, %19) : (f8E4M3FN, f32) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> f8E4M3FN, sym_name = "denormal_f8"}> ({
    %17 = "arith.constant"() <{value = 1.953130e-03 : f8E4M3FN}> : () -> f8E4M3FN
    "func.return"(%17) : (f8E4M3FN) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "entry"}> ({
    %0 = "arith.constant"() <{value = 1.375000e+00 : f8E4M3FN}> : () -> f8E4M3FN
    %1 = "arith.constant"() <{value = 1.400000e+00 : f32}> : () -> f32
    %2:2 = "func.call"() <{callee = @foo}> : () -> (f8E4M3FN, f32)
    "vector.print"(%2#1) <{punctuation = #vector.punctuation<newline>}> : (f32) -> ()
    %3 = "arith.addf"(%0, %2#0) <{fastmath = #arith.fastmath<none>}> : (f8E4M3FN, f8E4M3FN) -> f8E4M3FN
    "vector.print"(%3) <{punctuation = #vector.punctuation<newline>}> : (f8E4M3FN) -> ()
    %4 = "arith.addf"(%1, %2#1) <{fastmath = #arith.fastmath<none>}> : (f32, f32) -> f32
    "vector.print"(%4) <{punctuation = #vector.punctuation<newline>}> : (f32) -> ()
    %5 = "arith.truncf"(%2#1) : (f32) -> f8E4M3FN
    "vector.print"(%5) <{punctuation = #vector.punctuation<newline>}> : (f8E4M3FN) -> ()
    %6 = "arith.negf"(%5) <{fastmath = #arith.fastmath<none>}> : (f8E4M3FN) -> f8E4M3FN
    "vector.print"(%6) <{punctuation = #vector.punctuation<newline>}> : (f8E4M3FN) -> ()
    %7 = "arith.minimumf"(%5, %6) <{fastmath = #arith.fastmath<none>}> : (f8E4M3FN, f8E4M3FN) -> f8E4M3FN
    "vector.print"(%7) <{punctuation = #vector.punctuation<newline>}> : (f8E4M3FN) -> ()
    %8 = "arith.cmpf"(%5, %3) <{fastmath = #arith.fastmath<none>, predicate = 4 : i64}> : (f8E4M3FN, f8E4M3FN) -> i1
    "vector.print"(%8) <{punctuation = #vector.punctuation<newline>}> : (i1) -> ()
    %9 = "arith.fptosi"(%5) : (f8E4M3FN) -> i2
    "vector.print"(%9) <{punctuation = #vector.punctuation<newline>}> : (i2) -> ()
    %10 = "arith.fptoui"(%5) : (f8E4M3FN) -> i2
    "vector.print"(%10) <{punctuation = #vector.punctuation<newline>}> : (i2) -> ()
    %11 = "arith.constant"() <{value = -9 : i16}> : () -> i16
    %12 = "arith.sitofp"(%11) : (i16) -> f4E2M1FN
    "vector.print"(%12) <{punctuation = #vector.punctuation<newline>}> : (f4E2M1FN) -> ()
    %13 = "arith.uitofp"(%11) : (i16) -> f4E2M1FN
    "vector.print"(%13) <{punctuation = #vector.punctuation<newline>}> : (f4E2M1FN) -> ()
    %14 = "func.call"() <{callee = @denormal_f8}> : () -> f8E4M3FN
    %15 = "arith.flush_denormals"(%14) <{fastmath = #arith.fastmath<none>}> : (f8E4M3FN) -> f8E4M3FN
    "vector.print"(%15) <{punctuation = #vector.punctuation<newline>}> : (f8E4M3FN) -> ()
    %16 = "arith.flush_denormals"(%5) <{fastmath = #arith.fastmath<none>}> : (f8E4M3FN) -> f8E4M3FN
    "vector.print"(%16) <{punctuation = #vector.punctuation<newline>}> : (f8E4M3FN) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept arith_dialect_cover_9 {
            input: r#"func.func @vec_bin(%arg0: vector<2x2x2xf32>) -> vector<2x2x2xf32> {

  // This block appears 2x2 times

  // We check the proper indexing of extract/insert in the remaining 3 positions.
  %0 = arith.addf %arg0, %arg0 : vector<2x2x2xf32>
  return %0 : vector<2x2x2xf32>
}

func.func @sexti_vector(%arg0 : vector<1x2x3xi32>, %arg1 : vector<1x2x3xi64>) {
  %0 = arith.extsi %arg0: vector<1x2x3xi32> to vector<1x2x3xi64>
  return
}

func.func @zexti_vector(%arg0 : vector<1x2x3xi32>, %arg1 : vector<1x2x3xi64>) {
  %0 = arith.extui %arg0: vector<1x2x3xi32> to vector<1x2x3xi64>
  return
}

func.func @sitofp_vector(%arg0 : vector<1x2x3xi32>) -> vector<1x2x3xf32> {
  %0 = arith.sitofp %arg0: vector<1x2x3xi32> to vector<1x2x3xf32>
  return %0 : vector<1x2x3xf32>
}

func.func @uitofp_vector(%arg0 : vector<1x2x3xi32>) -> vector<1x2x3xf32> {
  %0 = arith.uitofp %arg0: vector<1x2x3xi32> to vector<1x2x3xf32>
  return %0 : vector<1x2x3xf32>
}

func.func @fptosi_vector(%arg0 : vector<1x2x3xf32>) -> vector<1x2x3xi32> {
  %0 = arith.fptosi %arg0: vector<1x2x3xf32> to vector<1x2x3xi32>
  return %0 : vector<1x2x3xi32>
}

func.func @fptoui_vector(%arg0 : vector<1x2x3xf32>) -> vector<1x2x3xi32> {
  %0 = arith.fptoui %arg0: vector<1x2x3xf32> to vector<1x2x3xi32>
  return %0 : vector<1x2x3xi32>
}

func.func @fpext_vector(%arg0 : vector<1x2x3xf16>) -> vector<1x2x3xf64> {
  %0 = arith.extf %arg0: vector<1x2x3xf16> to vector<1x2x3xf64>
  return %0 : vector<1x2x3xf64>
}

func.func @fptrunc_vector(%arg0 : vector<1x2x3xf64>) -> vector<1x2x3xf16> {
  %0 = arith.truncf %arg0: vector<1x2x3xf64> to vector<1x2x3xf16>
  return %0 : vector<1x2x3xf16>
}

func.func @convertf_vector(%arg0 : vector<1x2x3xf16>) -> vector<1x2x3xbf16> {
  %0 = arith.convertf %arg0: vector<1x2x3xf16> to vector<1x2x3xbf16>
  return %0 : vector<1x2x3xbf16>
}

func.func @trunci_vector(%arg0 : vector<1x2x3xi64>) -> vector<1x2x3xi16> {
  %0 = arith.trunci %arg0: vector<1x2x3xi64> to vector<1x2x3xi16>
  return %0 : vector<1x2x3xi16>
}

func.func @shl_vector(%arg0 : vector<1x2x3xi64>) -> vector<1x2x3xi64> {
  %c1 = arith.constant dense<1> : vector<1x2x3xi64>
  %0 = arith.shli %arg0, %c1 : vector<1x2x3xi64>
  return %0 : vector<1x2x3xi64>
}

func.func @shrs_vector(%arg0 : vector<1x2x3xi64>) -> vector<1x2x3xi64> {
  %c1 = arith.constant dense<1> : vector<1x2x3xi64>
  %0 = arith.shrsi %arg0, %c1 : vector<1x2x3xi64>
  return %0 : vector<1x2x3xi64>
}

func.func @shru_vector(%arg0 : vector<1x2x3xi64>) -> vector<1x2x3xi64> {
  %c1 = arith.constant dense<1> : vector<1x2x3xi64>
  %0 = arith.shrui %arg0, %c1 : vector<1x2x3xi64>
  return %0 : vector<1x2x3xi64>
}
"#,
            custom: r#"module {
  func.func @vec_bin(%arg0: vector<2x2x2xf32>) -> vector<2x2x2xf32> {
    %0 = arith.addf %arg0, %arg0 : vector<2x2x2xf32>
    return %0 : vector<2x2x2xf32>
  }
  func.func @sexti_vector(%arg0: vector<1x2x3xi32>, %arg1: vector<1x2x3xi64>) {
    %0 = arith.extsi %arg0 : vector<1x2x3xi32> to vector<1x2x3xi64>
    return
  }
  func.func @zexti_vector(%arg0: vector<1x2x3xi32>, %arg1: vector<1x2x3xi64>) {
    %0 = arith.extui %arg0 : vector<1x2x3xi32> to vector<1x2x3xi64>
    return
  }
  func.func @sitofp_vector(%arg0: vector<1x2x3xi32>) -> vector<1x2x3xf32> {
    %0 = arith.sitofp %arg0 : vector<1x2x3xi32> to vector<1x2x3xf32>
    return %0 : vector<1x2x3xf32>
  }
  func.func @uitofp_vector(%arg0: vector<1x2x3xi32>) -> vector<1x2x3xf32> {
    %0 = arith.uitofp %arg0 : vector<1x2x3xi32> to vector<1x2x3xf32>
    return %0 : vector<1x2x3xf32>
  }
  func.func @fptosi_vector(%arg0: vector<1x2x3xf32>) -> vector<1x2x3xi32> {
    %0 = arith.fptosi %arg0 : vector<1x2x3xf32> to vector<1x2x3xi32>
    return %0 : vector<1x2x3xi32>
  }
  func.func @fptoui_vector(%arg0: vector<1x2x3xf32>) -> vector<1x2x3xi32> {
    %0 = arith.fptoui %arg0 : vector<1x2x3xf32> to vector<1x2x3xi32>
    return %0 : vector<1x2x3xi32>
  }
  func.func @fpext_vector(%arg0: vector<1x2x3xf16>) -> vector<1x2x3xf64> {
    %0 = arith.extf %arg0 : vector<1x2x3xf16> to vector<1x2x3xf64>
    return %0 : vector<1x2x3xf64>
  }
  func.func @fptrunc_vector(%arg0: vector<1x2x3xf64>) -> vector<1x2x3xf16> {
    %0 = arith.truncf %arg0 : vector<1x2x3xf64> to vector<1x2x3xf16>
    return %0 : vector<1x2x3xf16>
  }
  func.func @convertf_vector(%arg0: vector<1x2x3xf16>) -> vector<1x2x3xbf16> {
    %0 = arith.convertf %arg0 : vector<1x2x3xf16> to vector<1x2x3xbf16>
    return %0 : vector<1x2x3xbf16>
  }
  func.func @trunci_vector(%arg0: vector<1x2x3xi64>) -> vector<1x2x3xi16> {
    %0 = arith.trunci %arg0 : vector<1x2x3xi64> to vector<1x2x3xi16>
    return %0 : vector<1x2x3xi16>
  }
  func.func @shl_vector(%arg0: vector<1x2x3xi64>) -> vector<1x2x3xi64> {
    %cst = arith.constant dense<1> : vector<1x2x3xi64>
    %0 = arith.shli %arg0, %cst : vector<1x2x3xi64>
    return %0 : vector<1x2x3xi64>
  }
  func.func @shrs_vector(%arg0: vector<1x2x3xi64>) -> vector<1x2x3xi64> {
    %cst = arith.constant dense<1> : vector<1x2x3xi64>
    %0 = arith.shrsi %arg0, %cst : vector<1x2x3xi64>
    return %0 : vector<1x2x3xi64>
  }
  func.func @shru_vector(%arg0: vector<1x2x3xi64>) -> vector<1x2x3xi64> {
    %cst = arith.constant dense<1> : vector<1x2x3xi64>
    %0 = arith.shrui %arg0, %cst : vector<1x2x3xi64>
    return %0 : vector<1x2x3xi64>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<2x2x2xf32>) -> vector<2x2x2xf32>, sym_name = "vec_bin"}> ({
  ^bb0(%arg15: vector<2x2x2xf32>):
    %16 = "arith.addf"(%arg15, %arg15) <{fastmath = #arith.fastmath<none>}> : (vector<2x2x2xf32>, vector<2x2x2xf32>) -> vector<2x2x2xf32>
    "func.return"(%16) : (vector<2x2x2xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<1x2x3xi32>, vector<1x2x3xi64>) -> (), sym_name = "sexti_vector"}> ({
  ^bb0(%arg13: vector<1x2x3xi32>, %arg14: vector<1x2x3xi64>):
    %15 = "arith.extsi"(%arg13) : (vector<1x2x3xi32>) -> vector<1x2x3xi64>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<1x2x3xi32>, vector<1x2x3xi64>) -> (), sym_name = "zexti_vector"}> ({
  ^bb0(%arg11: vector<1x2x3xi32>, %arg12: vector<1x2x3xi64>):
    %14 = "arith.extui"(%arg11) : (vector<1x2x3xi32>) -> vector<1x2x3xi64>
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<1x2x3xi32>) -> vector<1x2x3xf32>, sym_name = "sitofp_vector"}> ({
  ^bb0(%arg10: vector<1x2x3xi32>):
    %13 = "arith.sitofp"(%arg10) : (vector<1x2x3xi32>) -> vector<1x2x3xf32>
    "func.return"(%13) : (vector<1x2x3xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<1x2x3xi32>) -> vector<1x2x3xf32>, sym_name = "uitofp_vector"}> ({
  ^bb0(%arg9: vector<1x2x3xi32>):
    %12 = "arith.uitofp"(%arg9) : (vector<1x2x3xi32>) -> vector<1x2x3xf32>
    "func.return"(%12) : (vector<1x2x3xf32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<1x2x3xf32>) -> vector<1x2x3xi32>, sym_name = "fptosi_vector"}> ({
  ^bb0(%arg8: vector<1x2x3xf32>):
    %11 = "arith.fptosi"(%arg8) : (vector<1x2x3xf32>) -> vector<1x2x3xi32>
    "func.return"(%11) : (vector<1x2x3xi32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<1x2x3xf32>) -> vector<1x2x3xi32>, sym_name = "fptoui_vector"}> ({
  ^bb0(%arg7: vector<1x2x3xf32>):
    %10 = "arith.fptoui"(%arg7) : (vector<1x2x3xf32>) -> vector<1x2x3xi32>
    "func.return"(%10) : (vector<1x2x3xi32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<1x2x3xf16>) -> vector<1x2x3xf64>, sym_name = "fpext_vector"}> ({
  ^bb0(%arg6: vector<1x2x3xf16>):
    %9 = "arith.extf"(%arg6) : (vector<1x2x3xf16>) -> vector<1x2x3xf64>
    "func.return"(%9) : (vector<1x2x3xf64>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<1x2x3xf64>) -> vector<1x2x3xf16>, sym_name = "fptrunc_vector"}> ({
  ^bb0(%arg5: vector<1x2x3xf64>):
    %8 = "arith.truncf"(%arg5) : (vector<1x2x3xf64>) -> vector<1x2x3xf16>
    "func.return"(%8) : (vector<1x2x3xf16>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<1x2x3xf16>) -> vector<1x2x3xbf16>, sym_name = "convertf_vector"}> ({
  ^bb0(%arg4: vector<1x2x3xf16>):
    %7 = "arith.convertf"(%arg4) : (vector<1x2x3xf16>) -> vector<1x2x3xbf16>
    "func.return"(%7) : (vector<1x2x3xbf16>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<1x2x3xi64>) -> vector<1x2x3xi16>, sym_name = "trunci_vector"}> ({
  ^bb0(%arg3: vector<1x2x3xi64>):
    %6 = "arith.trunci"(%arg3) <{overflowFlags = #arith.overflow<none>}> : (vector<1x2x3xi64>) -> vector<1x2x3xi16>
    "func.return"(%6) : (vector<1x2x3xi16>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<1x2x3xi64>) -> vector<1x2x3xi64>, sym_name = "shl_vector"}> ({
  ^bb0(%arg2: vector<1x2x3xi64>):
    %4 = "arith.constant"() <{value = dense<1> : vector<1x2x3xi64>}> : () -> vector<1x2x3xi64>
    %5 = "arith.shli"(%arg2, %4) <{overflowFlags = #arith.overflow<none>}> : (vector<1x2x3xi64>, vector<1x2x3xi64>) -> vector<1x2x3xi64>
    "func.return"(%5) : (vector<1x2x3xi64>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<1x2x3xi64>) -> vector<1x2x3xi64>, sym_name = "shrs_vector"}> ({
  ^bb0(%arg1: vector<1x2x3xi64>):
    %2 = "arith.constant"() <{value = dense<1> : vector<1x2x3xi64>}> : () -> vector<1x2x3xi64>
    %3 = "arith.shrsi"(%arg1, %2) : (vector<1x2x3xi64>, vector<1x2x3xi64>) -> vector<1x2x3xi64>
    "func.return"(%3) : (vector<1x2x3xi64>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<1x2x3xi64>) -> vector<1x2x3xi64>, sym_name = "shru_vector"}> ({
  ^bb0(%arg0: vector<1x2x3xi64>):
    %0 = "arith.constant"() <{value = dense<1> : vector<1x2x3xi64>}> : () -> vector<1x2x3xi64>
    %1 = "arith.shrui"(%arg0, %0) : (vector<1x2x3xi64>, vector<1x2x3xi64>) -> vector<1x2x3xi64>
    "func.return"(%1) : (vector<1x2x3xi64>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept arith_dialect_cover_10 {
            input: r#"func.func @scaling_truncf_f32_to_f4E2M1FN(%arg0 : f32, %arg1: f8E8M0FNU) -> f4E2M1FN {
    %0 = arith.scaling_truncf %arg0, %arg1 : f32, f8E8M0FNU to f4E2M1FN
    return %0 : f4E2M1FN
}

// SCHECK-LABEL: @scaling_truncf_f32_to_f4E2M1FN
// SCHECK: %[[SCALEF32:.+]] = arith.extf %arg1 : f8E8M0FNU to f32
// SCHECK: %[[DIVF:.+]] = arith.divf %arg0, %[[SCALEF32]] : f32
// SCHECK: %[[RESULT:.+]] = arith.truncf %[[DIVF]] : f32 to f4E2M1FN
// SCHECK: return %[[RESULT]]

func.func @scaling_extf_to_f32_using_f16_scales(%arg0: f4E2M1FN, %arg1 : f16) -> f32 {
    %0 = arith.scaling_extf %arg0, %arg1 : f4E2M1FN, f16 to f32
    return %0 : f32 
}

// SCHECK-LABEL: @scaling_extf_to_f32_using_f16_scales
// SCHECK: %[[TRUNCF_SCALE:.+]] = arith.truncf %arg1 : f16 to f8E8M0FNU
// SCHECK: %[[EXT_SCALE:.+]] = arith.extf %[[TRUNCF_SCALE]] : f8E8M0FNU to f32
// SCHECK: %[[EXT_INPUT:.+]] = arith.extf %arg0 : f4E2M1FN to f32
// SCHECK: %[[RESULT:.+]] = arith.mulf %[[EXT_INPUT]], %[[EXT_SCALE]] : f32
// SCHECK: return %[[RESULT]]
"#,
            custom: r#"module {
  func.func @scaling_truncf_f32_to_f4E2M1FN(%arg0: f32, %arg1: f8E8M0FNU) -> f4E2M1FN {
    %0 = arith.scaling_truncf %arg0, %arg1 : f32, f8E8M0FNU to f4E2M1FN
    return %0 : f4E2M1FN
  }
  func.func @scaling_extf_to_f32_using_f16_scales(%arg0: f4E2M1FN, %arg1: f16) -> f32 {
    %0 = arith.scaling_extf %arg0, %arg1 : f4E2M1FN, f16 to f32
    return %0 : f32
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (f32, f8E8M0FNU) -> f4E2M1FN, sym_name = "scaling_truncf_f32_to_f4E2M1FN"}> ({
  ^bb0(%arg2: f32, %arg3: f8E8M0FNU):
    %1 = "arith.scaling_truncf"(%arg2, %arg3) : (f32, f8E8M0FNU) -> f4E2M1FN
    "func.return"(%1) : (f4E2M1FN) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (f4E2M1FN, f16) -> f32, sym_name = "scaling_extf_to_f32_using_f16_scales"}> ({
  ^bb0(%arg0: f4E2M1FN, %arg1: f16):
    %0 = "arith.scaling_extf"(%arg0, %arg1) : (f4E2M1FN, f16) -> f32
    "func.return"(%0) : (f32) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
