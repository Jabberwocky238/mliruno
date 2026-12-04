//! The `arm_sve` dialect, as upstream's `ArmSVE.td` define it.

#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]

use mlirformat::mlir;
use mlirformat::Attribute;
use mlirformat::BlockId;
use mlirformat::RegionId;
use mlirformat::Str;
use mlirformat::Type;
use mlirformat::ValueId;
use mlirformat::__Vec as Vec;

mod convert_from_svbool;
pub use convert_from_svbool::*;
mod convert_to_svbool;
pub use convert_to_svbool::*;
mod dupq_lane;
pub use dupq_lane::*;
mod intr_add;
pub use intr_add::*;
mod intr_bfmmla;
pub use intr_bfmmla::*;
mod intr_convert_from_svbool;
pub use intr_convert_from_svbool::*;
mod intr_convert_to_svbool;
pub use intr_convert_to_svbool::*;
mod intr_dupq_lane;
pub use intr_dupq_lane::*;
mod intr_fadd;
pub use intr_fadd::*;
mod intr_fdiv;
pub use intr_fdiv::*;
mod intr_fmul;
pub use intr_fmul::*;
mod intr_fsub;
pub use intr_fsub::*;
mod intr_mul;
pub use intr_mul::*;
mod intr_psel;
pub use intr_psel::*;
mod intr_sdiv;
pub use intr_sdiv::*;
mod intr_sdot;
pub use intr_sdot::*;
mod intr_smmla;
pub use intr_smmla::*;
mod intr_sub;
pub use intr_sub::*;
mod intr_udiv;
pub use intr_udiv::*;
mod intr_udot;
pub use intr_udot::*;
mod intr_ummla;
pub use intr_ummla::*;
mod intr_usmmla;
pub use intr_usmmla::*;
mod intr_whilelt;
pub use intr_whilelt::*;
mod intr_zip_x2;
pub use intr_zip_x2::*;
mod intr_zip_x4;
pub use intr_zip_x4::*;
mod masked_addf;
pub use masked_addf::*;
mod masked_addi;
pub use masked_addi::*;
mod masked_divf;
pub use masked_divf::*;
mod masked_divi_signed;
pub use masked_divi_signed::*;
mod masked_divi_unsigned;
pub use masked_divi_unsigned::*;
mod masked_mulf;
pub use masked_mulf::*;
mod masked_muli;
pub use masked_muli::*;
mod masked_subf;
pub use masked_subf::*;
mod masked_subi;
pub use masked_subi::*;
mod psel;
pub use psel::*;
mod sdot;
pub use sdot::*;
mod smmla;
pub use smmla::*;
mod udot;
pub use udot::*;
mod ummla;
pub use ummla::*;
mod usmmla;
pub use usmmla::*;
mod zip_x2;
pub use zip_x2::*;
mod zip_x4;
pub use zip_x4::*;

/// The `arm_sve` dialect.
#[mlircontext::dialect(
    "arm_sve",
    ops = [
        BfmmlaOp<'a>,
        ConvertFromSvboolIntrOp<'a>,
        ConvertFromSvboolOp<'a>,
        ConvertToSvboolIntrOp<'a>,
        ConvertToSvboolOp<'a>,
        DupQLaneIntrOp<'a>,
        DupQLaneOp<'a>,
        PselIntrOp<'a>,
        PselOp<'a>,
        ScalableMaskedAddFIntrOp<'a>,
        ScalableMaskedAddFOp<'a>,
        ScalableMaskedAddIIntrOp<'a>,
        ScalableMaskedAddIOp<'a>,
        ScalableMaskedDivFIntrOp<'a>,
        ScalableMaskedDivFOp<'a>,
        ScalableMaskedMulFIntrOp<'a>,
        ScalableMaskedMulFOp<'a>,
        ScalableMaskedMulIIntrOp<'a>,
        ScalableMaskedMulIOp<'a>,
        ScalableMaskedSDivIIntrOp<'a>,
        ScalableMaskedSDivIOp<'a>,
        ScalableMaskedSubFIntrOp<'a>,
        ScalableMaskedSubFOp<'a>,
        ScalableMaskedSubIIntrOp<'a>,
        ScalableMaskedSubIOp<'a>,
        ScalableMaskedUDivIIntrOp<'a>,
        ScalableMaskedUDivIOp<'a>,
        SdotIntrOp<'a>,
        SdotOp<'a>,
        SmmlaIntrOp<'a>,
        SmmlaOp<'a>,
        UdotIntrOp<'a>,
        UdotOp<'a>,
        UmmlaIntrOp<'a>,
        UmmlaOp<'a>,
        UsmmlaIntrOp<'a>,
        UsmmlaOp<'a>,
        WhileLTIntrOp<'a>,
        ZipX2IntrOp<'a>,
        ZipX2Op<'a>,
        ZipX4IntrOp<'a>,
        ZipX4Op<'a>,
    ]
)]
#[derive(mlir::Ops)]
pub enum ArmSveDialect<'a> {}

// the dialect's verification rules (registered with the dialect by MlirOpt::upstream)
mod _verify;
pub(crate) use _verify::ArmSve as Rules;

#[cfg(test)]
mod tests {
    use crate::mlir::mlir_cases;

