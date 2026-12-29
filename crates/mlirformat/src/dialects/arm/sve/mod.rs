//! SVE（上游 `arm_sve`）：可伸缩向量（`vector<[4]xf32>`）与谓词掩码（`vector<[4]xi1>`）上的运算。

#[allow(unused_imports)]
use mlircontext::{Interners, Ty, TypeData, ValueId};

#[allow(unused_imports)]
use crate::mlir;



use crate::traits::{FromSvbool, MaskMatchesOperands, SVBoolMask, SVEPredicateMask, SvePredicate, SveVector, ToSvbool};
mod convert_from_svbool;
mod convert_to_svbool;
mod dupq_lane;
mod psel;
mod masked_addf;
mod masked_addi;
mod masked_subf;
mod masked_subi;
mod masked_mulf;
mod masked_muli;
mod masked_divf;
mod masked_divi_signed;
mod masked_divi_unsigned;
mod sdot;
mod udot;
mod smmla;
mod ummla;
mod usmmla;
mod intr_bfmmla;
mod zip_x2;
mod zip_x4;

pub use convert_from_svbool::SveConvertFromSvboolOp;
pub use convert_to_svbool::SveConvertToSvboolOp;
pub use dupq_lane::SveDupqLaneOp;
pub use psel::SvePselOp;
pub use masked_addf::SveMaskedAddFOp;
pub use masked_addi::SveMaskedAddIOp;
pub use masked_subf::SveMaskedSubFOp;
pub use masked_subi::SveMaskedSubIOp;
pub use masked_mulf::SveMaskedMulFOp;
pub use masked_muli::SveMaskedMulIOp;
pub use masked_divf::SveMaskedDivFOp;
pub use masked_divi_signed::SveMaskedDivISOp;
pub use masked_divi_unsigned::SveMaskedDivIUOp;
pub use sdot::SveSdotOp;
pub use udot::SveUdotOp;
pub use smmla::SveSmmlaOp;
pub use ummla::SveUmmlaOp;
pub use usmmla::SveUsmmlaOp;
pub use intr_bfmmla::SveBfmmlaOp;
pub use zip_x2::SveZipX2Op;
pub use zip_x4::SveZipX4Op;
