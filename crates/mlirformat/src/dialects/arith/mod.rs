//! arith 方言（自旧 mliruno 搬入，op 由 `#[mlir::op]` 生成）。注册哪些 op 由使用者负责：
//! `ArithDialect::default()` 后逐个 `register_op`。

#[allow(unused_imports)]
use mlircontext::{Attribute, Context, IntoStatic, Type, ValueId};

#[allow(unused_imports)]
use crate::{mlir, Cursor, IRParse, IRPrint, ParseError, Printer, SsaCfg};

#[mlir::dialect("arith")]
pub struct ArithDialect;

/// 浮点舍入方式（`arith.roundingmode`）
#[derive(Debug, Clone, Copy, PartialEq, Eq, mlir::Cases)]
#[allow(non_camel_case_types)]
pub enum RoundingMode {
    to_nearest_even,
    downward,
    upward,
    toward_zero,
    to_nearest_away,
}

/// `arith.cmpi` 的谓词
#[derive(Debug, Clone, Copy, PartialEq, Eq, mlir::Cases)]
#[allow(non_camel_case_types)]
pub enum CmpIPredicate {
    eq,
    ne,
    slt,
    sle,
    sgt,
    sge,
    ult,
    ule,
    ugt,
    uge,
}

/// `arith.cmpf` 的谓词
#[derive(Debug, Clone, Copy, PartialEq, Eq, mlir::Cases)]
#[allow(non_camel_case_types)]
pub enum CmpFPredicate {
    #[case = "false"]
    AlwaysFalse,
    oeq,
    ogt,
    oge,
    olt,
    ole,
    one,
    ord,
    ueq,
    ugt,
    uge,
    ult,
    ule,
    une,
    uno,
    #[case = "true"]
    AlwaysTrue,
}

mod addf;
mod addi;
mod addui_extended;
mod andi;
mod bitcast;
mod ceildivsi;
mod ceildivui;
mod cmpf;
mod cmpi;
mod constant;
mod convertf;
mod divf;
mod divsi;
mod divui;
mod extf;
mod extsi;
mod extui;
mod floordivsi;
mod flush_denormals;
mod fptosi;
mod fptoui;
mod index_cast;
mod index_castui;
mod maximumf;
mod maxnumf;
mod maxsi;
mod maxui;
mod minimumf;
mod minnumf;
mod minsi;
mod minui;
mod mulf;
mod muli;
mod mulsi_extended;
mod mului_extended;
mod negf;
mod ori;
mod remf;
mod remsi;
mod remui;
mod scaling_extf;
mod scaling_truncf;
mod select;
mod shli;
mod shrsi;
mod shrui;
mod sitofp;
mod subf;
mod subi;
mod subui_extended;
mod truncf;
mod trunci;
mod uitofp;
mod xori;

pub use addf::AddF;
pub use addi::AddI;
pub use addui_extended::AddUIExtended;
pub use andi::AndI;
pub use bitcast::Bitcast;
pub use ceildivsi::CeilDivSI;
pub use ceildivui::CeilDivUI;
pub use cmpf::CmpF;
pub use cmpi::CmpI;
pub use constant::Constant;
pub use convertf::ConvertF;
pub use divf::DivF;
pub use divsi::DivSI;
pub use divui::DivUI;
pub use extf::ExtF;
pub use extsi::ExtSI;
pub use extui::ExtUI;
pub use floordivsi::FloorDivSI;
pub use flush_denormals::FlushDenormals;
pub use fptosi::FPToSI;
pub use fptoui::FPToUI;
pub use index_cast::IndexCast;
pub use index_castui::IndexCastUI;
pub use maximumf::MaximumF;
pub use maxnumf::MaxNumF;
pub use maxsi::MaxSI;
pub use maxui::MaxUI;
pub use minimumf::MinimumF;
pub use minnumf::MinNumF;
pub use minsi::MinSI;
pub use minui::MinUI;
pub use mulf::MulF;
pub use muli::MulI;
pub use mulsi_extended::MulSIExtended;
pub use mului_extended::MulUIExtended;
pub use negf::NegF;
pub use ori::OrI;
pub use remf::RemF;
pub use remsi::RemSI;
pub use remui::RemUI;
pub use scaling_extf::ScalingExtF;
pub use scaling_truncf::ScalingTruncF;
pub use select::Select;
pub use shli::ShLI;
pub use shrsi::ShRSI;
pub use shrui::ShRUI;
pub use sitofp::SIToFP;
pub use subf::SubF;
pub use subi::SubI;
pub use subui_extended::SubUIExtended;
pub use truncf::TruncF;
pub use trunci::TruncI;
pub use uitofp::UIToFP;
pub use xori::XOrI;