    mlir_cases! {
        accept arm_sve_combined_0 {
            input: r#"func.func @arm_sve_masked_arithi(%a: vector<[4]xi32>,
                            %b: vector<[4]xi32>,
                            %c: vector<[4]xi32>,
                            %d: vector<[4]xi32>,
                            %e: vector<[4]xi32>,
                            %mask: vector<[4]xi1>)
                            -> vector<[4]xi32> {
  %0 = arm_sve.masked.muli %mask, %a, %b : vector<[4]xi1>,
                                           vector<[4]xi32>
  %1 = arm_sve.masked.addi %mask, %0, %c : vector<[4]xi1>,
                                           vector<[4]xi32>
  %2 = arm_sve.masked.subi %mask, %1, %d : vector<[4]xi1>,
                                           vector<[4]xi32>
  %3 = arm_sve.masked.divi_signed %mask, %2, %e : vector<[4]xi1>,
                                                  vector<[4]xi32>
  %4 = arm_sve.masked.divi_unsigned %mask, %3, %e : vector<[4]xi1>,
                                                    vector<[4]xi32>
  return %2 : vector<[4]xi32>
}
"#,
            custom: r#"module {
  func.func @arm_sve_masked_arithi(%arg0: vector<[4]xi32>, %arg1: vector<[4]xi32>, %arg2: vector<[4]xi32>, %arg3: vector<[4]xi32>, %arg4: vector<[4]xi32>, %arg5: vector<[4]xi1>) -> vector<[4]xi32> {
    %0 = arm_sve.masked.muli %arg5, %arg0, %arg1 : vector<[4]xi1>, vector<[4]xi32>
    %1 = arm_sve.masked.addi %arg5, %0, %arg2 : vector<[4]xi1>, vector<[4]xi32>
    %2 = arm_sve.masked.subi %arg5, %1, %arg3 : vector<[4]xi1>, vector<[4]xi32>
    %3 = arm_sve.masked.divi_signed %arg5, %2, %arg4 : vector<[4]xi1>, vector<[4]xi32>
    %4 = arm_sve.masked.divi_unsigned %arg5, %3, %arg4 : vector<[4]xi1>, vector<[4]xi32>
    return %2 : vector<[4]xi32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<[4]xi32>, vector<[4]xi32>, vector<[4]xi32>, vector<[4]xi32>, vector<[4]xi32>, vector<[4]xi1>) -> vector<[4]xi32>, sym_name = "arm_sve_masked_arithi"}> ({
  ^bb0(%arg0: vector<[4]xi32>, %arg1: vector<[4]xi32>, %arg2: vector<[4]xi32>, %arg3: vector<[4]xi32>, %arg4: vector<[4]xi32>, %arg5: vector<[4]xi1>):
    %0 = "arm_sve.masked.muli"(%arg5, %arg0, %arg1) : (vector<[4]xi1>, vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    %1 = "arm_sve.masked.addi"(%arg5, %0, %arg2) : (vector<[4]xi1>, vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    %2 = "arm_sve.masked.subi"(%arg5, %1, %arg3) : (vector<[4]xi1>, vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    %3 = "arm_sve.masked.divi_signed"(%arg5, %2, %arg4) : (vector<[4]xi1>, vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    %4 = "arm_sve.masked.divi_unsigned"(%arg5, %3, %arg4) : (vector<[4]xi1>, vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    "func.return"(%2) : (vector<[4]xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept arm_sve_combined_1 {
            input: r#"func.func @arm_sve_arithi_masked(%a: vector<[4]xi32>,
                            %b: vector<[4]xi32>,
                            %c: vector<[4]xi32>,
                            %d: vector<[4]xi32>,
                            %e: vector<[4]xi32>,
                            %mask: vector<[4]xi1>
                            ) -> vector<[4]xi32> {
  %0 = arm_sve.masked.addi %mask, %a, %b : vector<[4]xi1>,
                                           vector<[4]xi32>
  %1 = arm_sve.masked.subi %mask, %0, %c : vector<[4]xi1>,
                                           vector<[4]xi32>
  %2 = arm_sve.masked.muli %mask, %1, %d : vector<[4]xi1>,
                                           vector<[4]xi32>
  %3 = arm_sve.masked.divi_signed %mask, %2, %e : vector<[4]xi1>,
                                                  vector<[4]xi32>
  %4 = arm_sve.masked.divi_unsigned %mask, %3, %e : vector<[4]xi1>,
                                                    vector<[4]xi32>
  return %4 : vector<[4]xi32>
}
"#,
            custom: r#"module {
  func.func @arm_sve_arithi_masked(%arg0: vector<[4]xi32>, %arg1: vector<[4]xi32>, %arg2: vector<[4]xi32>, %arg3: vector<[4]xi32>, %arg4: vector<[4]xi32>, %arg5: vector<[4]xi1>) -> vector<[4]xi32> {
    %0 = arm_sve.masked.addi %arg5, %arg0, %arg1 : vector<[4]xi1>, vector<[4]xi32>
    %1 = arm_sve.masked.subi %arg5, %0, %arg2 : vector<[4]xi1>, vector<[4]xi32>
    %2 = arm_sve.masked.muli %arg5, %1, %arg3 : vector<[4]xi1>, vector<[4]xi32>
    %3 = arm_sve.masked.divi_signed %arg5, %2, %arg4 : vector<[4]xi1>, vector<[4]xi32>
    %4 = arm_sve.masked.divi_unsigned %arg5, %3, %arg4 : vector<[4]xi1>, vector<[4]xi32>
    return %4 : vector<[4]xi32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<[4]xi32>, vector<[4]xi32>, vector<[4]xi32>, vector<[4]xi32>, vector<[4]xi32>, vector<[4]xi1>) -> vector<[4]xi32>, sym_name = "arm_sve_arithi_masked"}> ({
  ^bb0(%arg0: vector<[4]xi32>, %arg1: vector<[4]xi32>, %arg2: vector<[4]xi32>, %arg3: vector<[4]xi32>, %arg4: vector<[4]xi32>, %arg5: vector<[4]xi1>):
    %0 = "arm_sve.masked.addi"(%arg5, %arg0, %arg1) : (vector<[4]xi1>, vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    %1 = "arm_sve.masked.subi"(%arg5, %0, %arg2) : (vector<[4]xi1>, vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    %2 = "arm_sve.masked.muli"(%arg5, %1, %arg3) : (vector<[4]xi1>, vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    %3 = "arm_sve.masked.divi_signed"(%arg5, %2, %arg4) : (vector<[4]xi1>, vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    %4 = "arm_sve.masked.divi_unsigned"(%arg5, %3, %arg4) : (vector<[4]xi1>, vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    "func.return"(%4) : (vector<[4]xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept arm_sve_combined_2 {
            input: r#"func.func @arm_sve_masked_arithf(%a: vector<[4]xf32>,
                            %b: vector<[4]xf32>,
                            %c: vector<[4]xf32>,
                            %d: vector<[4]xf32>,
                            %e: vector<[4]xf32>,
                            %mask: vector<[4]xi1>)
                            -> vector<[4]xf32> {
  %0 = arm_sve.masked.mulf %mask, %a, %b : vector<[4]xi1>,
                                           vector<[4]xf32>
  %1 = arm_sve.masked.addf %mask, %0, %c : vector<[4]xi1>,
                                           vector<[4]xf32>
  %2 = arm_sve.masked.subf %mask, %1, %d : vector<[4]xi1>,
                                           vector<[4]xf32>
  %3 = arm_sve.masked.divf %mask, %2, %e : vector<[4]xi1>,
                                           vector<[4]xf32>
  return %3 : vector<[4]xf32>
}
"#,
            custom: r#"module {
  func.func @arm_sve_masked_arithf(%arg0: vector<[4]xf32>, %arg1: vector<[4]xf32>, %arg2: vector<[4]xf32>, %arg3: vector<[4]xf32>, %arg4: vector<[4]xf32>, %arg5: vector<[4]xi1>) -> vector<[4]xf32> {
    %0 = arm_sve.masked.mulf %arg5, %arg0, %arg1 : vector<[4]xi1>, vector<[4]xf32>
    %1 = arm_sve.masked.addf %arg5, %0, %arg2 : vector<[4]xi1>, vector<[4]xf32>
    %2 = arm_sve.masked.subf %arg5, %1, %arg3 : vector<[4]xi1>, vector<[4]xf32>
    %3 = arm_sve.masked.divf %arg5, %2, %arg4 : vector<[4]xi1>, vector<[4]xf32>
    return %3 : vector<[4]xf32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<[4]xf32>, vector<[4]xf32>, vector<[4]xf32>, vector<[4]xf32>, vector<[4]xf32>, vector<[4]xi1>) -> vector<[4]xf32>, sym_name = "arm_sve_masked_arithf"}> ({
  ^bb0(%arg0: vector<[4]xf32>, %arg1: vector<[4]xf32>, %arg2: vector<[4]xf32>, %arg3: vector<[4]xf32>, %arg4: vector<[4]xf32>, %arg5: vector<[4]xi1>):
    %0 = "arm_sve.masked.mulf"(%arg5, %arg0, %arg1) : (vector<[4]xi1>, vector<[4]xf32>, vector<[4]xf32>) -> vector<[4]xf32>
    %1 = "arm_sve.masked.addf"(%arg5, %0, %arg2) : (vector<[4]xi1>, vector<[4]xf32>, vector<[4]xf32>) -> vector<[4]xf32>
    %2 = "arm_sve.masked.subf"(%arg5, %1, %arg3) : (vector<[4]xi1>, vector<[4]xf32>, vector<[4]xf32>) -> vector<[4]xf32>
    %3 = "arm_sve.masked.divf"(%arg5, %2, %arg4) : (vector<[4]xi1>, vector<[4]xf32>, vector<[4]xf32>) -> vector<[4]xf32>
    "func.return"(%3) : (vector<[4]xf32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept arm_sve_dialect_cover_0 {
            input: r#"llvm.func @arm_sve_sdot(%arg0: vector<[16]xi8>,
                        %arg1: vector<[16]xi8>,
                        %arg2: vector<[4]xi32>)
                        -> vector<[4]xi32> {
  %0 = "arm_sve.intr.sdot"(%arg2, %arg0, %arg1) :
    (vector<[4]xi32>, vector<[16]xi8>, vector<[16]xi8>)
        -> vector<[4]xi32>
  llvm.return %0 : vector<[4]xi32>
}

llvm.func @arm_sve_smmla(%arg0: vector<[16]xi8>,
                         %arg1: vector<[16]xi8>,
                         %arg2: vector<[4]xi32>)
                         -> vector<[4]xi32> {
  %0 = "arm_sve.intr.smmla"(%arg2, %arg0, %arg1) :
    (vector<[4]xi32>, vector<[16]xi8>, vector<[16]xi8>)
        -> vector<[4]xi32>
  llvm.return %0 : vector<[4]xi32>
}

llvm.func @arm_sve_udot(%arg0: vector<[16]xi8>,
                        %arg1: vector<[16]xi8>,
                        %arg2: vector<[4]xi32>)
                        -> vector<[4]xi32> {
  %0 = "arm_sve.intr.udot"(%arg2, %arg0, %arg1) :
    (vector<[4]xi32>, vector<[16]xi8>, vector<[16]xi8>)
        -> vector<[4]xi32>
  llvm.return %0 : vector<[4]xi32>
}

llvm.func @arm_sve_ummla(%arg0: vector<[16]xi8>,
                         %arg1: vector<[16]xi8>,
                         %arg2: vector<[4]xi32>)
                         -> vector<[4]xi32> {
  %0 = "arm_sve.intr.ummla"(%arg2, %arg0, %arg1) :
    (vector<[4]xi32>, vector<[16]xi8>, vector<[16]xi8>)
        -> vector<[4]xi32>
  llvm.return %0 : vector<[4]xi32>
}

llvm.func @arm_sve_usmmla(%arg0: vector<[16]xi8>,
                         %arg1: vector<[16]xi8>,
                         %arg2: vector<[4]xi32>)
                         -> vector<[4]xi32> {
  %0 = "arm_sve.intr.usmmla"(%arg2, %arg0, %arg1) :
    (vector<[4]xi32>, vector<[16]xi8>, vector<[16]xi8>)
        -> vector<[4]xi32>
  llvm.return %0 : vector<[4]xi32>
}

llvm.func @arm_sve_bfmmla(%arg0: vector<[8]xbf16>,
                          %arg1: vector<[8]xbf16>,
                          %arg2: vector<[4]xf32>)
                          -> vector<[4]xf32> {
  %0 = "arm_sve.intr.bfmmla"(%arg2, %arg0, %arg1) :
    (vector<[4]xf32>, vector<[8]xbf16>, vector<[8]xbf16>)
        -> vector<[4]xf32>
  llvm.return %0 : vector<[4]xf32>
}

llvm.func @arm_sve_arithi(%arg0: vector<[4]xi32>,
                          %arg1: vector<[4]xi32>,
                          %arg2: vector<[4]xi32>)
                          -> vector<[4]xi32> {
  %0 = llvm.mul %arg0, %arg1 : vector<[4]xi32>
  %1 = llvm.add %0, %arg2 : vector<[4]xi32>
  llvm.return %1 : vector<[4]xi32>
}

llvm.func @arm_sve_arithf(%arg0: vector<[4]xf32>,
                          %arg1: vector<[4]xf32>,
                          %arg2: vector<[4]xf32>)
                          -> vector<[4]xf32> {
  %0 = llvm.fmul %arg0, %arg1 : vector<[4]xf32>
  %1 = llvm.fadd %0, %arg2 : vector<[4]xf32>
  llvm.return %1 : vector<[4]xf32>
}

llvm.func @arm_sve_arithi_masked(%arg0: vector<[4]xi32>,
                                 %arg1: vector<[4]xi32>,
                                 %arg2: vector<[4]xi32>,
                                 %arg3: vector<[4]xi32>,
                                 %arg4: vector<[4]xi32>,
                                 %arg5: vector<[4]xi1>)
                                 -> vector<[4]xi32> {
  %0 = "arm_sve.intr.add"(%arg5, %arg0, %arg1) : (vector<[4]xi1>,
                                                  vector<[4]xi32>,
                                                  vector<[4]xi32>)
                                                  -> vector<[4]xi32>
  %1 = "arm_sve.intr.sub"(%arg5, %0, %arg1) : (vector<[4]xi1>,
                                               vector<[4]xi32>,
                                               vector<[4]xi32>)
                                               -> vector<[4]xi32>
  %2 = "arm_sve.intr.mul"(%arg5, %1, %arg3) : (vector<[4]xi1>,
                                               vector<[4]xi32>,
                                               vector<[4]xi32>)
                                               -> vector<[4]xi32>
  %3 = "arm_sve.intr.sdiv"(%arg5, %2, %arg4) : (vector<[4]xi1>,
                                               vector<[4]xi32>,
                                               vector<[4]xi32>)
                                               -> vector<[4]xi32>
  %4 = "arm_sve.intr.udiv"(%arg5, %3, %arg4) : (vector<[4]xi1>,
                                               vector<[4]xi32>,
                                               vector<[4]xi32>)
                                               -> vector<[4]xi32>
  llvm.return %4 : vector<[4]xi32>
}

llvm.func @arm_sve_arithf_masked(%arg0: vector<[4]xf32>,
                                 %arg1: vector<[4]xf32>,
                                 %arg2: vector<[4]xf32>,
                                 %arg3: vector<[4]xf32>,
                                 %arg4: vector<[4]xf32>,
                                 %arg5: vector<[4]xi1>)
                                 -> vector<[4]xf32> {
  %0 = "arm_sve.intr.fadd"(%arg5, %arg0, %arg1) : (vector<[4]xi1>,
                                                   vector<[4]xf32>,
                                                   vector<[4]xf32>)
                                                   -> vector<[4]xf32>
  %1 = "arm_sve.intr.fsub"(%arg5, %0, %arg2) : (vector<[4]xi1>,
                                                vector<[4]xf32>,
                                                vector<[4]xf32>)
                                                -> vector<[4]xf32>
  %2 = "arm_sve.intr.fmul"(%arg5, %1, %arg3) : (vector<[4]xi1>,
                                                vector<[4]xf32>,
                                                vector<[4]xf32>)
                                                -> vector<[4]xf32>
  %3 = "arm_sve.intr.fdiv"(%arg5, %2, %arg4) : (vector<[4]xi1>,
                                                vector<[4]xf32>,
                                                vector<[4]xf32>)
                                                -> vector<[4]xf32>
  llvm.return %3 : vector<[4]xf32>
}

llvm.func @arm_sve_mask_genf(%arg0: vector<[4]xf32>,
                             %arg1: vector<[4]xf32>)
                             -> vector<[4]xi1> {
  %0 = llvm.fcmp "oeq" %arg0, %arg1 : vector<[4]xf32>
  llvm.return %0 : vector<[4]xi1>
}

llvm.func @arm_sve_mask_geni(%arg0: vector<[4]xi32>,
                             %arg1: vector<[4]xi32>)
                             -> vector<[4]xi1> {
  %0 = llvm.icmp "uge" %arg0, %arg1 : vector<[4]xi32>
  llvm.return %0 : vector<[4]xi1>
}

llvm.func @arm_sve_abs_diff(%arg0: vector<[4]xi32>,
                            %arg1: vector<[4]xi32>)
                            -> vector<[4]xi32> {
  %0 = llvm.sub %arg0, %arg0  : vector<[4]xi32>
  %1 = llvm.icmp "sge" %arg0, %arg1 : vector<[4]xi32>
  %2 = llvm.icmp "slt" %arg0, %arg1 : vector<[4]xi32>
  %3 = "arm_sve.intr.sub"(%1, %arg0, %arg1) : (vector<[4]xi1>,
                                               vector<[4]xi32>,
                                               vector<[4]xi32>)
                                               -> vector<[4]xi32>
  %4 = "arm_sve.intr.sub"(%2, %arg1, %arg0) : (vector<[4]xi1>,
                                               vector<[4]xi32>,
                                               vector<[4]xi32>)
                                               -> vector<[4]xi32>
  %5 = "arm_sve.intr.add"(%1, %0, %3) : (vector<[4]xi1>,
                                         vector<[4]xi32>,
                                         vector<[4]xi32>)
                                         -> vector<[4]xi32>
  %6 = "arm_sve.intr.add"(%2, %5, %4) : (vector<[4]xi1>,
                                         vector<[4]xi32>,
                                         vector<[4]xi32>)
                                         -> vector<[4]xi32>
  llvm.return %6 : vector<[4]xi32>
}

llvm.func @memcopy(%arg0: !llvm.ptr, %arg1: !llvm.ptr,
                   %arg2: i64, %arg3: i64, %arg4: i64,
                   %arg5: !llvm.ptr, %arg6: !llvm.ptr,
                   %arg7: i64, %arg8: i64, %arg9: i64,
                   %arg10: i64) {
  %0 = llvm.mlir.undef : !llvm.struct<(ptr, ptr, i64,
                                       array<1 x i64>, array<1 x i64>)>
  %1 = llvm.insertvalue %arg0, %0[0] : !llvm.struct<(ptr, ptr, i64,
                                                     array<1 x i64>,
                                                     array<1 x i64>)>
  %2 = llvm.insertvalue %arg1, %1[1] : !llvm.struct<(ptr, ptr, i64,
                                                     array<1 x i64>,
                                                     array<1 x i64>)>
  %3 = llvm.insertvalue %arg2, %2[2] : !llvm.struct<(ptr, ptr, i64,
                                                     array<1 x i64>,
                                                     array<1 x i64>)>
  %4 = llvm.insertvalue %arg3, %3[3, 0] : !llvm.struct<(ptr, ptr, i64,
                                                        array<1 x i64>,
                                                        array<1 x i64>)>
  %5 = llvm.insertvalue %arg4, %4[4, 0] : !llvm.struct<(ptr, ptr, i64,
                                                        array<1 x i64>,
                                                        array<1 x i64>)>
  %6 = llvm.mlir.undef : !llvm.struct<(ptr, ptr, i64,
                                       array<1 x i64>,
                                       array<1 x i64>)>
  %7 = llvm.insertvalue %arg5, %6[0] : !llvm.struct<(ptr, ptr, i64,
                                                     array<1 x i64>,
                                                     array<1 x i64>)>
  %8 = llvm.insertvalue %arg6, %7[1] : !llvm.struct<(ptr, ptr, i64,
                                                     array<1 x i64>,
                                                     array<1 x i64>)>
  %9 = llvm.insertvalue %arg7, %8[2] : !llvm.struct<(ptr, ptr, i64,
                                                     array<1 x i64>,
                                                     array<1 x i64>)>
  %10 = llvm.insertvalue %arg8, %9[3, 0] : !llvm.struct<(ptr, ptr, i64,
                                                         array<1 x i64>,
                                                         array<1 x i64>)>
  %11 = llvm.insertvalue %arg9, %10[4, 0] : !llvm.struct<(ptr, ptr, i64,
                                                         array<1 x i64>,
                                                         array<1 x i64>)>
  %12 = llvm.mlir.constant(0 : index) : i64
  %13 = llvm.mlir.constant(4 : index) : i64
  %14 = "llvm.intr.vscale"() : () -> i64
  %15 = llvm.mul %14, %13  : i64
  llvm.br ^bb1(%12 : i64)
^bb1(%16: i64):
  %17 = llvm.icmp "slt" %16, %arg10 : i64
  llvm.cond_br %17, ^bb2, ^bb3
^bb2:
  %18 = llvm.extractvalue %5[1] : !llvm.struct<(ptr, ptr, i64,
                                                array<1 x i64>,
                                                array<1 x i64>)>
  %19 = llvm.getelementptr %18[%16] : (!llvm.ptr, i64) -> !llvm.ptr, f32
  %21 = llvm.load %19 : !llvm.ptr -> vector<[4]xf32>
  %22 = llvm.extractvalue %11[1] : !llvm.struct<(ptr, ptr, i64,
                                                 array<1 x i64>,
                                                 array<1 x i64>)>
  %23 = llvm.getelementptr %22[%16] : (!llvm.ptr, i64) -> !llvm.ptr, f32
  llvm.store %21, %23 : vector<[4]xf32>, !llvm.ptr
  %25 = llvm.add %16, %15  : i64
  llvm.br ^bb1(%25 : i64)
^bb3:
  llvm.return
}

llvm.func @get_vector_scale() -> i64 {
  %0 = "llvm.intr.vscale"() : () -> i64
  llvm.return %0 : i64
}

llvm.func @arm_sve_convert_from_svbool(%nxv16i1 : vector<[16]xi1>) {
  %res0 = "arm_sve.intr.convert.from.svbool"(%nxv16i1)
    : (vector<[16]xi1>) -> vector<[8]xi1>
  %res1 = "arm_sve.intr.convert.from.svbool"(%nxv16i1)
    : (vector<[16]xi1>) -> vector<[4]xi1>
  %res2 = "arm_sve.intr.convert.from.svbool"(%nxv16i1)
    : (vector<[16]xi1>) -> vector<[2]xi1>
  %res3 = "arm_sve.intr.convert.from.svbool"(%nxv16i1)
    : (vector<[16]xi1>) -> vector<[1]xi1>
  llvm.return
}

llvm.func @arm_sve_convert_to_svbool(
                                       %nxv8i1  : vector<[8]xi1>,
                                       %nxv4i1  : vector<[4]xi1>,
                                       %nxv2i1  : vector<[2]xi1>,
                                       %nxv1i1  : vector<[1]xi1>
) {
  %res0 = "arm_sve.intr.convert.to.svbool"(%nxv8i1)
    : (vector<[8]xi1>) -> vector<[16]xi1>
  %res1 = "arm_sve.intr.convert.to.svbool"(%nxv4i1)
    : (vector<[4]xi1>) -> vector<[16]xi1>
  %res2 = "arm_sve.intr.convert.to.svbool"(%nxv2i1)
    : (vector<[2]xi1>) -> vector<[16]xi1>
  %res3 = "arm_sve.intr.convert.to.svbool"(%nxv1i1)
    : (vector<[1]xi1>) -> vector<[16]xi1>
  llvm.return
}

llvm.func @arm_sve_zip_x2(%nxv16i8: vector<[16]xi8>, %nxv8i16: vector<[8]xi16>, %nxv4i32: vector<[4]xi32>, %nxv2i64: vector<[2]xi64>) {
  %0 = "arm_sve.intr.zip.x2"(%nxv16i8, %nxv16i8) : (vector<[16]xi8>, vector<[16]xi8>)
    -> !llvm.struct<(vector<[16]xi8>, vector<[16]xi8>)>
  %1 = "arm_sve.intr.zip.x2"(%nxv8i16, %nxv8i16) : (vector<[8]xi16>, vector<[8]xi16>)
    -> !llvm.struct<(vector<[8]xi16>, vector<[8]xi16>)>
  %2 = "arm_sve.intr.zip.x2"(%nxv4i32, %nxv4i32) : (vector<[4]xi32>, vector<[4]xi32>)
    -> !llvm.struct<(vector<[4]xi32>, vector<[4]xi32>)>
  %3 = "arm_sve.intr.zip.x2"(%nxv2i64, %nxv2i64) : (vector<[2]xi64>, vector<[2]xi64>)
     -> !llvm.struct<(vector<[2]xi64>, vector<[2]xi64>)>
  llvm.return
}

llvm.func @arm_sve_zip_x4(%nxv16i8: vector<[16]xi8>, %nxv8i16: vector<[8]xi16>, %nxv4i32: vector<[4]xi32>, %nxv2i64: vector<[2]xi64>) {
  %0 = "arm_sve.intr.zip.x4"(%nxv16i8, %nxv16i8, %nxv16i8, %nxv16i8) : (vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi8>)
    -> !llvm.struct<(vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi8>)>
  %1 = "arm_sve.intr.zip.x4"(%nxv8i16, %nxv8i16, %nxv8i16, %nxv8i16) : (vector<[8]xi16>, vector<[8]xi16>, vector<[8]xi16>, vector<[8]xi16>)
    -> !llvm.struct<(vector<[8]xi16>, vector<[8]xi16>, vector<[8]xi16>, vector<[8]xi16>)>
  %2 = "arm_sve.intr.zip.x4"(%nxv4i32, %nxv4i32, %nxv4i32, %nxv4i32) : (vector<[4]xi32>, vector<[4]xi32>, vector<[4]xi32>, vector<[4]xi32>)
    -> !llvm.struct<(vector<[4]xi32>, vector<[4]xi32>, vector<[4]xi32>, vector<[4]xi32>)>
  %3 = "arm_sve.intr.zip.x4"(%nxv2i64, %nxv2i64, %nxv2i64, %nxv2i64) : (vector<[2]xi64>, vector<[2]xi64>, vector<[2]xi64>, vector<[2]xi64>)
     -> !llvm.struct<(vector<[2]xi64>, vector<[2]xi64>, vector<[2]xi64>, vector<[2]xi64>)>
  llvm.return
}

llvm.func @arm_sve_whilelt(%base: i64, %n: i64) {
  // call <vscale x 2 x i1> @llvm.aarch64.sve.whilelt.nxv2i1.i64(i64 %[[BASE]], i64 %[[N]])
  %1 = "arm_sve.intr.whilelt"(%base, %n) : (i64, i64) -> vector<[2]xi1>
  // call <vscale x 4 x i1> @llvm.aarch64.sve.whilelt.nxv4i1.i64(i64 %[[BASE]], i64 %[[N]])
  %2 = "arm_sve.intr.whilelt"(%base, %n) : (i64, i64) -> vector<[4]xi1>
  // call <vscale x 8 x i1> @llvm.aarch64.sve.whilelt.nxv8i1.i64(i64 %[[BASE]], i64 %[[N]])
  %3 = "arm_sve.intr.whilelt"(%base, %n) : (i64, i64) -> vector<[8]xi1>
  // call <vscale x 16 x i1> @llvm.aarch64.sve.whilelt.nxv16i1.i64(i64 %[[BASE]], i64 %[[N]])
  %4 = "arm_sve.intr.whilelt"(%base, %n) : (i64, i64) -> vector<[16]xi1>
  llvm.return
}

llvm.func @arm_sve_psel(%pn: vector<[16]xi1>, %p1: vector<[2]xi1>, %p2: vector<[4]xi1>, %p3: vector<[8]xi1>, %p4: vector<[16]xi1>, %index: i32) {
  "arm_sve.intr.psel"(%pn, %p1, %index) : (vector<[16]xi1>, vector<[2]xi1>, i32) -> vector<[16]xi1>
  "arm_sve.intr.psel"(%pn, %p2, %index) : (vector<[16]xi1>, vector<[4]xi1>, i32) -> vector<[16]xi1>
  "arm_sve.intr.psel"(%pn, %p3, %index) : (vector<[16]xi1>, vector<[8]xi1>, i32) -> vector<[16]xi1>
  "arm_sve.intr.psel"(%pn, %p4, %index) : (vector<[16]xi1>, vector<[16]xi1>, i32) -> vector<[16]xi1>
  llvm.return
}

llvm.func @arm_sve_dupq_lane(%nxv16i8: vector<[16]xi8>, %nxv8i16:  vector<[8]xi16>,
                             %nxv8f16: vector<[8]xf16>, %nxv8bf16: vector<[8]xbf16>,
                             %nxv4i32: vector<[4]xi32>, %nxv4f32:  vector<[4]xf32>,
                             %nxv2i64: vector<[2]xi64>, %nxv2f64:  vector<[2]xf64>) {
  %0 = "arm_sve.intr.dupq_lane"(%nxv16i8) <{lane = 0 : i64}> : (vector<[16]xi8>) -> vector<[16]xi8>
  %1 = "arm_sve.intr.dupq_lane"(%nxv8i16) <{lane = 1 : i64}> : (vector<[8]xi16>) -> vector<[8]xi16>
  %2 = "arm_sve.intr.dupq_lane"(%nxv8f16) <{lane = 2 : i64}> : (vector<[8]xf16>) -> vector<[8]xf16>
  %3 = "arm_sve.intr.dupq_lane"(%nxv8bf16) <{lane = 3 : i64}> : (vector<[8]xbf16>) -> vector<[8]xbf16>
  %4 = "arm_sve.intr.dupq_lane"(%nxv4i32) <{lane = 4 : i64}> : (vector<[4]xi32>) -> vector<[4]xi32>
  %5 = "arm_sve.intr.dupq_lane"(%nxv4f32) <{lane = 5 : i64}> : (vector<[4]xf32>) -> vector<[4]xf32>
  %6 = "arm_sve.intr.dupq_lane"(%nxv2i64) <{lane = 6 : i64}> : (vector<[2]xi64>) -> vector<[2]xi64>
  %7 = "arm_sve.intr.dupq_lane"(%nxv2f64) <{lane = 7 : i64}> : (vector<[2]xf64>) -> vector<[2]xf64>
  llvm.return
}
"#,
            custom: r#"module {
  llvm.func @arm_sve_sdot(%arg0: vector<[16]xi8>, %arg1: vector<[16]xi8>, %arg2: vector<[4]xi32>) -> vector<[4]xi32> {
    %0 = "arm_sve.intr.sdot"(%arg2, %arg0, %arg1) : (vector<[4]xi32>, vector<[16]xi8>, vector<[16]xi8>) -> vector<[4]xi32>
    llvm.return %0 : vector<[4]xi32>
  }
  llvm.func @arm_sve_smmla(%arg0: vector<[16]xi8>, %arg1: vector<[16]xi8>, %arg2: vector<[4]xi32>) -> vector<[4]xi32> {
    %0 = "arm_sve.intr.smmla"(%arg2, %arg0, %arg1) : (vector<[4]xi32>, vector<[16]xi8>, vector<[16]xi8>) -> vector<[4]xi32>
    llvm.return %0 : vector<[4]xi32>
  }
  llvm.func @arm_sve_udot(%arg0: vector<[16]xi8>, %arg1: vector<[16]xi8>, %arg2: vector<[4]xi32>) -> vector<[4]xi32> {
    %0 = "arm_sve.intr.udot"(%arg2, %arg0, %arg1) : (vector<[4]xi32>, vector<[16]xi8>, vector<[16]xi8>) -> vector<[4]xi32>
    llvm.return %0 : vector<[4]xi32>
  }
  llvm.func @arm_sve_ummla(%arg0: vector<[16]xi8>, %arg1: vector<[16]xi8>, %arg2: vector<[4]xi32>) -> vector<[4]xi32> {
    %0 = "arm_sve.intr.ummla"(%arg2, %arg0, %arg1) : (vector<[4]xi32>, vector<[16]xi8>, vector<[16]xi8>) -> vector<[4]xi32>
    llvm.return %0 : vector<[4]xi32>
  }
  llvm.func @arm_sve_usmmla(%arg0: vector<[16]xi8>, %arg1: vector<[16]xi8>, %arg2: vector<[4]xi32>) -> vector<[4]xi32> {
    %0 = "arm_sve.intr.usmmla"(%arg2, %arg0, %arg1) : (vector<[4]xi32>, vector<[16]xi8>, vector<[16]xi8>) -> vector<[4]xi32>
    llvm.return %0 : vector<[4]xi32>
  }
  llvm.func @arm_sve_bfmmla(%arg0: vector<[8]xbf16>, %arg1: vector<[8]xbf16>, %arg2: vector<[4]xf32>) -> vector<[4]xf32> {
    %0 = arm_sve.intr.bfmmla %arg2, %arg0, %arg1 : vector<[8]xbf16> to vector<[4]xf32>
    llvm.return %0 : vector<[4]xf32>
  }
  llvm.func @arm_sve_arithi(%arg0: vector<[4]xi32>, %arg1: vector<[4]xi32>, %arg2: vector<[4]xi32>) -> vector<[4]xi32> {
    %0 = llvm.mul %arg0, %arg1 : vector<[4]xi32>
    %1 = llvm.add %0, %arg2 : vector<[4]xi32>
    llvm.return %1 : vector<[4]xi32>
  }
  llvm.func @arm_sve_arithf(%arg0: vector<[4]xf32>, %arg1: vector<[4]xf32>, %arg2: vector<[4]xf32>) -> vector<[4]xf32> {
    %0 = llvm.fmul %arg0, %arg1 : vector<[4]xf32>
    %1 = llvm.fadd %0, %arg2 : vector<[4]xf32>
    llvm.return %1 : vector<[4]xf32>
  }
  llvm.func @arm_sve_arithi_masked(%arg0: vector<[4]xi32>, %arg1: vector<[4]xi32>, %arg2: vector<[4]xi32>, %arg3: vector<[4]xi32>, %arg4: vector<[4]xi32>, %arg5: vector<[4]xi1>) -> vector<[4]xi32> {
    %0 = "arm_sve.intr.add"(%arg5, %arg0, %arg1) : (vector<[4]xi1>, vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    %1 = "arm_sve.intr.sub"(%arg5, %0, %arg1) : (vector<[4]xi1>, vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    %2 = "arm_sve.intr.mul"(%arg5, %1, %arg3) : (vector<[4]xi1>, vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    %3 = "arm_sve.intr.sdiv"(%arg5, %2, %arg4) : (vector<[4]xi1>, vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    %4 = "arm_sve.intr.udiv"(%arg5, %3, %arg4) : (vector<[4]xi1>, vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    llvm.return %4 : vector<[4]xi32>
  }
  llvm.func @arm_sve_arithf_masked(%arg0: vector<[4]xf32>, %arg1: vector<[4]xf32>, %arg2: vector<[4]xf32>, %arg3: vector<[4]xf32>, %arg4: vector<[4]xf32>, %arg5: vector<[4]xi1>) -> vector<[4]xf32> {
    %0 = "arm_sve.intr.fadd"(%arg5, %arg0, %arg1) : (vector<[4]xi1>, vector<[4]xf32>, vector<[4]xf32>) -> vector<[4]xf32>
    %1 = "arm_sve.intr.fsub"(%arg5, %0, %arg2) : (vector<[4]xi1>, vector<[4]xf32>, vector<[4]xf32>) -> vector<[4]xf32>
    %2 = "arm_sve.intr.fmul"(%arg5, %1, %arg3) : (vector<[4]xi1>, vector<[4]xf32>, vector<[4]xf32>) -> vector<[4]xf32>
    %3 = "arm_sve.intr.fdiv"(%arg5, %2, %arg4) : (vector<[4]xi1>, vector<[4]xf32>, vector<[4]xf32>) -> vector<[4]xf32>
    llvm.return %3 : vector<[4]xf32>
  }
  llvm.func @arm_sve_mask_genf(%arg0: vector<[4]xf32>, %arg1: vector<[4]xf32>) -> vector<[4]xi1> {
    %0 = llvm.fcmp "oeq" %arg0, %arg1 : vector<[4]xf32>
    llvm.return %0 : vector<[4]xi1>
  }
  llvm.func @arm_sve_mask_geni(%arg0: vector<[4]xi32>, %arg1: vector<[4]xi32>) -> vector<[4]xi1> {
    %0 = llvm.icmp "uge" %arg0, %arg1 : vector<[4]xi32>
    llvm.return %0 : vector<[4]xi1>
  }
  llvm.func @arm_sve_abs_diff(%arg0: vector<[4]xi32>, %arg1: vector<[4]xi32>) -> vector<[4]xi32> {
    %0 = llvm.sub %arg0, %arg0 : vector<[4]xi32>
    %1 = llvm.icmp "sge" %arg0, %arg1 : vector<[4]xi32>
    %2 = llvm.icmp "slt" %arg0, %arg1 : vector<[4]xi32>
    %3 = "arm_sve.intr.sub"(%1, %arg0, %arg1) : (vector<[4]xi1>, vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    %4 = "arm_sve.intr.sub"(%2, %arg1, %arg0) : (vector<[4]xi1>, vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    %5 = "arm_sve.intr.add"(%1, %0, %3) : (vector<[4]xi1>, vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    %6 = "arm_sve.intr.add"(%2, %5, %4) : (vector<[4]xi1>, vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    llvm.return %6 : vector<[4]xi32>
  }
  llvm.func @memcopy(%arg0: !llvm.ptr, %arg1: !llvm.ptr, %arg2: i64, %arg3: i64, %arg4: i64, %arg5: !llvm.ptr, %arg6: !llvm.ptr, %arg7: i64, %arg8: i64, %arg9: i64, %arg10: i64) {
    %0 = llvm.mlir.undef : !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>
    %1 = llvm.insertvalue %arg0, %0[0] : !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)> 
    %2 = llvm.insertvalue %arg1, %1[1] : !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)> 
    %3 = llvm.insertvalue %arg2, %2[2] : !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)> 
    %4 = llvm.insertvalue %arg3, %3[3, 0] : !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)> 
    %5 = llvm.insertvalue %arg4, %4[4, 0] : !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)> 
    %6 = llvm.mlir.undef : !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>
    %7 = llvm.insertvalue %arg5, %6[0] : !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)> 
    %8 = llvm.insertvalue %arg6, %7[1] : !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)> 
    %9 = llvm.insertvalue %arg7, %8[2] : !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)> 
    %10 = llvm.insertvalue %arg8, %9[3, 0] : !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)> 
    %11 = llvm.insertvalue %arg9, %10[4, 0] : !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)> 
    %12 = llvm.mlir.constant(0 : index) : i64
    %13 = llvm.mlir.constant(4 : index) : i64
    %14 = "llvm.intr.vscale"() : () -> i64
    %15 = llvm.mul %14, %13 : i64
    llvm.br ^bb1(%12 : i64)
  ^bb1(%16: i64):  // 2 preds: ^bb0, ^bb2
    %17 = llvm.icmp "slt" %16, %arg10 : i64
    llvm.cond_br %17, ^bb2, ^bb3
  ^bb2:  // pred: ^bb1
    %18 = llvm.extractvalue %5[1] : !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)> 
    %19 = llvm.getelementptr %18[%16] : (!llvm.ptr, i64) -> !llvm.ptr, f32
    %20 = llvm.load %19 : !llvm.ptr -> vector<[4]xf32>
    %21 = llvm.extractvalue %11[1] : !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)> 
    %22 = llvm.getelementptr %21[%16] : (!llvm.ptr, i64) -> !llvm.ptr, f32
    llvm.store %20, %22 : vector<[4]xf32>, !llvm.ptr
    %23 = llvm.add %16, %15 : i64
    llvm.br ^bb1(%23 : i64)
  ^bb3:  // pred: ^bb1
    llvm.return
  }
  llvm.func @get_vector_scale() -> i64 {
    %0 = "llvm.intr.vscale"() : () -> i64
    llvm.return %0 : i64
  }
  llvm.func @arm_sve_convert_from_svbool(%arg0: vector<[16]xi1>) {
    %0 = "arm_sve.intr.convert.from.svbool"(%arg0) : (vector<[16]xi1>) -> vector<[8]xi1>
    %1 = "arm_sve.intr.convert.from.svbool"(%arg0) : (vector<[16]xi1>) -> vector<[4]xi1>
    %2 = "arm_sve.intr.convert.from.svbool"(%arg0) : (vector<[16]xi1>) -> vector<[2]xi1>
    %3 = "arm_sve.intr.convert.from.svbool"(%arg0) : (vector<[16]xi1>) -> vector<[1]xi1>
    llvm.return
  }
  llvm.func @arm_sve_convert_to_svbool(%arg0: vector<[8]xi1>, %arg1: vector<[4]xi1>, %arg2: vector<[2]xi1>, %arg3: vector<[1]xi1>) {
    %0 = "arm_sve.intr.convert.to.svbool"(%arg0) : (vector<[8]xi1>) -> vector<[16]xi1>
    %1 = "arm_sve.intr.convert.to.svbool"(%arg1) : (vector<[4]xi1>) -> vector<[16]xi1>
    %2 = "arm_sve.intr.convert.to.svbool"(%arg2) : (vector<[2]xi1>) -> vector<[16]xi1>
    %3 = "arm_sve.intr.convert.to.svbool"(%arg3) : (vector<[1]xi1>) -> vector<[16]xi1>
    llvm.return
  }
  llvm.func @arm_sve_zip_x2(%arg0: vector<[16]xi8>, %arg1: vector<[8]xi16>, %arg2: vector<[4]xi32>, %arg3: vector<[2]xi64>) {
    %0 = "arm_sve.intr.zip.x2"(%arg0, %arg0) : (vector<[16]xi8>, vector<[16]xi8>) -> !llvm.struct<(vector<[16]xi8>, vector<[16]xi8>)>
    %1 = "arm_sve.intr.zip.x2"(%arg1, %arg1) : (vector<[8]xi16>, vector<[8]xi16>) -> !llvm.struct<(vector<[8]xi16>, vector<[8]xi16>)>
    %2 = "arm_sve.intr.zip.x2"(%arg2, %arg2) : (vector<[4]xi32>, vector<[4]xi32>) -> !llvm.struct<(vector<[4]xi32>, vector<[4]xi32>)>
    %3 = "arm_sve.intr.zip.x2"(%arg3, %arg3) : (vector<[2]xi64>, vector<[2]xi64>) -> !llvm.struct<(vector<[2]xi64>, vector<[2]xi64>)>
    llvm.return
  }
  llvm.func @arm_sve_zip_x4(%arg0: vector<[16]xi8>, %arg1: vector<[8]xi16>, %arg2: vector<[4]xi32>, %arg3: vector<[2]xi64>) {
    %0 = "arm_sve.intr.zip.x4"(%arg0, %arg0, %arg0, %arg0) : (vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi8>) -> !llvm.struct<(vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi8>)>
    %1 = "arm_sve.intr.zip.x4"(%arg1, %arg1, %arg1, %arg1) : (vector<[8]xi16>, vector<[8]xi16>, vector<[8]xi16>, vector<[8]xi16>) -> !llvm.struct<(vector<[8]xi16>, vector<[8]xi16>, vector<[8]xi16>, vector<[8]xi16>)>
    %2 = "arm_sve.intr.zip.x4"(%arg2, %arg2, %arg2, %arg2) : (vector<[4]xi32>, vector<[4]xi32>, vector<[4]xi32>, vector<[4]xi32>) -> !llvm.struct<(vector<[4]xi32>, vector<[4]xi32>, vector<[4]xi32>, vector<[4]xi32>)>
    %3 = "arm_sve.intr.zip.x4"(%arg3, %arg3, %arg3, %arg3) : (vector<[2]xi64>, vector<[2]xi64>, vector<[2]xi64>, vector<[2]xi64>) -> !llvm.struct<(vector<[2]xi64>, vector<[2]xi64>, vector<[2]xi64>, vector<[2]xi64>)>
    llvm.return
  }
  llvm.func @arm_sve_whilelt(%arg0: i64, %arg1: i64) {
    %0 = "arm_sve.intr.whilelt"(%arg0, %arg1) : (i64, i64) -> vector<[2]xi1>
    %1 = "arm_sve.intr.whilelt"(%arg0, %arg1) : (i64, i64) -> vector<[4]xi1>
    %2 = "arm_sve.intr.whilelt"(%arg0, %arg1) : (i64, i64) -> vector<[8]xi1>
    %3 = "arm_sve.intr.whilelt"(%arg0, %arg1) : (i64, i64) -> vector<[16]xi1>
    llvm.return
  }
  llvm.func @arm_sve_psel(%arg0: vector<[16]xi1>, %arg1: vector<[2]xi1>, %arg2: vector<[4]xi1>, %arg3: vector<[8]xi1>, %arg4: vector<[16]xi1>, %arg5: i32) {
    %0 = "arm_sve.intr.psel"(%arg0, %arg1, %arg5) : (vector<[16]xi1>, vector<[2]xi1>, i32) -> vector<[16]xi1>
    %1 = "arm_sve.intr.psel"(%arg0, %arg2, %arg5) : (vector<[16]xi1>, vector<[4]xi1>, i32) -> vector<[16]xi1>
    %2 = "arm_sve.intr.psel"(%arg0, %arg3, %arg5) : (vector<[16]xi1>, vector<[8]xi1>, i32) -> vector<[16]xi1>
    %3 = "arm_sve.intr.psel"(%arg0, %arg4, %arg5) : (vector<[16]xi1>, vector<[16]xi1>, i32) -> vector<[16]xi1>
    llvm.return
  }
  llvm.func @arm_sve_dupq_lane(%arg0: vector<[16]xi8>, %arg1: vector<[8]xi16>, %arg2: vector<[8]xf16>, %arg3: vector<[8]xbf16>, %arg4: vector<[4]xi32>, %arg5: vector<[4]xf32>, %arg6: vector<[2]xi64>, %arg7: vector<[2]xf64>) {
    %0 = "arm_sve.intr.dupq_lane"(%arg0) <{lane = 0 : i64}> : (vector<[16]xi8>) -> vector<[16]xi8>
    %1 = "arm_sve.intr.dupq_lane"(%arg1) <{lane = 1 : i64}> : (vector<[8]xi16>) -> vector<[8]xi16>
    %2 = "arm_sve.intr.dupq_lane"(%arg2) <{lane = 2 : i64}> : (vector<[8]xf16>) -> vector<[8]xf16>
    %3 = "arm_sve.intr.dupq_lane"(%arg3) <{lane = 3 : i64}> : (vector<[8]xbf16>) -> vector<[8]xbf16>
    %4 = "arm_sve.intr.dupq_lane"(%arg4) <{lane = 4 : i64}> : (vector<[4]xi32>) -> vector<[4]xi32>
    %5 = "arm_sve.intr.dupq_lane"(%arg5) <{lane = 5 : i64}> : (vector<[4]xf32>) -> vector<[4]xf32>
    %6 = "arm_sve.intr.dupq_lane"(%arg6) <{lane = 6 : i64}> : (vector<[2]xi64>) -> vector<[2]xi64>
    %7 = "arm_sve.intr.dupq_lane"(%arg7) <{lane = 7 : i64}> : (vector<[2]xf64>) -> vector<[2]xf64>
    llvm.return
  }
}

"#,
            generic: r#""builtin.module"() ({
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<[4]xi32> (vector<[16]xi8>, vector<[16]xi8>, vector<[4]xi32>)>, linkage = #llvm.linkage<external>, sym_name = "arm_sve_sdot", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg79: vector<[16]xi8>, %arg80: vector<[16]xi8>, %arg81: vector<[4]xi32>):
    %84 = "arm_sve.intr.sdot"(%arg81, %arg79, %arg80) : (vector<[4]xi32>, vector<[16]xi8>, vector<[16]xi8>) -> vector<[4]xi32>
    "llvm.return"(%84) : (vector<[4]xi32>) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<[4]xi32> (vector<[16]xi8>, vector<[16]xi8>, vector<[4]xi32>)>, linkage = #llvm.linkage<external>, sym_name = "arm_sve_smmla", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg76: vector<[16]xi8>, %arg77: vector<[16]xi8>, %arg78: vector<[4]xi32>):
    %83 = "arm_sve.intr.smmla"(%arg78, %arg76, %arg77) : (vector<[4]xi32>, vector<[16]xi8>, vector<[16]xi8>) -> vector<[4]xi32>
    "llvm.return"(%83) : (vector<[4]xi32>) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<[4]xi32> (vector<[16]xi8>, vector<[16]xi8>, vector<[4]xi32>)>, linkage = #llvm.linkage<external>, sym_name = "arm_sve_udot", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg73: vector<[16]xi8>, %arg74: vector<[16]xi8>, %arg75: vector<[4]xi32>):
    %82 = "arm_sve.intr.udot"(%arg75, %arg73, %arg74) : (vector<[4]xi32>, vector<[16]xi8>, vector<[16]xi8>) -> vector<[4]xi32>
    "llvm.return"(%82) : (vector<[4]xi32>) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<[4]xi32> (vector<[16]xi8>, vector<[16]xi8>, vector<[4]xi32>)>, linkage = #llvm.linkage<external>, sym_name = "arm_sve_ummla", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg70: vector<[16]xi8>, %arg71: vector<[16]xi8>, %arg72: vector<[4]xi32>):
    %81 = "arm_sve.intr.ummla"(%arg72, %arg70, %arg71) : (vector<[4]xi32>, vector<[16]xi8>, vector<[16]xi8>) -> vector<[4]xi32>
    "llvm.return"(%81) : (vector<[4]xi32>) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<[4]xi32> (vector<[16]xi8>, vector<[16]xi8>, vector<[4]xi32>)>, linkage = #llvm.linkage<external>, sym_name = "arm_sve_usmmla", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg67: vector<[16]xi8>, %arg68: vector<[16]xi8>, %arg69: vector<[4]xi32>):
    %80 = "arm_sve.intr.usmmla"(%arg69, %arg67, %arg68) : (vector<[4]xi32>, vector<[16]xi8>, vector<[16]xi8>) -> vector<[4]xi32>
    "llvm.return"(%80) : (vector<[4]xi32>) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<[4]xf32> (vector<[8]xbf16>, vector<[8]xbf16>, vector<[4]xf32>)>, linkage = #llvm.linkage<external>, sym_name = "arm_sve_bfmmla", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg64: vector<[8]xbf16>, %arg65: vector<[8]xbf16>, %arg66: vector<[4]xf32>):
    %79 = "arm_sve.intr.bfmmla"(%arg66, %arg64, %arg65) : (vector<[4]xf32>, vector<[8]xbf16>, vector<[8]xbf16>) -> vector<[4]xf32>
    "llvm.return"(%79) : (vector<[4]xf32>) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<[4]xi32> (vector<[4]xi32>, vector<[4]xi32>, vector<[4]xi32>)>, linkage = #llvm.linkage<external>, sym_name = "arm_sve_arithi", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg61: vector<[4]xi32>, %arg62: vector<[4]xi32>, %arg63: vector<[4]xi32>):
    %77 = "llvm.mul"(%arg61, %arg62) <{overflowFlags = 0 : i32}> : (vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    %78 = "llvm.add"(%77, %arg63) <{overflowFlags = 0 : i32}> : (vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    "llvm.return"(%78) : (vector<[4]xi32>) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<[4]xf32> (vector<[4]xf32>, vector<[4]xf32>, vector<[4]xf32>)>, linkage = #llvm.linkage<external>, sym_name = "arm_sve_arithf", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg58: vector<[4]xf32>, %arg59: vector<[4]xf32>, %arg60: vector<[4]xf32>):
    %75 = "llvm.fmul"(%arg58, %arg59) <{fastmathFlags = #llvm.fastmath<none>}> : (vector<[4]xf32>, vector<[4]xf32>) -> vector<[4]xf32>
    %76 = "llvm.fadd"(%75, %arg60) <{fastmathFlags = #llvm.fastmath<none>}> : (vector<[4]xf32>, vector<[4]xf32>) -> vector<[4]xf32>
    "llvm.return"(%76) : (vector<[4]xf32>) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<[4]xi32> (vector<[4]xi32>, vector<[4]xi32>, vector<[4]xi32>, vector<[4]xi32>, vector<[4]xi32>, vector<[4]xi1>)>, linkage = #llvm.linkage<external>, sym_name = "arm_sve_arithi_masked", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg52: vector<[4]xi32>, %arg53: vector<[4]xi32>, %arg54: vector<[4]xi32>, %arg55: vector<[4]xi32>, %arg56: vector<[4]xi32>, %arg57: vector<[4]xi1>):
    %70 = "arm_sve.intr.add"(%arg57, %arg52, %arg53) : (vector<[4]xi1>, vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    %71 = "arm_sve.intr.sub"(%arg57, %70, %arg53) : (vector<[4]xi1>, vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    %72 = "arm_sve.intr.mul"(%arg57, %71, %arg55) : (vector<[4]xi1>, vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    %73 = "arm_sve.intr.sdiv"(%arg57, %72, %arg56) : (vector<[4]xi1>, vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    %74 = "arm_sve.intr.udiv"(%arg57, %73, %arg56) : (vector<[4]xi1>, vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    "llvm.return"(%74) : (vector<[4]xi32>) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<[4]xf32> (vector<[4]xf32>, vector<[4]xf32>, vector<[4]xf32>, vector<[4]xf32>, vector<[4]xf32>, vector<[4]xi1>)>, linkage = #llvm.linkage<external>, sym_name = "arm_sve_arithf_masked", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg46: vector<[4]xf32>, %arg47: vector<[4]xf32>, %arg48: vector<[4]xf32>, %arg49: vector<[4]xf32>, %arg50: vector<[4]xf32>, %arg51: vector<[4]xi1>):
    %66 = "arm_sve.intr.fadd"(%arg51, %arg46, %arg47) : (vector<[4]xi1>, vector<[4]xf32>, vector<[4]xf32>) -> vector<[4]xf32>
    %67 = "arm_sve.intr.fsub"(%arg51, %66, %arg48) : (vector<[4]xi1>, vector<[4]xf32>, vector<[4]xf32>) -> vector<[4]xf32>
    %68 = "arm_sve.intr.fmul"(%arg51, %67, %arg49) : (vector<[4]xi1>, vector<[4]xf32>, vector<[4]xf32>) -> vector<[4]xf32>
    %69 = "arm_sve.intr.fdiv"(%arg51, %68, %arg50) : (vector<[4]xi1>, vector<[4]xf32>, vector<[4]xf32>) -> vector<[4]xf32>
    "llvm.return"(%69) : (vector<[4]xf32>) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<[4]xi1> (vector<[4]xf32>, vector<[4]xf32>)>, linkage = #llvm.linkage<external>, sym_name = "arm_sve_mask_genf", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg44: vector<[4]xf32>, %arg45: vector<[4]xf32>):
    %65 = "llvm.fcmp"(%arg44, %arg45) <{fastmathFlags = #llvm.fastmath<none>, predicate = 1 : i64}> : (vector<[4]xf32>, vector<[4]xf32>) -> vector<[4]xi1>
    "llvm.return"(%65) : (vector<[4]xi1>) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<[4]xi1> (vector<[4]xi32>, vector<[4]xi32>)>, linkage = #llvm.linkage<external>, sym_name = "arm_sve_mask_geni", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg42: vector<[4]xi32>, %arg43: vector<[4]xi32>):
    %64 = "llvm.icmp"(%arg42, %arg43) <{predicate = 9 : i64}> : (vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi1>
    "llvm.return"(%64) : (vector<[4]xi1>) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<vector<[4]xi32> (vector<[4]xi32>, vector<[4]xi32>)>, linkage = #llvm.linkage<external>, sym_name = "arm_sve_abs_diff", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg40: vector<[4]xi32>, %arg41: vector<[4]xi32>):
    %57 = "llvm.sub"(%arg40, %arg40) <{overflowFlags = 0 : i32}> : (vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    %58 = "llvm.icmp"(%arg40, %arg41) <{predicate = 5 : i64}> : (vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi1>
    %59 = "llvm.icmp"(%arg40, %arg41) <{predicate = 2 : i64}> : (vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi1>
    %60 = "arm_sve.intr.sub"(%58, %arg40, %arg41) : (vector<[4]xi1>, vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    %61 = "arm_sve.intr.sub"(%59, %arg41, %arg40) : (vector<[4]xi1>, vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    %62 = "arm_sve.intr.add"(%58, %57, %60) : (vector<[4]xi1>, vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    %63 = "arm_sve.intr.add"(%59, %62, %61) : (vector<[4]xi1>, vector<[4]xi32>, vector<[4]xi32>) -> vector<[4]xi32>
    "llvm.return"(%63) : (vector<[4]xi32>) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (ptr, ptr, i64, i64, i64, ptr, ptr, i64, i64, i64, i64)>, linkage = #llvm.linkage<external>, sym_name = "memcopy", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg29: !llvm.ptr, %arg30: !llvm.ptr, %arg31: i64, %arg32: i64, %arg33: i64, %arg34: !llvm.ptr, %arg35: !llvm.ptr, %arg36: i64, %arg37: i64, %arg38: i64, %arg39: i64):
    %33 = "llvm.mlir.undef"() : () -> !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>
    %34 = "llvm.insertvalue"(%33, %arg29) <{position = array<i64: 0>}> : (!llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>, !llvm.ptr) -> !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>
    %35 = "llvm.insertvalue"(%34, %arg30) <{position = array<i64: 1>}> : (!llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>, !llvm.ptr) -> !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>
    %36 = "llvm.insertvalue"(%35, %arg31) <{position = array<i64: 2>}> : (!llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>, i64) -> !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>
    %37 = "llvm.insertvalue"(%36, %arg32) <{position = array<i64: 3, 0>}> : (!llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>, i64) -> !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>
    %38 = "llvm.insertvalue"(%37, %arg33) <{position = array<i64: 4, 0>}> : (!llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>, i64) -> !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>
    %39 = "llvm.mlir.undef"() : () -> !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>
    %40 = "llvm.insertvalue"(%39, %arg34) <{position = array<i64: 0>}> : (!llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>, !llvm.ptr) -> !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>
    %41 = "llvm.insertvalue"(%40, %arg35) <{position = array<i64: 1>}> : (!llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>, !llvm.ptr) -> !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>
    %42 = "llvm.insertvalue"(%41, %arg36) <{position = array<i64: 2>}> : (!llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>, i64) -> !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>
    %43 = "llvm.insertvalue"(%42, %arg37) <{position = array<i64: 3, 0>}> : (!llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>, i64) -> !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>
    %44 = "llvm.insertvalue"(%43, %arg38) <{position = array<i64: 4, 0>}> : (!llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>, i64) -> !llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>
    %45 = "llvm.mlir.constant"() <{value = 0 : index}> : () -> i64
    %46 = "llvm.mlir.constant"() <{value = 4 : index}> : () -> i64
    %47 = "llvm.intr.vscale"() : () -> i64
    %48 = "llvm.mul"(%47, %46) <{overflowFlags = 0 : i32}> : (i64, i64) -> i64
    "llvm.br"(%45)[^bb1] : (i64) -> ()
  ^bb1(%49: i64):  // 2 preds: ^bb0, ^bb2
    %50 = "llvm.icmp"(%49, %arg39) <{predicate = 2 : i64}> : (i64, i64) -> i1
    "llvm.cond_br"(%50)[^bb2, ^bb3] <{operandSegmentSizes = array<i32: 1, 0, 0>}> : (i1) -> ()
  ^bb2:  // pred: ^bb1
    %51 = "llvm.extractvalue"(%38) <{position = array<i64: 1>}> : (!llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>) -> !llvm.ptr
    %52 = "llvm.getelementptr"(%51, %49) <{elem_type = f32, noWrapFlags = 0 : i32, rawConstantIndices = array<i32: -2147483648>}> : (!llvm.ptr, i64) -> !llvm.ptr
    %53 = "llvm.load"(%52) <{ordering = 0 : i64}> : (!llvm.ptr) -> vector<[4]xf32>
    %54 = "llvm.extractvalue"(%44) <{position = array<i64: 1>}> : (!llvm.struct<(ptr, ptr, i64, array<1 x i64>, array<1 x i64>)>) -> !llvm.ptr
    %55 = "llvm.getelementptr"(%54, %49) <{elem_type = f32, noWrapFlags = 0 : i32, rawConstantIndices = array<i32: -2147483648>}> : (!llvm.ptr, i64) -> !llvm.ptr
    "llvm.store"(%53, %55) <{ordering = 0 : i64}> : (vector<[4]xf32>, !llvm.ptr) -> ()
    %56 = "llvm.add"(%49, %48) <{overflowFlags = 0 : i32}> : (i64, i64) -> i64
    "llvm.br"(%56)[^bb1] : (i64) -> ()
  ^bb3:  // pred: ^bb1
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<i64 ()>, linkage = #llvm.linkage<external>, sym_name = "get_vector_scale", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
    %32 = "llvm.intr.vscale"() : () -> i64
    "llvm.return"(%32) : (i64) -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (vector<[16]xi1>)>, linkage = #llvm.linkage<external>, sym_name = "arm_sve_convert_from_svbool", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg28: vector<[16]xi1>):
    %28 = "arm_sve.intr.convert.from.svbool"(%arg28) : (vector<[16]xi1>) -> vector<[8]xi1>
    %29 = "arm_sve.intr.convert.from.svbool"(%arg28) : (vector<[16]xi1>) -> vector<[4]xi1>
    %30 = "arm_sve.intr.convert.from.svbool"(%arg28) : (vector<[16]xi1>) -> vector<[2]xi1>
    %31 = "arm_sve.intr.convert.from.svbool"(%arg28) : (vector<[16]xi1>) -> vector<[1]xi1>
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (vector<[8]xi1>, vector<[4]xi1>, vector<[2]xi1>, vector<[1]xi1>)>, linkage = #llvm.linkage<external>, sym_name = "arm_sve_convert_to_svbool", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg24: vector<[8]xi1>, %arg25: vector<[4]xi1>, %arg26: vector<[2]xi1>, %arg27: vector<[1]xi1>):
    %24 = "arm_sve.intr.convert.to.svbool"(%arg24) : (vector<[8]xi1>) -> vector<[16]xi1>
    %25 = "arm_sve.intr.convert.to.svbool"(%arg25) : (vector<[4]xi1>) -> vector<[16]xi1>
    %26 = "arm_sve.intr.convert.to.svbool"(%arg26) : (vector<[2]xi1>) -> vector<[16]xi1>
    %27 = "arm_sve.intr.convert.to.svbool"(%arg27) : (vector<[1]xi1>) -> vector<[16]xi1>
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (vector<[16]xi8>, vector<[8]xi16>, vector<[4]xi32>, vector<[2]xi64>)>, linkage = #llvm.linkage<external>, sym_name = "arm_sve_zip_x2", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg20: vector<[16]xi8>, %arg21: vector<[8]xi16>, %arg22: vector<[4]xi32>, %arg23: vector<[2]xi64>):
    %20 = "arm_sve.intr.zip.x2"(%arg20, %arg20) : (vector<[16]xi8>, vector<[16]xi8>) -> !llvm.struct<(vector<[16]xi8>, vector<[16]xi8>)>
    %21 = "arm_sve.intr.zip.x2"(%arg21, %arg21) : (vector<[8]xi16>, vector<[8]xi16>) -> !llvm.struct<(vector<[8]xi16>, vector<[8]xi16>)>
    %22 = "arm_sve.intr.zip.x2"(%arg22, %arg22) : (vector<[4]xi32>, vector<[4]xi32>) -> !llvm.struct<(vector<[4]xi32>, vector<[4]xi32>)>
    %23 = "arm_sve.intr.zip.x2"(%arg23, %arg23) : (vector<[2]xi64>, vector<[2]xi64>) -> !llvm.struct<(vector<[2]xi64>, vector<[2]xi64>)>
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (vector<[16]xi8>, vector<[8]xi16>, vector<[4]xi32>, vector<[2]xi64>)>, linkage = #llvm.linkage<external>, sym_name = "arm_sve_zip_x4", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg16: vector<[16]xi8>, %arg17: vector<[8]xi16>, %arg18: vector<[4]xi32>, %arg19: vector<[2]xi64>):
    %16 = "arm_sve.intr.zip.x4"(%arg16, %arg16, %arg16, %arg16) : (vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi8>) -> !llvm.struct<(vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi8>)>
    %17 = "arm_sve.intr.zip.x4"(%arg17, %arg17, %arg17, %arg17) : (vector<[8]xi16>, vector<[8]xi16>, vector<[8]xi16>, vector<[8]xi16>) -> !llvm.struct<(vector<[8]xi16>, vector<[8]xi16>, vector<[8]xi16>, vector<[8]xi16>)>
    %18 = "arm_sve.intr.zip.x4"(%arg18, %arg18, %arg18, %arg18) : (vector<[4]xi32>, vector<[4]xi32>, vector<[4]xi32>, vector<[4]xi32>) -> !llvm.struct<(vector<[4]xi32>, vector<[4]xi32>, vector<[4]xi32>, vector<[4]xi32>)>
    %19 = "arm_sve.intr.zip.x4"(%arg19, %arg19, %arg19, %arg19) : (vector<[2]xi64>, vector<[2]xi64>, vector<[2]xi64>, vector<[2]xi64>) -> !llvm.struct<(vector<[2]xi64>, vector<[2]xi64>, vector<[2]xi64>, vector<[2]xi64>)>
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (i64, i64)>, linkage = #llvm.linkage<external>, sym_name = "arm_sve_whilelt", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg14: i64, %arg15: i64):
    %12 = "arm_sve.intr.whilelt"(%arg14, %arg15) : (i64, i64) -> vector<[2]xi1>
    %13 = "arm_sve.intr.whilelt"(%arg14, %arg15) : (i64, i64) -> vector<[4]xi1>
    %14 = "arm_sve.intr.whilelt"(%arg14, %arg15) : (i64, i64) -> vector<[8]xi1>
    %15 = "arm_sve.intr.whilelt"(%arg14, %arg15) : (i64, i64) -> vector<[16]xi1>
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (vector<[16]xi1>, vector<[2]xi1>, vector<[4]xi1>, vector<[8]xi1>, vector<[16]xi1>, i32)>, linkage = #llvm.linkage<external>, sym_name = "arm_sve_psel", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg8: vector<[16]xi1>, %arg9: vector<[2]xi1>, %arg10: vector<[4]xi1>, %arg11: vector<[8]xi1>, %arg12: vector<[16]xi1>, %arg13: i32):
    %8 = "arm_sve.intr.psel"(%arg8, %arg9, %arg13) : (vector<[16]xi1>, vector<[2]xi1>, i32) -> vector<[16]xi1>
    %9 = "arm_sve.intr.psel"(%arg8, %arg10, %arg13) : (vector<[16]xi1>, vector<[4]xi1>, i32) -> vector<[16]xi1>
    %10 = "arm_sve.intr.psel"(%arg8, %arg11, %arg13) : (vector<[16]xi1>, vector<[8]xi1>, i32) -> vector<[16]xi1>
    %11 = "arm_sve.intr.psel"(%arg8, %arg12, %arg13) : (vector<[16]xi1>, vector<[16]xi1>, i32) -> vector<[16]xi1>
    "llvm.return"() : () -> ()
  }) : () -> ()
  "llvm.func"() <{CConv = #llvm.cconv<ccc>, function_type = !llvm.func<void (vector<[16]xi8>, vector<[8]xi16>, vector<[8]xf16>, vector<[8]xbf16>, vector<[4]xi32>, vector<[4]xf32>, vector<[2]xi64>, vector<[2]xf64>)>, linkage = #llvm.linkage<external>, sym_name = "arm_sve_dupq_lane", unnamed_addr = 0 : i64, visibility_ = 0 : i64}> ({
  ^bb0(%arg0: vector<[16]xi8>, %arg1: vector<[8]xi16>, %arg2: vector<[8]xf16>, %arg3: vector<[8]xbf16>, %arg4: vector<[4]xi32>, %arg5: vector<[4]xf32>, %arg6: vector<[2]xi64>, %arg7: vector<[2]xf64>):
    %0 = "arm_sve.intr.dupq_lane"(%arg0) <{lane = 0 : i64}> : (vector<[16]xi8>) -> vector<[16]xi8>
    %1 = "arm_sve.intr.dupq_lane"(%arg1) <{lane = 1 : i64}> : (vector<[8]xi16>) -> vector<[8]xi16>
    %2 = "arm_sve.intr.dupq_lane"(%arg2) <{lane = 2 : i64}> : (vector<[8]xf16>) -> vector<[8]xf16>
    %3 = "arm_sve.intr.dupq_lane"(%arg3) <{lane = 3 : i64}> : (vector<[8]xbf16>) -> vector<[8]xbf16>
    %4 = "arm_sve.intr.dupq_lane"(%arg4) <{lane = 4 : i64}> : (vector<[4]xi32>) -> vector<[4]xi32>
    %5 = "arm_sve.intr.dupq_lane"(%arg5) <{lane = 5 : i64}> : (vector<[4]xf32>) -> vector<[4]xf32>
    %6 = "arm_sve.intr.dupq_lane"(%arg6) <{lane = 6 : i64}> : (vector<[2]xi64>) -> vector<[2]xi64>
    %7 = "arm_sve.intr.dupq_lane"(%arg7) <{lane = 7 : i64}> : (vector<[2]xf64>) -> vector<[2]xf64>
    "llvm.return"() : () -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept arm_sve_dialect_cover_1 {
            input: r#"// DEFINE: %{compile} = mlir-opt %s \
// DEFINE:   --convert-vector-to-scf --convert-scf-to-cf  --convert-vector-to-llvm='enable-arm-sve enable-arm-i8mm' \
// DEFINE:   --expand-strided-metadata --convert-to-llvm --finalize-memref-to-llvm  \
// DEFINE:   --lower-affine --convert-arith-to-llvm --reconcile-unrealized-casts \
// DEFINE: -o %t

// DEFINE: %{entry_point} = main

// DEFINE: %{run} = %mcr_aarch64_cmd %t -e %{entry_point} -entry-point-result=void  --march=aarch64 --mattr="+sve,+i8mm" \
// DEFINE:    -shared-libs=%mlir_runner_utils,%mlir_c_runner_utils,%native_mlir_arm_runner_utils


#packed_maps = [
  affine_map<(m, n, k) -> (m, k)>,
  affine_map<(m, n, k) -> (n, k)>,
  affine_map<(m, n, k) -> (m, n)>
]

//
// Test the lowering of `vector.contract` using the `LowerContractionToSVEBFMMLAPattern`
//
// The operation that the `vector.contract` in this test performs is matrix
// multiplication with accumulate
//     OUT = ACC + LHS * RHS
// of two 8-bit integer matrices LHS and RHS, and a 32-bit integer matrix ACC
// into a 32-bit integer matrix OUT. The LHS and RHS can be sign- or zero- extended,
// this test covers all the possible variants.
//
// Tested are calculations as well as that the relevant `ArmSVE` dialect
// operations ('arm_sve.smmla`, arm_sve.ummla`, etc) are emitted.
//
// That pattern above handles (therefore this test prepares) input/output vectors with
// specific shapes:
//   * LHS:      vector<Mx8xi8>
//   * RHS:      vector<[N]x8xi8>
//   * ACC, OUT: vector<Mx[N]xi32>
// Note that the RHS is transposed.
// This data layout makes it efficient to load data into SVE
// registers in the layout expected by FEAT_I8MM instructions.
// Such a `vector.contract` is representative of the code we aim to generate
// by scalable vectorisation of `linalg.mmt4d`.
// See mlir/lib/Dialect/ArmSVE/Transforms/LowerContractToSVEPatterns.cpp
// for more information and rationale about these shapes.
//
// In this specific test we use M == 4 and N == 4
//

// Allocate and initialise a memref containing test data for use as the ACC
// operand. The memref has one dynamic dimension whose extent depends on the
// runtime value of VSCALE.
//
// The input parameter `%in` is a vector that is replicated VSCALE times
// across the columns of the memref.
func.func private @prepareAccTestData(%in: vector<4x4xi32>) -> memref<4x?xi32> {
  %c0 = arith.constant 0 : index
  %c1 = arith.constant 1 : index
  %c4 = arith.constant 4 : index
  %c0_i32 = arith.constant 0 : i32

  %vs = vector.vscale
  %d = arith.muli %c4, %vs : index
  %mem = memref.alloc(%d) : memref<4x?xi32>

  scf.for %j = %c0 to %d step %c4 {
    vector.transfer_write %in, %mem[%c0, %j] {in_bounds = [true, true]} : vector<4x4xi32>, memref<4x?xi32>
  }

  return %mem : memref<4x?xi32>
}

// Allocate and initialise a memref containing test data for use as the LHS
// operand. This function just writes the parameter `%in` into the memref.
// The size of the LHS does not depends on VSCALE.
func.func private @prepareLHSTestData(%in: vector<4x8xi8>) -> memref<4x8xi8> {
  %c0 = arith.constant 0 : index
  %c0_i8 = arith.constant 0 : i8

  %mem = memref.alloc() : memref<4x8xi8>
  vector.transfer_write %in, %mem[%c0, %c0] {in_bounds = [true, true]} : vector<4x8xi8>, memref<4x8xi8>

  return %mem : memref<4x8xi8>
}

// Allocate and initialise a memref containing test data for use as the RHS
// operand. The memref has one dynamic dimension whose extent depends on the
// runtime value of VSCALE.
//
// The input parameter `%in` is a vector that is replicated VSCALE times
// across the rows of the memref.
//
// For convenience, flatten the memref, since the RHS vector is read first as a
// single-dimensional scalable vector and then cast into [N]x8 shape.
func.func private @prepareRHSTestData(%in: vector<4x8xi8>) -> memref<?xi8> {
  %c0 = arith.constant 0 : index
  %c1 = arith.constant 1 : index
  %c4 = arith.constant 4 : index
  %c0_i8 = arith.constant 0 : i8

  %vs = vector.vscale
  %d = arith.muli %c4, %vs : index
  %mem = memref.alloc(%d) : memref<?x8xi8>

  scf.for %i = %c0 to %d step %c4 {
    vector.transfer_write %in, %mem[%i, %c0] {in_bounds = [true, true]} : vector<4x8xi8>, memref<?x8xi8>
  }

  %mem_out = memref.collapse_shape %mem [[0, 1]] : memref<?x8xi8> into memref<?xi8>
  return %mem_out : memref<?xi8>
}

// Test the operation where both LHS and RHS are interpreted as signed, hence
// we ultimately emit and execute the `smmla` instruction.

func.func @test_smmla() attributes {no_inline} {

  %c0 = arith.constant 0 : index
  %c0_i32 = arith.constant 0 : i32
  %c0_i8 = arith.constant 0 : i8

  // Accumulator test data
  %acc_cst = arith.constant dense<[[-44,  20,  44, -46],
                                   [ -8,  25, -34,  26],
                                   [-20, -36,  -3,  39],
                                   [-48, -31, -25, -21]]> : vector<4x4xi32>

  %acc_mem = func.call @prepareAccTestData(%acc_cst) : (vector<4x4xi32>) -> memref<4x?xi32>
  %acc = vector.transfer_read %acc_mem[%c0, %c0], %c0_i32 {in_bounds = [true, true]} : memref<4x?xi32>, vector<4x[4]xi32>

  // LHS test data
  %lhs_cst = arith.constant dense<[[-35, -27, -36, -31,  23, -34,  -8, -33],
                                   [-20,  17, -32, -47,  37,  22,  -7, -21],
                                   [ -7, -35,  20,  -4,  39,  46, -23,  40],
                                   [ 40,  27,  37,  43,  38,  -6,  37,  49]]> : vector<4x8xi8>

  %lhs_mem = func.call @prepareLHSTestData(%lhs_cst) : (vector<4x8xi8>) -> memref<4x8xi8>
  %lhs = vector.transfer_read %lhs_mem[%c0, %c0], %c0_i8 {in_bounds = [true, true]} : memref<4x8xi8>, vector<4x8xi8>

  // RHS test data
  %rhs_cst = arith.constant dense<[[-17, -50,  -1,  48, -13,  22,  39,  33],
                                   [-35, -24,  37, -32,  33,  30, -11, -17],
                                   [-28,  31,   3, -44, -15, -27,  22,  35],
                                   [-23,  39,  48,  26, -23,  32, -39, -38]]> : vector<4x8xi8>

  %rhs_mem = func.call @prepareRHSTestData(%rhs_cst) : (vector<4x8xi8>) -> memref<?xi8>
  %rhs_flat = vector.transfer_read %rhs_mem[%c0], %c0_i8 {in_bounds = [true]} :  memref<?xi8>, vector<[32]xi8>
  %rhs = vector.shape_cast %rhs_flat : vector<[32]xi8> to vector<[4]x8xi8>

  // Matrix multiplication and accumulate with transposed RHS.
  %0 = arith.extsi %lhs : vector<4x8xi8> to vector<4x8xi32>
  %1 = arith.extsi %rhs : vector<[4]x8xi8> to vector<[4]x8xi32>
  %2 = vector.contract {indexing_maps = #packed_maps,
                        iterator_types = ["parallel", "parallel", "reduction"],
                        kind = #vector.kind<add>} %0, %1, %acc
    : vector<4x8xi32>, vector<[4]x8xi32> into vector<4x[4]xi32>

  // Display the result of the multiplication
  vector.print str "Result(SMMLA):\n"
  %u0 = vector.extract %2[0] : vector<[4]xi32> from vector<4x[4]xi32>
  %u1 = vector.extract %2[1] : vector<[4]xi32> from vector<4x[4]xi32>
  %u2 = vector.extract %2[2] : vector<[4]xi32> from vector<4x[4]xi32>
  %u3 = vector.extract %2[3] : vector<[4]xi32> from vector<4x[4]xi32>
  vector.print %u0 : vector<[4]xi32>
  vector.print %u1 : vector<[4]xi32>
  vector.print %u2 : vector<[4]xi32>
  vector.print %u3 : vector<[4]xi32>

  // Deallocate the buffers.
  memref.dealloc %acc_mem : memref<4x?xi32>
  memref.dealloc %lhs_mem : memref<4x8xi8>
  memref.dealloc %rhs_mem : memref<?xi8>

  return
}

// Test the operation where both LHS and RHS are interpreted as unsigned, hence
// we ultimately emit and execute the `ummla` instruction.

func.func @test_ummla() attributes {no_inline} {

  %c0 = arith.constant 0 : index
  %c0_i32 = arith.constant 0 : i32
  %c0_i8 = arith.constant 0 : i8

  // Accumulator test data
  %acc_cst = arith.constant dense<[[16, 16, 48, 40],
                                   [40, 24, 35, 12],
                                   [33, 24, 29, 19],
                                   [28, 13, 33, 18]]> : vector<4x4xi32>

  %acc_mem = func.call @prepareAccTestData(%acc_cst) : (vector<4x4xi32>) -> memref<4x?xi32>
  %acc = vector.transfer_read %acc_mem[%c0, %c0], %c0_i32 {in_bounds = [true, true]} : memref<4x?xi32>, vector<4x[4]xi32>

  // LHS test data
  %lhs_cst = arith.constant dense<[[35, 42, 37, 49, 36, 36, 23, 33],
                                   [39, 34, 33, 45, 43, 10, 44, 47],
                                   [18, 35, 29, 25, 36, 33, 28, 29],
                                   [26, 49, 43, 32, 27, 16, 45, 33]]> : vector<4x8xi8>

  %lhs_mem = func.call @prepareLHSTestData(%lhs_cst) : (vector<4x8xi8>) -> memref<4x8xi8>
  %lhs = vector.transfer_read %lhs_mem[%c0, %c0], %c0_i8 {in_bounds = [true, true]} : memref<4x8xi8>, vector<4x8xi8>

  // RHS test data
  %rhs_cst = arith.constant dense<[[18, 31, 37, 35, 44, 22, 37, 28],
                                   [21, 22, 49, 39, 30, 28, 35, 37],
                                   [21, 47, 39, 35, 23, 43, 24, 49],
                                   [49, 49, 40, 32, 37, 20, 47, 40]]> : vector<4x8xi8>

  %rhs_mem = func.call @prepareRHSTestData(%rhs_cst) : (vector<4x8xi8>) -> memref<?xi8>
  %rhs_flat = vector.transfer_read %rhs_mem[%c0], %c0_i8 {in_bounds = [true]} :  memref<?xi8>, vector<[32]xi8>
  %rhs = vector.shape_cast %rhs_flat : vector<[32]xi8> to vector<[4]x8xi8>

  // Matrix multiplication and accumulate with transposed RHS.
  %0 = arith.extui %lhs : vector<4x8xi8> to vector<4x8xi32>
  %1 = arith.extui %rhs : vector<[4]x8xi8> to vector<[4]x8xi32>
  %2 = vector.contract {indexing_maps = #packed_maps,
                        iterator_types = ["parallel", "parallel", "reduction"],
                        kind = #vector.kind<add>} %0, %1, %acc
    : vector<4x8xi32>, vector<[4]x8xi32> into vector<4x[4]xi32>

  // Display the result of the multiplication
  vector.print str "Result(UMMLA):\n"
  %u0 = vector.extract %2[0] : vector<[4]xi32> from vector<4x[4]xi32>
  %u1 = vector.extract %2[1] : vector<[4]xi32> from vector<4x[4]xi32>
  %u2 = vector.extract %2[2] : vector<[4]xi32> from vector<4x[4]xi32>
  %u3 = vector.extract %2[3] : vector<[4]xi32> from vector<4x[4]xi32>
  vector.print %u0 : vector<[4]xi32>
  vector.print %u1 : vector<[4]xi32>
  vector.print %u2 : vector<[4]xi32>
  vector.print %u3 : vector<[4]xi32>

  // Deallocate the buffers.
  memref.dealloc %acc_mem : memref<4x?xi32>
  memref.dealloc %lhs_mem : memref<4x8xi8>
  memref.dealloc %rhs_mem : memref<?xi8>

  return
}

// Test the operation where LHS is interpreted as unsigned and RHS is
// interpreted as signed, hence we ultimately emit and execute the `usmmla`
// instruction.

func.func @test_usmmla() attributes {no_inline} {

  %c0 = arith.constant 0 : index
  %c0_i32 = arith.constant 0 : i32
  %c0_i8 = arith.constant 0 : i8

  // Accumulator test data
  %acc_cst = arith.constant dense<[[-44,  20,  44, -46],
                                   [ -8,  25, -34,  26],
                                   [-20, -36,  -3,  39],
                                   [-48, -31, -25, -21]]> : vector<4x4xi32>

  %acc_mem = func.call @prepareAccTestData(%acc_cst) : (vector<4x4xi32>) -> memref<4x?xi32>
  %acc = vector.transfer_read %acc_mem[%c0, %c0], %c0_i32 {in_bounds = [true, true]} : memref<4x?xi32>, vector<4x[4]xi32>

  // LHS test data
  %lhs_cst = arith.constant dense<[[153, 161,  24, 157, 211, 154,  52,  27],
                                   [168,  77, 136, 124, 249,  28,  13, 122],
                                   [ 97,  82, 181,  39,  53,  25,  80, 240],
                                   [184, 227, 106, 165, 126, 113, 121, 228]]> : vector<4x8xi8>

  %lhs_mem = func.call @prepareLHSTestData(%lhs_cst) : (vector<4x8xi8>) -> memref<4x8xi8>
  %lhs = vector.transfer_read %lhs_mem[%c0, %c0], %c0_i8 {in_bounds = [true, true]} : memref<4x8xi8>, vector<4x8xi8>

  // RHS test data
  %rhs_cst = arith.constant dense<[[ 40,  27,  37,  43,  38,  -6,  37,  49],
                                   [-17, -50,  -1,  48, -13,  22,  39,  33],
                                   [-35, -24,  37, -32,  33,  30, -11, -17],
                                   [-28,  31,   3, -44, -15, -27,  22,  35]]> : vector<4x8xi8>

  %rhs_mem = func.call @prepareRHSTestData(%rhs_cst) : (vector<4x8xi8>) -> memref<?xi8>
  %rhs_flat = vector.transfer_read %rhs_mem[%c0], %c0_i8 {in_bounds = [true]} :  memref<?xi8>, vector<[32]xi8>
  %rhs = vector.shape_cast %rhs_flat : vector<[32]xi8> to vector<[4]x8xi8>

  // Matrix multiplication and accumulate with transposed RHS.
  %0 = arith.extui %lhs : vector<4x8xi8> to vector<4x8xi32>
  %1 = arith.extsi %rhs : vector<[4]x8xi8> to vector<[4]x8xi32>
  %2 = vector.contract {indexing_maps = #packed_maps,
                        iterator_types = ["parallel", "parallel", "reduction"],
                        kind = #vector.kind<add>} %0, %1, %acc
    : vector<4x8xi32>, vector<[4]x8xi32> into vector<4x[4]xi32>

  // Display the result of the multiplication
  vector.print str "Result(USMMLA):\n"
  %u0 = vector.extract %2[0] : vector<[4]xi32> from vector<4x[4]xi32>
  %u1 = vector.extract %2[1] : vector<[4]xi32> from vector<4x[4]xi32>
  %u2 = vector.extract %2[2] : vector<[4]xi32> from vector<4x[4]xi32>
  %u3 = vector.extract %2[3] : vector<[4]xi32> from vector<4x[4]xi32>
  vector.print %u0 : vector<[4]xi32>
  vector.print %u1 : vector<[4]xi32>
  vector.print %u2 : vector<[4]xi32>
  vector.print %u3 : vector<[4]xi32>

  // Deallocate the buffers.
  memref.dealloc %acc_mem : memref<4x?xi32>
  memref.dealloc %lhs_mem : memref<4x8xi8>
  memref.dealloc %rhs_mem : memref<?xi8>

  return
}

// Test the operation where LHS is interpreted as signed and RHS is interpreted
// as unsigned. In this test we ultimately emit end execute the `usmmla`
// instruction with reversed operands, see `LowerContractToSVEPatterns.cpp`
// for more details.

func.func @test_summla() attributes {no_inline} {

  %c0 = arith.constant 0 : index
  %c0_i32 = arith.constant 0 : i32
  %c0_i8 = arith.constant 0 : i8

  // Accumulator test data
  %acc_cst = arith.constant dense<[[-44,  20,  44, -46],
                                   [ -8,  25, -34,  26],
                                   [-20, -36,  -3,  39],
                                   [-48, -31, -25, -21]]> : vector<4x4xi32>

  %acc_mem = func.call @prepareAccTestData(%acc_cst) : (vector<4x4xi32>) -> memref<4x?xi32>
  %acc = vector.transfer_read %acc_mem[%c0, %c0], %c0_i32 {in_bounds = [true, true]} : memref<4x?xi32>, vector<4x[4]xi32>

  // LHS test data
  %lhs_cst = arith.constant dense<[[-35, -27, -36, -31,  23, -34,  -8, -33],
                                   [-20,  17, -32, -47,  37,  22,  -7, -21],
                                   [ -7, -35,  20,  -4,  39,  46, -23,  40],
                                   [ 40,  27,  37,  43,  38,  -6,  37,  49]]> : vector<4x8xi8>

  %lhs_mem = func.call @prepareLHSTestData(%lhs_cst) : (vector<4x8xi8>) -> memref<4x8xi8>
  %lhs = vector.transfer_read %lhs_mem[%c0, %c0], %c0_i8 {in_bounds = [true, true]} : memref<4x8xi8>, vector<4x8xi8>

  // RHS test data
  %rhs_cst = arith.constant dense<[[125, 171, 138, 187, 108, 175,  82,  99],
                                   [221,  25, 164,  97, 156, 221, 218, 177],
                                   [171, 160, 219, 191, 144,  45, 161, 210],
                                   [223, 165, 123,  99, 108,  86,  37,  92]]> : vector<4x8xi8>

  %rhs_mem = func.call @prepareRHSTestData(%rhs_cst) : (vector<4x8xi8>) -> memref<?xi8>
  %rhs_flat = vector.transfer_read %rhs_mem[%c0], %c0_i8 {in_bounds = [true]} :  memref<?xi8>, vector<[32]xi8>
  %rhs = vector.shape_cast %rhs_flat : vector<[32]xi8> to vector<[4]x8xi8>

  // Matrix multiplication and accumulate with transposed RHS.
  %0 = arith.extsi %lhs : vector<4x8xi8> to vector<4x8xi32>
  %1 = arith.extui %rhs : vector<[4]x8xi8> to vector<[4]x8xi32>
  %2 = vector.contract {indexing_maps = #packed_maps,
                        iterator_types = ["parallel", "parallel", "reduction"],
                        kind = #vector.kind<add>} %0, %1, %acc
    : vector<4x8xi32>, vector<[4]x8xi32> into vector<4x[4]xi32>

  // Display the result of the multiplication
  vector.print str "Result(SUMMLA (i.e. USMMLA transposed)):\n"
  %u0 = vector.extract %2[0] : vector<[4]xi32> from vector<4x[4]xi32>
  %u1 = vector.extract %2[1] : vector<[4]xi32> from vector<4x[4]xi32>
  %u2 = vector.extract %2[2] : vector<[4]xi32> from vector<4x[4]xi32>
  %u3 = vector.extract %2[3] : vector<[4]xi32> from vector<4x[4]xi32>
  vector.print %u0 : vector<[4]xi32>
  vector.print %u1 : vector<[4]xi32>
  vector.print %u2 : vector<[4]xi32>
  vector.print %u3 : vector<[4]xi32>

  // Deallocate the buffers.
  memref.dealloc %acc_mem : memref<4x?xi32>
  memref.dealloc %lhs_mem : memref<4x8xi8>
  memref.dealloc %rhs_mem : memref<?xi8>

  return
}

// Perform each test with SVE vector lengths 128 bits and 256 bits (i.e. VSCALEs
// 1 and 2, respectively). The vector length is set via the `setArmVLBits`
// function. The effect of setting a different vector length is that the tests
// allocate and operate on different sized buffers (see `prepare<X>TestData`
// functions).

func.func @main() {
  %c128 = arith.constant 128 : i32
  %c256 = arith.constant 256 : i32

  func.call @setArmVLBits(%c128) : (i32) -> ()
  func.call @test_smmla() : () -> ()

  func.call @setArmVLBits(%c256) : (i32) -> ()
  func.call @test_smmla() : () -> ()

  func.call @setArmVLBits(%c128) : (i32) -> ()
  func.call @test_ummla() : () -> ()

  func.call @setArmVLBits(%c256) : (i32) -> ()
  func.call @test_ummla() : () -> ()

  func.call @setArmVLBits(%c128) : (i32) -> ()
  func.call @test_usmmla() : () -> ()

  func.call @setArmVLBits(%c256) : (i32) -> ()
  func.call @test_usmmla() : () -> ()

  func.call @setArmVLBits(%c128) : (i32) -> ()
  func.call @test_summla() : () -> ()

  func.call @setArmVLBits(%c256) : (i32) -> ()
  func.call @test_summla() : () -> ()

  return
}

func.func private @setArmVLBits(%bits : i32)
func.func private @printMemrefI32(%ptr : memref<*xi32>)
"#,
            custom: r#"#map = affine_map<(d0, d1, d2) -> (d0, d2)>
#map1 = affine_map<(d0, d1, d2) -> (d1, d2)>
#map2 = affine_map<(d0, d1, d2) -> (d0, d1)>
module {
  func.func private @prepareAccTestData(%arg0: vector<4x4xi32>) -> memref<4x?xi32> {
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %c4 = arith.constant 4 : index
    %c0_i32 = arith.constant 0 : i32
    %vscale = vector.vscale
    %c4_vscale = arith.muli %c4, %vscale : index
    %alloc = memref.alloc(%c4_vscale) : memref<4x?xi32>
    scf.for %arg1 = %c0 to %c4_vscale step %c4 {
      vector.transfer_write %arg0, %alloc[%c0, %arg1] {in_bounds = [true, true]} : vector<4x4xi32>, memref<4x?xi32>
    }
    return %alloc : memref<4x?xi32>
  }
  func.func private @prepareLHSTestData(%arg0: vector<4x8xi8>) -> memref<4x8xi8> {
    %c0 = arith.constant 0 : index
    %c0_i8 = arith.constant 0 : i8
    %alloc = memref.alloc() : memref<4x8xi8>
    vector.transfer_write %arg0, %alloc[%c0, %c0] {in_bounds = [true, true]} : vector<4x8xi8>, memref<4x8xi8>
    return %alloc : memref<4x8xi8>
  }
  func.func private @prepareRHSTestData(%arg0: vector<4x8xi8>) -> memref<?xi8> {
    %c0 = arith.constant 0 : index
    %c1 = arith.constant 1 : index
    %c4 = arith.constant 4 : index
    %c0_i8 = arith.constant 0 : i8
    %vscale = vector.vscale
    %c4_vscale = arith.muli %c4, %vscale : index
    %alloc = memref.alloc(%c4_vscale) : memref<?x8xi8>
    scf.for %arg1 = %c0 to %c4_vscale step %c4 {
      vector.transfer_write %arg0, %alloc[%arg1, %c0] {in_bounds = [true, true]} : vector<4x8xi8>, memref<?x8xi8>
    }
    %collapse_shape = memref.collapse_shape %alloc [[0, 1]] : memref<?x8xi8> into memref<?xi8>
    return %collapse_shape : memref<?xi8>
  }
  func.func @test_smmla() attributes {no_inline} {
    %c0 = arith.constant 0 : index
    %c0_i32 = arith.constant 0 : i32
    %c0_i8 = arith.constant 0 : i8
    %cst = arith.constant dense<[[-44, 20, 44, -46], [-8, 25, -34, 26], [-20, -36, -3, 39], [-48, -31, -25, -21]]> : vector<4x4xi32>
    %0 = call @prepareAccTestData(%cst) : (vector<4x4xi32>) -> memref<4x?xi32>
    %1 = vector.transfer_read %0[%c0, %c0], %c0_i32 {in_bounds = [true, true]} : memref<4x?xi32>, vector<4x[4]xi32>
    %cst_0 = arith.constant dense<[[-35, -27, -36, -31, 23, -34, -8, -33], [-20, 17, -32, -47, 37, 22, -7, -21], [-7, -35, 20, -4, 39, 46, -23, 40], [40, 27, 37, 43, 38, -6, 37, 49]]> : vector<4x8xi8>
    %2 = call @prepareLHSTestData(%cst_0) : (vector<4x8xi8>) -> memref<4x8xi8>
    %3 = vector.transfer_read %2[%c0, %c0], %c0_i8 {in_bounds = [true, true]} : memref<4x8xi8>, vector<4x8xi8>
    %cst_1 = arith.constant dense<[[-17, -50, -1, 48, -13, 22, 39, 33], [-35, -24, 37, -32, 33, 30, -11, -17], [-28, 31, 3, -44, -15, -27, 22, 35], [-23, 39, 48, 26, -23, 32, -39, -38]]> : vector<4x8xi8>
    %4 = call @prepareRHSTestData(%cst_1) : (vector<4x8xi8>) -> memref<?xi8>
    %5 = vector.transfer_read %4[%c0], %c0_i8 {in_bounds = [true]} : memref<?xi8>, vector<[32]xi8>
    %6 = vector.shape_cast %5 : vector<[32]xi8> to vector<[4]x8xi8>
    %7 = arith.extsi %3 : vector<4x8xi8> to vector<4x8xi32>
    %8 = arith.extsi %6 : vector<[4]x8xi8> to vector<[4]x8xi32>
    %9 = vector.contract {indexing_maps = [#map, #map1, #map2], iterator_types = ["parallel", "parallel", "reduction"], kind = #vector.kind<add>} %7, %8, %1 : vector<4x8xi32>, vector<[4]x8xi32> into vector<4x[4]xi32>
    vector.print str "Result(SMMLA):\0A"
    %10 = vector.extract %9[0] : vector<[4]xi32> from vector<4x[4]xi32>
    %11 = vector.extract %9[1] : vector<[4]xi32> from vector<4x[4]xi32>
    %12 = vector.extract %9[2] : vector<[4]xi32> from vector<4x[4]xi32>
    %13 = vector.extract %9[3] : vector<[4]xi32> from vector<4x[4]xi32>
    vector.print %10 : vector<[4]xi32>
    vector.print %11 : vector<[4]xi32>
    vector.print %12 : vector<[4]xi32>
    vector.print %13 : vector<[4]xi32>
    memref.dealloc %0 : memref<4x?xi32>
    memref.dealloc %2 : memref<4x8xi8>
    memref.dealloc %4 : memref<?xi8>
    return
  }
  func.func @test_ummla() attributes {no_inline} {
    %c0 = arith.constant 0 : index
    %c0_i32 = arith.constant 0 : i32
    %c0_i8 = arith.constant 0 : i8
    %cst = arith.constant dense<[[16, 16, 48, 40], [40, 24, 35, 12], [33, 24, 29, 19], [28, 13, 33, 18]]> : vector<4x4xi32>
    %0 = call @prepareAccTestData(%cst) : (vector<4x4xi32>) -> memref<4x?xi32>
    %1 = vector.transfer_read %0[%c0, %c0], %c0_i32 {in_bounds = [true, true]} : memref<4x?xi32>, vector<4x[4]xi32>
    %cst_0 = arith.constant dense<[[35, 42, 37, 49, 36, 36, 23, 33], [39, 34, 33, 45, 43, 10, 44, 47], [18, 35, 29, 25, 36, 33, 28, 29], [26, 49, 43, 32, 27, 16, 45, 33]]> : vector<4x8xi8>
    %2 = call @prepareLHSTestData(%cst_0) : (vector<4x8xi8>) -> memref<4x8xi8>
    %3 = vector.transfer_read %2[%c0, %c0], %c0_i8 {in_bounds = [true, true]} : memref<4x8xi8>, vector<4x8xi8>
    %cst_1 = arith.constant dense<[[18, 31, 37, 35, 44, 22, 37, 28], [21, 22, 49, 39, 30, 28, 35, 37], [21, 47, 39, 35, 23, 43, 24, 49], [49, 49, 40, 32, 37, 20, 47, 40]]> : vector<4x8xi8>
    %4 = call @prepareRHSTestData(%cst_1) : (vector<4x8xi8>) -> memref<?xi8>
    %5 = vector.transfer_read %4[%c0], %c0_i8 {in_bounds = [true]} : memref<?xi8>, vector<[32]xi8>
    %6 = vector.shape_cast %5 : vector<[32]xi8> to vector<[4]x8xi8>
    %7 = arith.extui %3 : vector<4x8xi8> to vector<4x8xi32>
    %8 = arith.extui %6 : vector<[4]x8xi8> to vector<[4]x8xi32>
    %9 = vector.contract {indexing_maps = [#map, #map1, #map2], iterator_types = ["parallel", "parallel", "reduction"], kind = #vector.kind<add>} %7, %8, %1 : vector<4x8xi32>, vector<[4]x8xi32> into vector<4x[4]xi32>
    vector.print str "Result(UMMLA):\0A"
    %10 = vector.extract %9[0] : vector<[4]xi32> from vector<4x[4]xi32>
    %11 = vector.extract %9[1] : vector<[4]xi32> from vector<4x[4]xi32>
    %12 = vector.extract %9[2] : vector<[4]xi32> from vector<4x[4]xi32>
    %13 = vector.extract %9[3] : vector<[4]xi32> from vector<4x[4]xi32>
    vector.print %10 : vector<[4]xi32>
    vector.print %11 : vector<[4]xi32>
    vector.print %12 : vector<[4]xi32>
    vector.print %13 : vector<[4]xi32>
    memref.dealloc %0 : memref<4x?xi32>
    memref.dealloc %2 : memref<4x8xi8>
    memref.dealloc %4 : memref<?xi8>
    return
  }
  func.func @test_usmmla() attributes {no_inline} {
    %c0 = arith.constant 0 : index
    %c0_i32 = arith.constant 0 : i32
    %c0_i8 = arith.constant 0 : i8
    %cst = arith.constant dense<[[-44, 20, 44, -46], [-8, 25, -34, 26], [-20, -36, -3, 39], [-48, -31, -25, -21]]> : vector<4x4xi32>
    %0 = call @prepareAccTestData(%cst) : (vector<4x4xi32>) -> memref<4x?xi32>
    %1 = vector.transfer_read %0[%c0, %c0], %c0_i32 {in_bounds = [true, true]} : memref<4x?xi32>, vector<4x[4]xi32>
    %cst_0 = arith.constant dense<[[-103, -95, 24, -99, -45, -102, 52, 27], [-88, 77, -120, 124, -7, 28, 13, 122], [97, 82, -75, 39, 53, 25, 80, -16], [-72, -29, 106, -91, 126, 113, 121, -28]]> : vector<4x8xi8>
    %2 = call @prepareLHSTestData(%cst_0) : (vector<4x8xi8>) -> memref<4x8xi8>
    %3 = vector.transfer_read %2[%c0, %c0], %c0_i8 {in_bounds = [true, true]} : memref<4x8xi8>, vector<4x8xi8>
    %cst_1 = arith.constant dense<[[40, 27, 37, 43, 38, -6, 37, 49], [-17, -50, -1, 48, -13, 22, 39, 33], [-35, -24, 37, -32, 33, 30, -11, -17], [-28, 31, 3, -44, -15, -27, 22, 35]]> : vector<4x8xi8>
    %4 = call @prepareRHSTestData(%cst_1) : (vector<4x8xi8>) -> memref<?xi8>
    %5 = vector.transfer_read %4[%c0], %c0_i8 {in_bounds = [true]} : memref<?xi8>, vector<[32]xi8>
    %6 = vector.shape_cast %5 : vector<[32]xi8> to vector<[4]x8xi8>
    %7 = arith.extui %3 : vector<4x8xi8> to vector<4x8xi32>
    %8 = arith.extsi %6 : vector<[4]x8xi8> to vector<[4]x8xi32>
    %9 = vector.contract {indexing_maps = [#map, #map1, #map2], iterator_types = ["parallel", "parallel", "reduction"], kind = #vector.kind<add>} %7, %8, %1 : vector<4x8xi32>, vector<[4]x8xi32> into vector<4x[4]xi32>
    vector.print str "Result(USMMLA):\0A"
    %10 = vector.extract %9[0] : vector<[4]xi32> from vector<4x[4]xi32>
    %11 = vector.extract %9[1] : vector<[4]xi32> from vector<4x[4]xi32>
    %12 = vector.extract %9[2] : vector<[4]xi32> from vector<4x[4]xi32>
    %13 = vector.extract %9[3] : vector<[4]xi32> from vector<4x[4]xi32>
    vector.print %10 : vector<[4]xi32>
    vector.print %11 : vector<[4]xi32>
    vector.print %12 : vector<[4]xi32>
    vector.print %13 : vector<[4]xi32>
    memref.dealloc %0 : memref<4x?xi32>
    memref.dealloc %2 : memref<4x8xi8>
    memref.dealloc %4 : memref<?xi8>
    return
  }
  func.func @test_summla() attributes {no_inline} {
    %c0 = arith.constant 0 : index
    %c0_i32 = arith.constant 0 : i32
    %c0_i8 = arith.constant 0 : i8
    %cst = arith.constant dense<[[-44, 20, 44, -46], [-8, 25, -34, 26], [-20, -36, -3, 39], [-48, -31, -25, -21]]> : vector<4x4xi32>
    %0 = call @prepareAccTestData(%cst) : (vector<4x4xi32>) -> memref<4x?xi32>
    %1 = vector.transfer_read %0[%c0, %c0], %c0_i32 {in_bounds = [true, true]} : memref<4x?xi32>, vector<4x[4]xi32>
    %cst_0 = arith.constant dense<[[-35, -27, -36, -31, 23, -34, -8, -33], [-20, 17, -32, -47, 37, 22, -7, -21], [-7, -35, 20, -4, 39, 46, -23, 40], [40, 27, 37, 43, 38, -6, 37, 49]]> : vector<4x8xi8>
    %2 = call @prepareLHSTestData(%cst_0) : (vector<4x8xi8>) -> memref<4x8xi8>
    %3 = vector.transfer_read %2[%c0, %c0], %c0_i8 {in_bounds = [true, true]} : memref<4x8xi8>, vector<4x8xi8>
    %cst_1 = arith.constant dense<[[125, -85, -118, -69, 108, -81, 82, 99], [-35, 25, -92, 97, -100, -35, -38, -79], [-85, -96, -37, -65, -112, 45, -95, -46], [-33, -91, 123, 99, 108, 86, 37, 92]]> : vector<4x8xi8>
    %4 = call @prepareRHSTestData(%cst_1) : (vector<4x8xi8>) -> memref<?xi8>
    %5 = vector.transfer_read %4[%c0], %c0_i8 {in_bounds = [true]} : memref<?xi8>, vector<[32]xi8>
    %6 = vector.shape_cast %5 : vector<[32]xi8> to vector<[4]x8xi8>
    %7 = arith.extsi %3 : vector<4x8xi8> to vector<4x8xi32>
    %8 = arith.extui %6 : vector<[4]x8xi8> to vector<[4]x8xi32>
    %9 = vector.contract {indexing_maps = [#map, #map1, #map2], iterator_types = ["parallel", "parallel", "reduction"], kind = #vector.kind<add>} %7, %8, %1 : vector<4x8xi32>, vector<[4]x8xi32> into vector<4x[4]xi32>
    vector.print str "Result(SUMMLA (i.e. USMMLA transposed)):\0A"
    %10 = vector.extract %9[0] : vector<[4]xi32> from vector<4x[4]xi32>
    %11 = vector.extract %9[1] : vector<[4]xi32> from vector<4x[4]xi32>
    %12 = vector.extract %9[2] : vector<[4]xi32> from vector<4x[4]xi32>
    %13 = vector.extract %9[3] : vector<[4]xi32> from vector<4x[4]xi32>
    vector.print %10 : vector<[4]xi32>
    vector.print %11 : vector<[4]xi32>
    vector.print %12 : vector<[4]xi32>
    vector.print %13 : vector<[4]xi32>
    memref.dealloc %0 : memref<4x?xi32>
    memref.dealloc %2 : memref<4x8xi8>
    memref.dealloc %4 : memref<?xi8>
    return
  }
  func.func @main() {
    %c128_i32 = arith.constant 128 : i32
    %c256_i32 = arith.constant 256 : i32
    call @setArmVLBits(%c128_i32) : (i32) -> ()
    call @test_smmla() : () -> ()
    call @setArmVLBits(%c256_i32) : (i32) -> ()
    call @test_smmla() : () -> ()
    call @setArmVLBits(%c128_i32) : (i32) -> ()
    call @test_ummla() : () -> ()
    call @setArmVLBits(%c256_i32) : (i32) -> ()
    call @test_ummla() : () -> ()
    call @setArmVLBits(%c128_i32) : (i32) -> ()
    call @test_usmmla() : () -> ()
    call @setArmVLBits(%c256_i32) : (i32) -> ()
    call @test_usmmla() : () -> ()
    call @setArmVLBits(%c128_i32) : (i32) -> ()
    call @test_summla() : () -> ()
    call @setArmVLBits(%c256_i32) : (i32) -> ()
    call @test_summla() : () -> ()
    return
  }
  func.func private @setArmVLBits(i32)
  func.func private @printMemrefI32(memref<*xi32>)
}

"#,
            generic: r#"#map = affine_map<(d0, d1) -> (d0, d1)>
#map1 = affine_map<(d0) -> (d0)>
#map2 = affine_map<(d0, d1, d2) -> (d0, d2)>
#map3 = affine_map<(d0, d1, d2) -> (d1, d2)>
#map4 = affine_map<(d0, d1, d2) -> (d0, d1)>
"builtin.module"() ({
  "func.func"() <{function_type = (vector<4x4xi32>) -> memref<4x?xi32>, sym_name = "prepareAccTestData", sym_visibility = "private"}> ({
  ^bb0(%arg3: vector<4x4xi32>):
    %93 = "arith.constant"() <{value = 0 : index}> : () -> index
    %94 = "arith.constant"() <{value = 1 : index}> : () -> index
    %95 = "arith.constant"() <{value = 4 : index}> : () -> index
    %96 = "arith.constant"() <{value = 0 : i32}> : () -> i32
    %97 = "vector.vscale"() : () -> index
    %98 = "arith.muli"(%95, %97) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
    %99 = "memref.alloc"(%98) <{operandSegmentSizes = array<i32: 1, 0>}> : (index) -> memref<4x?xi32>
    "scf.for"(%93, %98, %95) ({
    ^bb0(%arg4: index):
      "vector.transfer_write"(%arg3, %99, %93, %arg4) <{in_bounds = [true, true], operandSegmentSizes = array<i32: 1, 1, 2, 0>, permutation_map = #map}> : (vector<4x4xi32>, memref<4x?xi32>, index, index) -> ()
      "scf.yield"() : () -> ()
    }) : (index, index, index) -> ()
    "func.return"(%99) : (memref<4x?xi32>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4x8xi8>) -> memref<4x8xi8>, sym_name = "prepareLHSTestData", sym_visibility = "private"}> ({
  ^bb0(%arg2: vector<4x8xi8>):
    %90 = "arith.constant"() <{value = 0 : index}> : () -> index
    %91 = "arith.constant"() <{value = 0 : i8}> : () -> i8
    %92 = "memref.alloc"() <{operandSegmentSizes = array<i32: 0, 0>}> : () -> memref<4x8xi8>
    "vector.transfer_write"(%arg2, %92, %90, %90) <{in_bounds = [true, true], operandSegmentSizes = array<i32: 1, 1, 2, 0>, permutation_map = #map}> : (vector<4x8xi8>, memref<4x8xi8>, index, index) -> ()
    "func.return"(%92) : (memref<4x8xi8>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = (vector<4x8xi8>) -> memref<?xi8>, sym_name = "prepareRHSTestData", sym_visibility = "private"}> ({
  ^bb0(%arg0: vector<4x8xi8>):
    %82 = "arith.constant"() <{value = 0 : index}> : () -> index
    %83 = "arith.constant"() <{value = 1 : index}> : () -> index
    %84 = "arith.constant"() <{value = 4 : index}> : () -> index
    %85 = "arith.constant"() <{value = 0 : i8}> : () -> i8
    %86 = "vector.vscale"() : () -> index
    %87 = "arith.muli"(%84, %86) <{overflowFlags = #arith.overflow<none>}> : (index, index) -> index
    %88 = "memref.alloc"(%87) <{operandSegmentSizes = array<i32: 1, 0>}> : (index) -> memref<?x8xi8>
    "scf.for"(%82, %87, %84) ({
    ^bb0(%arg1: index):
      "vector.transfer_write"(%arg0, %88, %arg1, %82) <{in_bounds = [true, true], operandSegmentSizes = array<i32: 1, 1, 2, 0>, permutation_map = #map}> : (vector<4x8xi8>, memref<?x8xi8>, index, index) -> ()
      "scf.yield"() : () -> ()
    }) : (index, index, index) -> ()
    %89 = "memref.collapse_shape"(%88) <{reassociation = [[0, 1]]}> : (memref<?x8xi8>) -> memref<?xi8>
    "func.return"(%89) : (memref<?xi8>) -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), no_inline, sym_name = "test_smmla"}> ({
    %62 = "arith.constant"() <{value = 0 : index}> : () -> index
    %63 = "arith.constant"() <{value = 0 : i32}> : () -> i32
    %64 = "arith.constant"() <{value = 0 : i8}> : () -> i8
    %65 = "arith.constant"() <{value = dense<[[-44, 20, 44, -46], [-8, 25, -34, 26], [-20, -36, -3, 39], [-48, -31, -25, -21]]> : vector<4x4xi32>}> : () -> vector<4x4xi32>
    %66 = "func.call"(%65) <{callee = @prepareAccTestData}> : (vector<4x4xi32>) -> memref<4x?xi32>
    %67 = "vector.transfer_read"(%66, %62, %62, %63) <{in_bounds = [true, true], operandSegmentSizes = array<i32: 1, 2, 1, 0>, permutation_map = #map}> : (memref<4x?xi32>, index, index, i32) -> vector<4x[4]xi32>
    %68 = "arith.constant"() <{value = dense<[[-35, -27, -36, -31, 23, -34, -8, -33], [-20, 17, -32, -47, 37, 22, -7, -21], [-7, -35, 20, -4, 39, 46, -23, 40], [40, 27, 37, 43, 38, -6, 37, 49]]> : vector<4x8xi8>}> : () -> vector<4x8xi8>
    %69 = "func.call"(%68) <{callee = @prepareLHSTestData}> : (vector<4x8xi8>) -> memref<4x8xi8>
    %70 = "vector.transfer_read"(%69, %62, %62, %64) <{in_bounds = [true, true], operandSegmentSizes = array<i32: 1, 2, 1, 0>, permutation_map = #map}> : (memref<4x8xi8>, index, index, i8) -> vector<4x8xi8>
    %71 = "arith.constant"() <{value = dense<[[-17, -50, -1, 48, -13, 22, 39, 33], [-35, -24, 37, -32, 33, 30, -11, -17], [-28, 31, 3, -44, -15, -27, 22, 35], [-23, 39, 48, 26, -23, 32, -39, -38]]> : vector<4x8xi8>}> : () -> vector<4x8xi8>
    %72 = "func.call"(%71) <{callee = @prepareRHSTestData}> : (vector<4x8xi8>) -> memref<?xi8>
    %73 = "vector.transfer_read"(%72, %62, %64) <{in_bounds = [true], operandSegmentSizes = array<i32: 1, 1, 1, 0>, permutation_map = #map1}> : (memref<?xi8>, index, i8) -> vector<[32]xi8>
    %74 = "vector.shape_cast"(%73) : (vector<[32]xi8>) -> vector<[4]x8xi8>
    %75 = "arith.extsi"(%70) : (vector<4x8xi8>) -> vector<4x8xi32>
    %76 = "arith.extsi"(%74) : (vector<[4]x8xi8>) -> vector<[4]x8xi32>
    %77 = "vector.contract"(%75, %76, %67) <{fastmath = #arith.fastmath<none>, indexing_maps = [#map2, #map3, #map4], iterator_types = [#vector.iterator_type<parallel>, #vector.iterator_type<parallel>, #vector.iterator_type<reduction>], kind = #vector.kind<add>}> : (vector<4x8xi32>, vector<[4]x8xi32>, vector<4x[4]xi32>) -> vector<4x[4]xi32>
    "vector.print"() <{punctuation = #vector.punctuation<newline>, stringLiteral = "Result(SMMLA):\0A"}> : () -> ()
    %78 = "vector.extract"(%77) <{static_position = array<i64: 0>}> : (vector<4x[4]xi32>) -> vector<[4]xi32>
    %79 = "vector.extract"(%77) <{static_position = array<i64: 1>}> : (vector<4x[4]xi32>) -> vector<[4]xi32>
    %80 = "vector.extract"(%77) <{static_position = array<i64: 2>}> : (vector<4x[4]xi32>) -> vector<[4]xi32>
    %81 = "vector.extract"(%77) <{static_position = array<i64: 3>}> : (vector<4x[4]xi32>) -> vector<[4]xi32>
    "vector.print"(%78) <{punctuation = #vector.punctuation<newline>}> : (vector<[4]xi32>) -> ()
    "vector.print"(%79) <{punctuation = #vector.punctuation<newline>}> : (vector<[4]xi32>) -> ()
    "vector.print"(%80) <{punctuation = #vector.punctuation<newline>}> : (vector<[4]xi32>) -> ()
    "vector.print"(%81) <{punctuation = #vector.punctuation<newline>}> : (vector<[4]xi32>) -> ()
    "memref.dealloc"(%66) : (memref<4x?xi32>) -> ()
    "memref.dealloc"(%69) : (memref<4x8xi8>) -> ()
    "memref.dealloc"(%72) : (memref<?xi8>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), no_inline, sym_name = "test_ummla"}> ({
    %42 = "arith.constant"() <{value = 0 : index}> : () -> index
    %43 = "arith.constant"() <{value = 0 : i32}> : () -> i32
    %44 = "arith.constant"() <{value = 0 : i8}> : () -> i8
    %45 = "arith.constant"() <{value = dense<[[16, 16, 48, 40], [40, 24, 35, 12], [33, 24, 29, 19], [28, 13, 33, 18]]> : vector<4x4xi32>}> : () -> vector<4x4xi32>
    %46 = "func.call"(%45) <{callee = @prepareAccTestData}> : (vector<4x4xi32>) -> memref<4x?xi32>
    %47 = "vector.transfer_read"(%46, %42, %42, %43) <{in_bounds = [true, true], operandSegmentSizes = array<i32: 1, 2, 1, 0>, permutation_map = #map}> : (memref<4x?xi32>, index, index, i32) -> vector<4x[4]xi32>
    %48 = "arith.constant"() <{value = dense<[[35, 42, 37, 49, 36, 36, 23, 33], [39, 34, 33, 45, 43, 10, 44, 47], [18, 35, 29, 25, 36, 33, 28, 29], [26, 49, 43, 32, 27, 16, 45, 33]]> : vector<4x8xi8>}> : () -> vector<4x8xi8>
    %49 = "func.call"(%48) <{callee = @prepareLHSTestData}> : (vector<4x8xi8>) -> memref<4x8xi8>
    %50 = "vector.transfer_read"(%49, %42, %42, %44) <{in_bounds = [true, true], operandSegmentSizes = array<i32: 1, 2, 1, 0>, permutation_map = #map}> : (memref<4x8xi8>, index, index, i8) -> vector<4x8xi8>
    %51 = "arith.constant"() <{value = dense<[[18, 31, 37, 35, 44, 22, 37, 28], [21, 22, 49, 39, 30, 28, 35, 37], [21, 47, 39, 35, 23, 43, 24, 49], [49, 49, 40, 32, 37, 20, 47, 40]]> : vector<4x8xi8>}> : () -> vector<4x8xi8>
    %52 = "func.call"(%51) <{callee = @prepareRHSTestData}> : (vector<4x8xi8>) -> memref<?xi8>
    %53 = "vector.transfer_read"(%52, %42, %44) <{in_bounds = [true], operandSegmentSizes = array<i32: 1, 1, 1, 0>, permutation_map = #map1}> : (memref<?xi8>, index, i8) -> vector<[32]xi8>
    %54 = "vector.shape_cast"(%53) : (vector<[32]xi8>) -> vector<[4]x8xi8>
    %55 = "arith.extui"(%50) : (vector<4x8xi8>) -> vector<4x8xi32>
    %56 = "arith.extui"(%54) : (vector<[4]x8xi8>) -> vector<[4]x8xi32>
    %57 = "vector.contract"(%55, %56, %47) <{fastmath = #arith.fastmath<none>, indexing_maps = [#map2, #map3, #map4], iterator_types = [#vector.iterator_type<parallel>, #vector.iterator_type<parallel>, #vector.iterator_type<reduction>], kind = #vector.kind<add>}> : (vector<4x8xi32>, vector<[4]x8xi32>, vector<4x[4]xi32>) -> vector<4x[4]xi32>
    "vector.print"() <{punctuation = #vector.punctuation<newline>, stringLiteral = "Result(UMMLA):\0A"}> : () -> ()
    %58 = "vector.extract"(%57) <{static_position = array<i64: 0>}> : (vector<4x[4]xi32>) -> vector<[4]xi32>
    %59 = "vector.extract"(%57) <{static_position = array<i64: 1>}> : (vector<4x[4]xi32>) -> vector<[4]xi32>
    %60 = "vector.extract"(%57) <{static_position = array<i64: 2>}> : (vector<4x[4]xi32>) -> vector<[4]xi32>
    %61 = "vector.extract"(%57) <{static_position = array<i64: 3>}> : (vector<4x[4]xi32>) -> vector<[4]xi32>
    "vector.print"(%58) <{punctuation = #vector.punctuation<newline>}> : (vector<[4]xi32>) -> ()
    "vector.print"(%59) <{punctuation = #vector.punctuation<newline>}> : (vector<[4]xi32>) -> ()
    "vector.print"(%60) <{punctuation = #vector.punctuation<newline>}> : (vector<[4]xi32>) -> ()
    "vector.print"(%61) <{punctuation = #vector.punctuation<newline>}> : (vector<[4]xi32>) -> ()
    "memref.dealloc"(%46) : (memref<4x?xi32>) -> ()
    "memref.dealloc"(%49) : (memref<4x8xi8>) -> ()
    "memref.dealloc"(%52) : (memref<?xi8>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), no_inline, sym_name = "test_usmmla"}> ({
    %22 = "arith.constant"() <{value = 0 : index}> : () -> index
    %23 = "arith.constant"() <{value = 0 : i32}> : () -> i32
    %24 = "arith.constant"() <{value = 0 : i8}> : () -> i8
    %25 = "arith.constant"() <{value = dense<[[-44, 20, 44, -46], [-8, 25, -34, 26], [-20, -36, -3, 39], [-48, -31, -25, -21]]> : vector<4x4xi32>}> : () -> vector<4x4xi32>
    %26 = "func.call"(%25) <{callee = @prepareAccTestData}> : (vector<4x4xi32>) -> memref<4x?xi32>
    %27 = "vector.transfer_read"(%26, %22, %22, %23) <{in_bounds = [true, true], operandSegmentSizes = array<i32: 1, 2, 1, 0>, permutation_map = #map}> : (memref<4x?xi32>, index, index, i32) -> vector<4x[4]xi32>
    %28 = "arith.constant"() <{value = dense<[[-103, -95, 24, -99, -45, -102, 52, 27], [-88, 77, -120, 124, -7, 28, 13, 122], [97, 82, -75, 39, 53, 25, 80, -16], [-72, -29, 106, -91, 126, 113, 121, -28]]> : vector<4x8xi8>}> : () -> vector<4x8xi8>
    %29 = "func.call"(%28) <{callee = @prepareLHSTestData}> : (vector<4x8xi8>) -> memref<4x8xi8>
    %30 = "vector.transfer_read"(%29, %22, %22, %24) <{in_bounds = [true, true], operandSegmentSizes = array<i32: 1, 2, 1, 0>, permutation_map = #map}> : (memref<4x8xi8>, index, index, i8) -> vector<4x8xi8>
    %31 = "arith.constant"() <{value = dense<[[40, 27, 37, 43, 38, -6, 37, 49], [-17, -50, -1, 48, -13, 22, 39, 33], [-35, -24, 37, -32, 33, 30, -11, -17], [-28, 31, 3, -44, -15, -27, 22, 35]]> : vector<4x8xi8>}> : () -> vector<4x8xi8>
    %32 = "func.call"(%31) <{callee = @prepareRHSTestData}> : (vector<4x8xi8>) -> memref<?xi8>
    %33 = "vector.transfer_read"(%32, %22, %24) <{in_bounds = [true], operandSegmentSizes = array<i32: 1, 1, 1, 0>, permutation_map = #map1}> : (memref<?xi8>, index, i8) -> vector<[32]xi8>
    %34 = "vector.shape_cast"(%33) : (vector<[32]xi8>) -> vector<[4]x8xi8>
    %35 = "arith.extui"(%30) : (vector<4x8xi8>) -> vector<4x8xi32>
    %36 = "arith.extsi"(%34) : (vector<[4]x8xi8>) -> vector<[4]x8xi32>
    %37 = "vector.contract"(%35, %36, %27) <{fastmath = #arith.fastmath<none>, indexing_maps = [#map2, #map3, #map4], iterator_types = [#vector.iterator_type<parallel>, #vector.iterator_type<parallel>, #vector.iterator_type<reduction>], kind = #vector.kind<add>}> : (vector<4x8xi32>, vector<[4]x8xi32>, vector<4x[4]xi32>) -> vector<4x[4]xi32>
    "vector.print"() <{punctuation = #vector.punctuation<newline>, stringLiteral = "Result(USMMLA):\0A"}> : () -> ()
    %38 = "vector.extract"(%37) <{static_position = array<i64: 0>}> : (vector<4x[4]xi32>) -> vector<[4]xi32>
    %39 = "vector.extract"(%37) <{static_position = array<i64: 1>}> : (vector<4x[4]xi32>) -> vector<[4]xi32>
    %40 = "vector.extract"(%37) <{static_position = array<i64: 2>}> : (vector<4x[4]xi32>) -> vector<[4]xi32>
    %41 = "vector.extract"(%37) <{static_position = array<i64: 3>}> : (vector<4x[4]xi32>) -> vector<[4]xi32>
    "vector.print"(%38) <{punctuation = #vector.punctuation<newline>}> : (vector<[4]xi32>) -> ()
    "vector.print"(%39) <{punctuation = #vector.punctuation<newline>}> : (vector<[4]xi32>) -> ()
    "vector.print"(%40) <{punctuation = #vector.punctuation<newline>}> : (vector<[4]xi32>) -> ()
    "vector.print"(%41) <{punctuation = #vector.punctuation<newline>}> : (vector<[4]xi32>) -> ()
    "memref.dealloc"(%26) : (memref<4x?xi32>) -> ()
    "memref.dealloc"(%29) : (memref<4x8xi8>) -> ()
    "memref.dealloc"(%32) : (memref<?xi8>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), no_inline, sym_name = "test_summla"}> ({
    %2 = "arith.constant"() <{value = 0 : index}> : () -> index
    %3 = "arith.constant"() <{value = 0 : i32}> : () -> i32
    %4 = "arith.constant"() <{value = 0 : i8}> : () -> i8
    %5 = "arith.constant"() <{value = dense<[[-44, 20, 44, -46], [-8, 25, -34, 26], [-20, -36, -3, 39], [-48, -31, -25, -21]]> : vector<4x4xi32>}> : () -> vector<4x4xi32>
    %6 = "func.call"(%5) <{callee = @prepareAccTestData}> : (vector<4x4xi32>) -> memref<4x?xi32>
    %7 = "vector.transfer_read"(%6, %2, %2, %3) <{in_bounds = [true, true], operandSegmentSizes = array<i32: 1, 2, 1, 0>, permutation_map = #map}> : (memref<4x?xi32>, index, index, i32) -> vector<4x[4]xi32>
    %8 = "arith.constant"() <{value = dense<[[-35, -27, -36, -31, 23, -34, -8, -33], [-20, 17, -32, -47, 37, 22, -7, -21], [-7, -35, 20, -4, 39, 46, -23, 40], [40, 27, 37, 43, 38, -6, 37, 49]]> : vector<4x8xi8>}> : () -> vector<4x8xi8>
    %9 = "func.call"(%8) <{callee = @prepareLHSTestData}> : (vector<4x8xi8>) -> memref<4x8xi8>
    %10 = "vector.transfer_read"(%9, %2, %2, %4) <{in_bounds = [true, true], operandSegmentSizes = array<i32: 1, 2, 1, 0>, permutation_map = #map}> : (memref<4x8xi8>, index, index, i8) -> vector<4x8xi8>
    %11 = "arith.constant"() <{value = dense<[[125, -85, -118, -69, 108, -81, 82, 99], [-35, 25, -92, 97, -100, -35, -38, -79], [-85, -96, -37, -65, -112, 45, -95, -46], [-33, -91, 123, 99, 108, 86, 37, 92]]> : vector<4x8xi8>}> : () -> vector<4x8xi8>
    %12 = "func.call"(%11) <{callee = @prepareRHSTestData}> : (vector<4x8xi8>) -> memref<?xi8>
    %13 = "vector.transfer_read"(%12, %2, %4) <{in_bounds = [true], operandSegmentSizes = array<i32: 1, 1, 1, 0>, permutation_map = #map1}> : (memref<?xi8>, index, i8) -> vector<[32]xi8>
    %14 = "vector.shape_cast"(%13) : (vector<[32]xi8>) -> vector<[4]x8xi8>
    %15 = "arith.extsi"(%10) : (vector<4x8xi8>) -> vector<4x8xi32>
    %16 = "arith.extui"(%14) : (vector<[4]x8xi8>) -> vector<[4]x8xi32>
    %17 = "vector.contract"(%15, %16, %7) <{fastmath = #arith.fastmath<none>, indexing_maps = [#map2, #map3, #map4], iterator_types = [#vector.iterator_type<parallel>, #vector.iterator_type<parallel>, #vector.iterator_type<reduction>], kind = #vector.kind<add>}> : (vector<4x8xi32>, vector<[4]x8xi32>, vector<4x[4]xi32>) -> vector<4x[4]xi32>
    "vector.print"() <{punctuation = #vector.punctuation<newline>, stringLiteral = "Result(SUMMLA (i.e. USMMLA transposed)):\0A"}> : () -> ()
    %18 = "vector.extract"(%17) <{static_position = array<i64: 0>}> : (vector<4x[4]xi32>) -> vector<[4]xi32>
    %19 = "vector.extract"(%17) <{static_position = array<i64: 1>}> : (vector<4x[4]xi32>) -> vector<[4]xi32>
    %20 = "vector.extract"(%17) <{static_position = array<i64: 2>}> : (vector<4x[4]xi32>) -> vector<[4]xi32>
    %21 = "vector.extract"(%17) <{static_position = array<i64: 3>}> : (vector<4x[4]xi32>) -> vector<[4]xi32>
    "vector.print"(%18) <{punctuation = #vector.punctuation<newline>}> : (vector<[4]xi32>) -> ()
    "vector.print"(%19) <{punctuation = #vector.punctuation<newline>}> : (vector<[4]xi32>) -> ()
    "vector.print"(%20) <{punctuation = #vector.punctuation<newline>}> : (vector<[4]xi32>) -> ()
    "vector.print"(%21) <{punctuation = #vector.punctuation<newline>}> : (vector<[4]xi32>) -> ()
    "memref.dealloc"(%6) : (memref<4x?xi32>) -> ()
    "memref.dealloc"(%9) : (memref<4x8xi8>) -> ()
    "memref.dealloc"(%12) : (memref<?xi8>) -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = () -> (), sym_name = "main"}> ({
    %0 = "arith.constant"() <{value = 128 : i32}> : () -> i32
    %1 = "arith.constant"() <{value = 256 : i32}> : () -> i32
    "func.call"(%0) <{callee = @setArmVLBits}> : (i32) -> ()
    "func.call"() <{callee = @test_smmla}> : () -> ()
    "func.call"(%1) <{callee = @setArmVLBits}> : (i32) -> ()
    "func.call"() <{callee = @test_smmla}> : () -> ()
    "func.call"(%0) <{callee = @setArmVLBits}> : (i32) -> ()
    "func.call"() <{callee = @test_ummla}> : () -> ()
    "func.call"(%1) <{callee = @setArmVLBits}> : (i32) -> ()
    "func.call"() <{callee = @test_ummla}> : () -> ()
    "func.call"(%0) <{callee = @setArmVLBits}> : (i32) -> ()
    "func.call"() <{callee = @test_usmmla}> : () -> ()
    "func.call"(%1) <{callee = @setArmVLBits}> : (i32) -> ()
    "func.call"() <{callee = @test_usmmla}> : () -> ()
    "func.call"(%0) <{callee = @setArmVLBits}> : (i32) -> ()
    "func.call"() <{callee = @test_summla}> : () -> ()
    "func.call"(%1) <{callee = @setArmVLBits}> : (i32) -> ()
    "func.call"() <{callee = @test_summla}> : () -> ()
    "func.return"() : () -> ()
  }) : () -> ()
  "func.func"() <{function_type = (i32) -> (), sym_name = "setArmVLBits", sym_visibility = "private"}> ({
  }) : () -> ()
  "func.func"() <{function_type = (memref<*xi32>) -> (), sym_name = "printMemrefI32", sym_visibility = "private"}> ({
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept arm_sve_dialect_cover_2 {
            input: r#"func.func @convert_1d_mask_to_svbool(%mask: vector<[4]xi1>) -> vector<[16]xi1>
{
  %svbool = arm_sve.convert_to_svbool %mask : vector<[4]xi1>
  return %svbool : vector<[16]xi1>
}
"#,
            custom: r#"module {
  func.func @convert_1d_mask_to_svbool(%arg0: vector<[4]xi1>) -> vector<[16]xi1> {
    %0 = arm_sve.convert_to_svbool %arg0 : vector<[4]xi1>
    return %0 : vector<[16]xi1>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<[4]xi1>) -> vector<[16]xi1>, sym_name = "convert_1d_mask_to_svbool"}> ({
  ^bb0(%arg0: vector<[4]xi1>):
    %0 = "arm_sve.convert_to_svbool"(%arg0) : (vector<[4]xi1>) -> vector<[16]xi1>
    "func.return"(%0) : (vector<[16]xi1>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept arm_sve_dialect_cover_3 {
            input: r#"func.func @convert_1d_mask_from_svbool(%svbool: vector<[16]xi1>) -> vector<[2]xi1>
{
  %mask = arm_sve.convert_from_svbool %svbool : vector<[2]xi1>
  return %mask : vector<[2]xi1>
}
"#,
            custom: r#"module {
  func.func @convert_1d_mask_from_svbool(%arg0: vector<[16]xi1>) -> vector<[2]xi1> {
    %0 = arm_sve.convert_from_svbool %arg0 : vector<[2]xi1>
    return %0 : vector<[2]xi1>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<[16]xi1>) -> vector<[2]xi1>, sym_name = "convert_1d_mask_from_svbool"}> ({
  ^bb0(%arg0: vector<[16]xi1>):
    %0 = "arm_sve.convert_from_svbool"(%arg0) : (vector<[16]xi1>) -> vector<[2]xi1>
    "func.return"(%0) : (vector<[2]xi1>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept arm_sve_dialect_cover_4 {
            input: r#"func.func @arm_sve_zip_x2(%a: vector<[8]xi16>, %b: vector<[8]xi16>)
  -> (vector<[8]xi16>, vector<[8]xi16>)
{
  %0, %1 = arm_sve.zip.x2 %a, %b : vector<[8]xi16>
  return %0, %1 : vector<[8]xi16>, vector<[8]xi16>
}
"#,
            custom: r#"module {
  func.func @arm_sve_zip_x2(%arg0: vector<[8]xi16>, %arg1: vector<[8]xi16>) -> (vector<[8]xi16>, vector<[8]xi16>) {
    %resultV1, %resultV2 = arm_sve.zip.x2 %arg0, %arg1 : vector<[8]xi16>
    return %resultV1, %resultV2 : vector<[8]xi16>, vector<[8]xi16>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<[8]xi16>, vector<[8]xi16>) -> (vector<[8]xi16>, vector<[8]xi16>), sym_name = "arm_sve_zip_x2"}> ({
  ^bb0(%arg0: vector<[8]xi16>, %arg1: vector<[8]xi16>):
    %0:2 = "arm_sve.zip.x2"(%arg0, %arg1) : (vector<[8]xi16>, vector<[8]xi16>) -> (vector<[8]xi16>, vector<[8]xi16>)
    "func.return"(%0#0, %0#1) : (vector<[8]xi16>, vector<[8]xi16>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept arm_sve_dialect_cover_5 {
            input: r#"func.func @arm_sve_psel_mixed_predicate_types(%p0: vector<[8]xi1>, %p1: vector<[16]xi1>, %index: index) -> vector<[8]xi1>
{
  %0 = arm_sve.psel %p0, %p1[%index] : vector<[8]xi1>, vector<[16]xi1>
  return %0 : vector<[8]xi1>
}
"#,
            custom: r#"module {
  func.func @arm_sve_psel_mixed_predicate_types(%arg0: vector<[8]xi1>, %arg1: vector<[16]xi1>, %arg2: index) -> vector<[8]xi1> {
    %0 = arm_sve.psel %arg0, %arg1[%arg2] : vector<[8]xi1>, vector<[16]xi1>
    return %0 : vector<[8]xi1>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<[8]xi1>, vector<[16]xi1>, index) -> vector<[8]xi1>, sym_name = "arm_sve_psel_mixed_predicate_types"}> ({
  ^bb0(%arg0: vector<[8]xi1>, %arg1: vector<[16]xi1>, %arg2: index):
    %0 = "arm_sve.psel"(%arg0, %arg1, %arg2) : (vector<[8]xi1>, vector<[16]xi1>, index) -> vector<[8]xi1>
    "func.return"(%0) : (vector<[8]xi1>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept arm_sve_dialect_cover_6 {
            input: r#"func.func @arm_sve_sdot(%a: vector<[16]xi8>,
                   %b: vector<[16]xi8>,
                   %c: vector<[4]xi32>) -> vector<[4]xi32> {
  %0 = arm_sve.sdot %c, %a, %b :
             vector<[16]xi8> to vector<[4]xi32>
  return %0 : vector<[4]xi32>
}
"#,
            custom: r#"module {
  func.func @arm_sve_sdot(%arg0: vector<[16]xi8>, %arg1: vector<[16]xi8>, %arg2: vector<[4]xi32>) -> vector<[4]xi32> {
    %0 = arm_sve.sdot %arg2, %arg0, %arg1 : vector<[16]xi8> to vector<[4]xi32>
    return %0 : vector<[4]xi32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<[16]xi8>, vector<[16]xi8>, vector<[4]xi32>) -> vector<[4]xi32>, sym_name = "arm_sve_sdot"}> ({
  ^bb0(%arg0: vector<[16]xi8>, %arg1: vector<[16]xi8>, %arg2: vector<[4]xi32>):
    %0 = "arm_sve.sdot"(%arg2, %arg0, %arg1) : (vector<[4]xi32>, vector<[16]xi8>, vector<[16]xi8>) -> vector<[4]xi32>
    "func.return"(%0) : (vector<[4]xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept arm_sve_dialect_cover_7 {
            input: r#"func.func @arm_sve_udot(%a: vector<[16]xi8>,
                   %b: vector<[16]xi8>,
                   %c: vector<[4]xi32>) -> vector<[4]xi32> {
  %0 = arm_sve.udot %c, %a, %b :
             vector<[16]xi8> to vector<[4]xi32>
  return %0 : vector<[4]xi32>
}
"#,
            custom: r#"module {
  func.func @arm_sve_udot(%arg0: vector<[16]xi8>, %arg1: vector<[16]xi8>, %arg2: vector<[4]xi32>) -> vector<[4]xi32> {
    %0 = arm_sve.udot %arg2, %arg0, %arg1 : vector<[16]xi8> to vector<[4]xi32>
    return %0 : vector<[4]xi32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<[16]xi8>, vector<[16]xi8>, vector<[4]xi32>) -> vector<[4]xi32>, sym_name = "arm_sve_udot"}> ({
  ^bb0(%arg0: vector<[16]xi8>, %arg1: vector<[16]xi8>, %arg2: vector<[4]xi32>):
    %0 = "arm_sve.udot"(%arg2, %arg0, %arg1) : (vector<[4]xi32>, vector<[16]xi8>, vector<[16]xi8>) -> vector<[4]xi32>
    "func.return"(%0) : (vector<[4]xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept arm_sve_dialect_cover_8 {
            input: r#"func.func @arm_sve_smmla(%a: vector<[16]xi8>,
                    %b: vector<[16]xi8>,
                    %c: vector<[4]xi32>) -> vector<[4]xi32> {
  %0 = arm_sve.smmla %c, %a, %b :
             vector<[16]xi8> to vector<[4]xi32>
  return %0 : vector<[4]xi32>
}
"#,
            custom: r#"module {
  func.func @arm_sve_smmla(%arg0: vector<[16]xi8>, %arg1: vector<[16]xi8>, %arg2: vector<[4]xi32>) -> vector<[4]xi32> {
    %0 = arm_sve.smmla %arg2, %arg0, %arg1 : vector<[16]xi8> to vector<[4]xi32>
    return %0 : vector<[4]xi32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<[16]xi8>, vector<[16]xi8>, vector<[4]xi32>) -> vector<[4]xi32>, sym_name = "arm_sve_smmla"}> ({
  ^bb0(%arg0: vector<[16]xi8>, %arg1: vector<[16]xi8>, %arg2: vector<[4]xi32>):
    %0 = "arm_sve.smmla"(%arg2, %arg0, %arg1) : (vector<[4]xi32>, vector<[16]xi8>, vector<[16]xi8>) -> vector<[4]xi32>
    "func.return"(%0) : (vector<[4]xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept arm_sve_dialect_cover_9 {
            input: r#"func.func @arm_sve_ummla(%a: vector<[16]xi8>,
                    %b: vector<[16]xi8>,
                    %c: vector<[4]xi32>) -> vector<[4]xi32> {
  %0 = arm_sve.ummla %c, %a, %b :
             vector<[16]xi8> to vector<[4]xi32>
  return %0 : vector<[4]xi32>
}
"#,
            custom: r#"module {
  func.func @arm_sve_ummla(%arg0: vector<[16]xi8>, %arg1: vector<[16]xi8>, %arg2: vector<[4]xi32>) -> vector<[4]xi32> {
    %0 = arm_sve.ummla %arg2, %arg0, %arg1 : vector<[16]xi8> to vector<[4]xi32>
    return %0 : vector<[4]xi32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<[16]xi8>, vector<[16]xi8>, vector<[4]xi32>) -> vector<[4]xi32>, sym_name = "arm_sve_ummla"}> ({
  ^bb0(%arg0: vector<[16]xi8>, %arg1: vector<[16]xi8>, %arg2: vector<[4]xi32>):
    %0 = "arm_sve.ummla"(%arg2, %arg0, %arg1) : (vector<[4]xi32>, vector<[16]xi8>, vector<[16]xi8>) -> vector<[4]xi32>
    "func.return"(%0) : (vector<[4]xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept arm_sve_dialect_cover_10 {
            input: r#"func.func @arm_sve_usmmla(%a: vector<[16]xi8>,
                    %b: vector<[16]xi8>,
                    %c: vector<[4]xi32>) -> vector<[4]xi32> {
  %0 = arm_sve.usmmla %c, %a, %b :
             vector<[16]xi8> to vector<[4]xi32>
  return %0 : vector<[4]xi32>
}
"#,
            custom: r#"module {
  func.func @arm_sve_usmmla(%arg0: vector<[16]xi8>, %arg1: vector<[16]xi8>, %arg2: vector<[4]xi32>) -> vector<[4]xi32> {
    %0 = arm_sve.usmmla %arg2, %arg0, %arg1 : vector<[16]xi8> to vector<[4]xi32>
    return %0 : vector<[4]xi32>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<[16]xi8>, vector<[16]xi8>, vector<[4]xi32>) -> vector<[4]xi32>, sym_name = "arm_sve_usmmla"}> ({
  ^bb0(%arg0: vector<[16]xi8>, %arg1: vector<[16]xi8>, %arg2: vector<[4]xi32>):
    %0 = "arm_sve.usmmla"(%arg2, %arg0, %arg1) : (vector<[4]xi32>, vector<[16]xi8>, vector<[16]xi8>) -> vector<[4]xi32>
    "func.return"(%0) : (vector<[4]xi32>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept arm_sve_dialect_cover_11 {
            input: r#"func.func @arm_sve_zip_x4(
  %a: vector<[16]xi8>,
  %b: vector<[16]xi8>,
  %c: vector<[16]xi8>,
  %d: vector<[16]xi8>
) -> (vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi8>)
{
  %0, %1, %2, %3 = arm_sve.zip.x4 %a, %b, %c, %d : vector<[16]xi8>
  return %0, %1, %2, %3 : vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi8>
}
"#,
            custom: r#"module {
  func.func @arm_sve_zip_x4(%arg0: vector<[16]xi8>, %arg1: vector<[16]xi8>, %arg2: vector<[16]xi8>, %arg3: vector<[16]xi8>) -> (vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi8>) {
    %resultV1, %resultV2, %resultV3, %resultV4 = arm_sve.zip.x4 %arg0, %arg1, %arg2, %arg3 : vector<[16]xi8>
    return %resultV1, %resultV2, %resultV3, %resultV4 : vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi8>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi8>) -> (vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi8>), sym_name = "arm_sve_zip_x4"}> ({
  ^bb0(%arg0: vector<[16]xi8>, %arg1: vector<[16]xi8>, %arg2: vector<[16]xi8>, %arg3: vector<[16]xi8>):
    %0:4 = "arm_sve.zip.x4"(%arg0, %arg1, %arg2, %arg3) : (vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi8>) -> (vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi8>)
    "func.return"(%0#0, %0#1, %0#2, %0#3) : (vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi8>, vector<[16]xi8>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
        accept arm_sve_dialect_cover_12 {
            input: r#"func.func @arm_sve_dupq_lane(
  %v16i8: vector<[16]xi8>, %v8i16: vector<[8]xi16>,
  %v8f16: vector<[8]xf16>, %v8bf16: vector<[8]xbf16>,
  %v4i32: vector<[4]xi32>, %v4f32: vector<[4]xf32>,
  %v2i64: vector<[2]xi64>, %v2f64: vector<[2]xf64>)
  -> (vector<[16]xi8>, vector<[8]xi16>, vector<[8]xf16>, vector<[8]xbf16>,
      vector<[4]xi32>, vector<[4]xf32>, vector<[2]xi64>, vector<[2]xf64>) {
  %0 = arm_sve.dupq_lane %v16i8[0]  : vector<[16]xi8>
  %1 = arm_sve.dupq_lane %v8i16[1]  : vector<[8]xi16>
  %2 = arm_sve.dupq_lane %v8f16[2]  : vector<[8]xf16>
  %3 = arm_sve.dupq_lane %v8bf16[3] : vector<[8]xbf16>
  %4 = arm_sve.dupq_lane %v4i32[4]  : vector<[4]xi32>
  %5 = arm_sve.dupq_lane %v4f32[5]  : vector<[4]xf32>
  %6 = arm_sve.dupq_lane %v2i64[6]  : vector<[2]xi64>
  %7 = arm_sve.dupq_lane %v2f64[7]  : vector<[2]xf64>

  return %0, %1, %2, %3, %4, %5, %6, %7
    : vector<[16]xi8>, vector<[8]xi16>, vector<[8]xf16>, vector<[8]xbf16>,
      vector<[4]xi32>, vector<[4]xf32>, vector<[2]xi64>, vector<[2]xf64>
}
"#,
            custom: r#"module {
  func.func @arm_sve_dupq_lane(%arg0: vector<[16]xi8>, %arg1: vector<[8]xi16>, %arg2: vector<[8]xf16>, %arg3: vector<[8]xbf16>, %arg4: vector<[4]xi32>, %arg5: vector<[4]xf32>, %arg6: vector<[2]xi64>, %arg7: vector<[2]xf64>) -> (vector<[16]xi8>, vector<[8]xi16>, vector<[8]xf16>, vector<[8]xbf16>, vector<[4]xi32>, vector<[4]xf32>, vector<[2]xi64>, vector<[2]xf64>) {
    %0 = arm_sve.dupq_lane %arg0[0] : vector<[16]xi8>
    %1 = arm_sve.dupq_lane %arg1[1] : vector<[8]xi16>
    %2 = arm_sve.dupq_lane %arg2[2] : vector<[8]xf16>
    %3 = arm_sve.dupq_lane %arg3[3] : vector<[8]xbf16>
    %4 = arm_sve.dupq_lane %arg4[4] : vector<[4]xi32>
    %5 = arm_sve.dupq_lane %arg5[5] : vector<[4]xf32>
    %6 = arm_sve.dupq_lane %arg6[6] : vector<[2]xi64>
    %7 = arm_sve.dupq_lane %arg7[7] : vector<[2]xf64>
    return %0, %1, %2, %3, %4, %5, %6, %7 : vector<[16]xi8>, vector<[8]xi16>, vector<[8]xf16>, vector<[8]xbf16>, vector<[4]xi32>, vector<[4]xf32>, vector<[2]xi64>, vector<[2]xf64>
  }
}

"#,
            generic: r#""builtin.module"() ({
  "func.func"() <{function_type = (vector<[16]xi8>, vector<[8]xi16>, vector<[8]xf16>, vector<[8]xbf16>, vector<[4]xi32>, vector<[4]xf32>, vector<[2]xi64>, vector<[2]xf64>) -> (vector<[16]xi8>, vector<[8]xi16>, vector<[8]xf16>, vector<[8]xbf16>, vector<[4]xi32>, vector<[4]xf32>, vector<[2]xi64>, vector<[2]xf64>), sym_name = "arm_sve_dupq_lane"}> ({
  ^bb0(%arg0: vector<[16]xi8>, %arg1: vector<[8]xi16>, %arg2: vector<[8]xf16>, %arg3: vector<[8]xbf16>, %arg4: vector<[4]xi32>, %arg5: vector<[4]xf32>, %arg6: vector<[2]xi64>, %arg7: vector<[2]xf64>):
    %0 = "arm_sve.dupq_lane"(%arg0) <{lane = 0 : i64}> : (vector<[16]xi8>) -> vector<[16]xi8>
    %1 = "arm_sve.dupq_lane"(%arg1) <{lane = 1 : i64}> : (vector<[8]xi16>) -> vector<[8]xi16>
    %2 = "arm_sve.dupq_lane"(%arg2) <{lane = 2 : i64}> : (vector<[8]xf16>) -> vector<[8]xf16>
    %3 = "arm_sve.dupq_lane"(%arg3) <{lane = 3 : i64}> : (vector<[8]xbf16>) -> vector<[8]xbf16>
    %4 = "arm_sve.dupq_lane"(%arg4) <{lane = 4 : i64}> : (vector<[4]xi32>) -> vector<[4]xi32>
    %5 = "arm_sve.dupq_lane"(%arg5) <{lane = 5 : i64}> : (vector<[4]xf32>) -> vector<[4]xf32>
    %6 = "arm_sve.dupq_lane"(%arg6) <{lane = 6 : i64}> : (vector<[2]xi64>) -> vector<[2]xi64>
    %7 = "arm_sve.dupq_lane"(%arg7) <{lane = 7 : i64}> : (vector<[2]xf64>) -> vector<[2]xf64>
    "func.return"(%0, %1, %2, %3, %4, %5, %6, %7) : (vector<[16]xi8>, vector<[8]xi16>, vector<[8]xf16>, vector<[8]xbf16>, vector<[4]xi32>, vector<[4]xf32>, vector<[2]xi64>, vector<[2]xf64>) -> ()
  }) : () -> ()
}) : () -> ()

"#,
        }
    }
}
