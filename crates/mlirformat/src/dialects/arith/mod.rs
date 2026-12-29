//! arith 方言（自旧 mliruno 搬入，op 由 `#[mlir::op]` 生成）。注册哪些 op 由使用者负责：
//! `ArithDialect::default()` 后逐个 `register_op`。

#[allow(unused_imports)]
use mlircontext::{AttrData, Context, StaticSingleAssignment, Ty, TypeData, ValueId};

#[allow(unused_imports)]
use crate::{Cursor, IRParse, IRPrint, mlir, ParseError, Printer};

#[cfg(test)]
mod test_verify;
#[cfg(test)]
mod test_generic;
#[allow(unused_imports)]
use crate::traits::{ArithBitcastCompatible, ConstantType, ConvertFCompatible, FloatNarrower, FloatToInt, FloatWider, IndexCastCompatible, IntNarrower, IntToFloat, IntWider, ResultI1SameShape, SameInputOutputTensorDims, SelectCondition};
mod attrs;
pub use attrs::{FastMathFlags, IntegerOverflowFlags};

#[mlir::dialect(
    "arith",
    attrs(
        FastMathFlags,
        IntegerOverflowFlags
    )
)]
pub struct ArithDialect;

impl ArithDialect {
    /// 注册了本方言全部 op 的方言（`dialect!(Arith)` 转调这里）；`default()` 是空表。
    pub fn all() -> Self {
        use crate::Dialect as _;
        let mut d = Self::default();
        d.register_op::<AddF>();
        d.register_op::<AddI>();
        d.register_op::<AddUIExtended>();
        d.register_op::<AndI>();
        d.register_op::<Bitcast>();
        d.register_op::<CeilDivSI>();
        d.register_op::<CeilDivUI>();
        d.register_op::<CmpF>();
        d.register_op::<CmpI>();
        d.register_op::<Constant>();
        d.register_op::<ConvertF>();
        d.register_op::<DivF>();
        d.register_op::<DivSI>();
        d.register_op::<DivUI>();
        d.register_op::<ExtF>();
        d.register_op::<ExtSI>();
        d.register_op::<ExtUI>();
        d.register_op::<FloorDivSI>();
        d.register_op::<FlushDenormals>();
        d.register_op::<FPToSI>();
        d.register_op::<FPToUI>();
        d.register_op::<IndexCast>();
        d.register_op::<IndexCastUI>();
        d.register_op::<MaximumF>();
        d.register_op::<MaxNumF>();
        d.register_op::<MaxSI>();
        d.register_op::<MaxUI>();
        d.register_op::<MinimumF>();
        d.register_op::<MinNumF>();
        d.register_op::<MinSI>();
        d.register_op::<MinUI>();
        d.register_op::<MulF>();
        d.register_op::<MulI>();
        d.register_op::<MulSIExtended>();
        d.register_op::<MulUIExtended>();
        d.register_op::<NegF>();
        d.register_op::<OrI>();
        d.register_op::<RemF>();
        d.register_op::<RemSI>();
        d.register_op::<RemUI>();
        d.register_op::<ScalingExtF>();
        d.register_op::<ScalingTruncF>();
        d.register_op::<Select>();
        d.register_op::<ShLI>();
        d.register_op::<ShRSI>();
        d.register_op::<ShRUI>();
        d.register_op::<SIToFP>();
        d.register_op::<SubF>();
        d.register_op::<SubI>();
        d.register_op::<SubUIExtended>();
        d.register_op::<TruncF>();
        d.register_op::<TruncI>();
        d.register_op::<UIToFP>();
        d.register_op::<XOrI>();
        d
    }
}

/// 浮点舍入方式（`arith.roundingmode`）
#[derive(Debug, Clone, Copy, PartialEq, Eq, mlir::Cases)]
#[cases(int = "i32")]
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
