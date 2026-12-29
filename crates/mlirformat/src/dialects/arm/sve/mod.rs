//! SVE（上游 `arm_sve`）：可伸缩向量（`vector<[4]xf32>`）与谓词掩码（`vector<[4]xi1>`）上的运算。

#[allow(unused_imports)]
use mlircontext::{Attribute, Interners, Ty, Type, TypeData, ValueId};

#[allow(unused_imports)]
use crate::mlir;

use mlircontext::Dim;

/// svbool：末维换成 `[16]`（可伸缩）的同形谓词（上游 `convert_to_svbool` / `convert_from_svbool` 的类型变换）
fn svbool(itn: &Interners, t: Ty) -> Ty {
    let mut data = itn.ty_data(t).clone();
    if let TypeData::Shaped { shape: Some(dims), .. } = &mut data
        && let Some(last) = dims.last_mut()
    {
        *last = Dim::Scalable(16);
    }
    itn.ty(data)
}

mod constraints;

use constraints::{FromSvbool, MaskMatchesOperands, SVBoolMask, SVEPredicate, SVEPredicateMask, SVEVector, ToSvbool};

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
