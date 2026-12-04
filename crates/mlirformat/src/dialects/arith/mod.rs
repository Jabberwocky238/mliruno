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
        accept arith_combined {
            input: r#"func.func @f(%a: i32, %b: i32, %x: f32) -> (i32, f32) {
      %c1 = arith.constant 1 : i32
      %0 = arith.addi %a, %c1 overflow<nsw> : i32
      %1 = arith.muli %0, %b : i32
      %2 = arith.cmpi slt, %1, %a : i32
      %3 = arith.select %2, %1, %a : i32
      %4 = arith.sitofp %3 : i32 to f32
      %5 = arith.addf %4, %x fastmath<fast> : f32
      return %3, %5 : i32, f32
    }
    "#,
            custom: r#"module {
      func.func @f(%arg0: i32, %arg1: i32, %arg2: f32) -> (i32, f32) {
        %c1_i32 = arith.constant 1 : i32
        %0 = arith.addi %arg0, %c1_i32 overflow<nsw> : i32
        %1 = arith.muli %0, %arg1 : i32
        %2 = arith.cmpi slt, %1, %arg0 : i32
        %3 = arith.select %2, %1, %arg0 : i32
        %4 = arith.sitofp %3 : i32 to f32
        %5 = arith.addf %4, %arg2 fastmath<fast> : f32
        return %3, %5 : i32, f32
      }
    }

    "#,
            generic: r#""builtin.module"() ({
      "func.func"() <{function_type = (i32, i32, f32) -> (i32, f32), sym_name = "f"}> ({
      ^bb0(%arg0: i32, %arg1: i32, %arg2: f32):
        %0 = "arith.constant"() <{value = 1 : i32}> : () -> i32
        %1 = "arith.addi"(%arg0, %0) <{overflowFlags = #arith.overflow<nsw>}> : (i32, i32) -> i32
        %2 = "arith.muli"(%1, %arg1) <{overflowFlags = #arith.overflow<none>}> : (i32, i32) -> i32
        %3 = "arith.cmpi"(%2, %arg0) <{predicate = 2 : i64}> : (i32, i32) -> i1
        %4 = "arith.select"(%3, %2, %arg0) : (i1, i32, i32) -> i32
        %5 = "arith.sitofp"(%4) : (i32) -> f32
        %6 = "arith.addf"(%5, %arg2) <{fastmath = #arith.fastmath<fast>}> : (f32, f32) -> f32
        "func.return"(%4, %6) : (i32, f32) -> ()
      }) : () -> ()
    }) : () -> ()

    "#,
        }
        reject_verify arith_select_mismatch {
            input: r#"func.func @f(%c: i1, %a: i32, %b: i64) -> i32 {
      %0 = "arith.select"(%c, %a, %b) : (i1, i32, i64) -> i32
      return %0 : i32
    }
    "#,
            error: r#"'arith.select' op failed to verify that all of {true_value, false_value, result} have same type"#,
        }
    }
}
