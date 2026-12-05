//! mlirpass's side of MLIR 23.1.5's `arith` dialect: the folds of its ops (one file each, sharing
//! `_fold.rs`), how it makes constants (`arith.constant`). its canonicalization patterns (each
//! in its root op's file, sharing `_canonicalize.rs`).

use mlircontext::{Attribute, Contains, Registry, Type, ValueId};
use mlirformat::arith::{AddF, AddI, AddUIExtended, AndI, Bitcast, CeilDivSI, CeilDivUI, CmpF, CmpI, Constant, ConvertF, DivF, DivSI, DivUI, ExtF, ExtSI, ExtUI, FPToSI, FPToUI, FloorDivSI, FlushDenormals, IndexCast, IndexCastUI, MaxNumF, MaxSI, MaxUI, MaximumF, MinNumF, MinSI, MinUI, MinimumF, MulF, MulI, MulSIExtended, MulUIExtended, NegF, OrI, RemF, RemSI, RemUI, SIToFP, Select, ShLI, ShRSI, ShRUI, SubF, SubI, SubUIExtended, TruncF, TruncI, UIToFP, XOrI, ConstantParts};

use crate::rewrite::{Canonicalize, DialectRewrites, Materialize, Rewriter};

mod _canonicalize;
mod _fastmath;
mod _fold;
mod constant;
mod addi;
mod subi;
mod muli;
mod divui;
mod divsi;
mod ceildivui;
mod ceildivsi;
mod floordivsi;
mod remui;
mod remsi;
mod andi;
mod ori;
mod xori;
mod negf;
mod addf;
mod subf;
mod maximumf;
mod minimumf;
mod maxnumf;
mod minnumf;
mod maxsi;
mod maxui;
mod minsi;
mod minui;
mod mulf;
mod divf;
mod flush_denormals;
mod convertf;
mod remf;
mod extui;
mod extsi;
mod trunci;
mod extf;
mod truncf;
mod uitofp;
mod sitofp;
mod fptoui;
mod fptosi;
mod index_cast;
mod index_castui;
mod bitcast;
mod cmpi;
mod cmpf;
mod select;
mod shli;
mod shrui;
mod shrsi;
mod addui_extended;
mod subui_extended;
mod mulsi_extended;
mod mului_extended;

use _fold::ArithRegistry;
pub(crate) use _fastmath::Fmf;
pub(crate) use _fold::{float_layout, Folder};

impl<'a, O: ArithRegistry<'a> + Contains<Constant<'a>> + Contains<AddI<'a>> + Contains<SubI<'a>> + Contains<MulI<'a>> + Contains<DivUI<'a>> + Contains<DivSI<'a>> + Contains<CeilDivUI<'a>> + Contains<CeilDivSI<'a>> + Contains<FloorDivSI<'a>> + Contains<RemUI<'a>> + Contains<RemSI<'a>> + Contains<AndI<'a>> + Contains<OrI<'a>> + Contains<XOrI<'a>> + Contains<NegF<'a>> + Contains<AddF<'a>> + Contains<SubF<'a>> + Contains<MaximumF<'a>> + Contains<MinimumF<'a>> + Contains<MaxNumF<'a>> + Contains<MinNumF<'a>> + Contains<MaxSI<'a>> + Contains<MaxUI<'a>> + Contains<MinSI<'a>> + Contains<MinUI<'a>> + Contains<MulF<'a>> + Contains<DivF<'a>> + Contains<FlushDenormals<'a>> + Contains<ConvertF<'a>> + Contains<RemF<'a>> + Contains<ExtUI<'a>> + Contains<ExtSI<'a>> + Contains<TruncI<'a>> + Contains<ExtF<'a>> + Contains<TruncF<'a>> + Contains<UIToFP<'a>> + Contains<SIToFP<'a>> + Contains<FPToUI<'a>> + Contains<FPToSI<'a>> + Contains<IndexCast<'a>> + Contains<IndexCastUI<'a>> + Contains<Bitcast<'a>> + Contains<CmpI<'a>> + Contains<CmpF<'a>> + Contains<Select<'a>> + Contains<ShLI<'a>> + Contains<ShRUI<'a>> + Contains<ShRSI<'a>> + Contains<AddUIExtended<'a>> + Contains<SubUIExtended<'a>> + Contains<MulSIExtended<'a>> + Contains<MulUIExtended<'a>>> DialectRewrites<'a, O> for mlirformat::arith::ArithDialect<'a> {
    type Folds = (Constant<'a>, (AddI<'a>, (SubI<'a>, (MulI<'a>, (DivUI<'a>, (DivSI<'a>, (CeilDivUI<'a>, (CeilDivSI<'a>, (FloorDivSI<'a>, (RemUI<'a>, (RemSI<'a>, (AndI<'a>, (OrI<'a>, (XOrI<'a>, (NegF<'a>, (AddF<'a>, (SubF<'a>, (MaximumF<'a>, (MinimumF<'a>, (MaxNumF<'a>, (MinNumF<'a>, (MaxSI<'a>, (MaxUI<'a>, (MinSI<'a>, (MinUI<'a>, (MulF<'a>, (DivF<'a>, (FlushDenormals<'a>, (ConvertF<'a>, (RemF<'a>, (ExtUI<'a>, (ExtSI<'a>, (TruncI<'a>, (ExtF<'a>, (TruncF<'a>, (UIToFP<'a>, (SIToFP<'a>, (FPToUI<'a>, (FPToSI<'a>, (IndexCast<'a>, (IndexCastUI<'a>, (Bitcast<'a>, (CmpI<'a>, (CmpF<'a>, (Select<'a>, (ShLI<'a>, (ShRUI<'a>, (ShRSI<'a>, (AddUIExtended<'a>, (SubUIExtended<'a>, (MulSIExtended<'a>, (MulUIExtended<'a>, ()))))))))))))))))))))))))))))))))))))))))))))))))))));
    type Canonicalizations = crate::rewrite::BothPatterns<<AddI<'a> as Canonicalize<'a, O>>::Patterns, crate::rewrite::BothPatterns<<AddUIExtended<'a> as Canonicalize<'a, O>>::Patterns, crate::rewrite::BothPatterns<<AndI<'a> as Canonicalize<'a, O>>::Patterns, crate::rewrite::BothPatterns<<Bitcast<'a> as Canonicalize<'a, O>>::Patterns, crate::rewrite::BothPatterns<<CmpF<'a> as Canonicalize<'a, O>>::Patterns, crate::rewrite::BothPatterns<<CmpI<'a> as Canonicalize<'a, O>>::Patterns, crate::rewrite::BothPatterns<<DivF<'a> as Canonicalize<'a, O>>::Patterns, crate::rewrite::BothPatterns<<ExtSI<'a> as Canonicalize<'a, O>>::Patterns, crate::rewrite::BothPatterns<<IndexCast<'a> as Canonicalize<'a, O>>::Patterns, crate::rewrite::BothPatterns<<IndexCastUI<'a> as Canonicalize<'a, O>>::Patterns, crate::rewrite::BothPatterns<<MulF<'a> as Canonicalize<'a, O>>::Patterns, crate::rewrite::BothPatterns<<MulI<'a> as Canonicalize<'a, O>>::Patterns, crate::rewrite::BothPatterns<<MulSIExtended<'a> as Canonicalize<'a, O>>::Patterns, crate::rewrite::BothPatterns<<MulUIExtended<'a> as Canonicalize<'a, O>>::Patterns, crate::rewrite::BothPatterns<<OrI<'a> as Canonicalize<'a, O>>::Patterns, crate::rewrite::BothPatterns<<SIToFP<'a> as Canonicalize<'a, O>>::Patterns, crate::rewrite::BothPatterns<<Select<'a> as Canonicalize<'a, O>>::Patterns, crate::rewrite::BothPatterns<<SubF<'a> as Canonicalize<'a, O>>::Patterns, crate::rewrite::BothPatterns<<SubI<'a> as Canonicalize<'a, O>>::Patterns, crate::rewrite::BothPatterns<<SubUIExtended<'a> as Canonicalize<'a, O>>::Patterns, crate::rewrite::BothPatterns<<TruncF<'a> as Canonicalize<'a, O>>::Patterns, crate::rewrite::BothPatterns<<TruncI<'a> as Canonicalize<'a, O>>::Patterns, crate::rewrite::BothPatterns<<UIToFP<'a> as Canonicalize<'a, O>>::Patterns, crate::rewrite::BothPatterns<<XOrI<'a> as Canonicalize<'a, O>>::Patterns, ()>>>>>>>>>>>>>>>>>>>>>>>>;
    type Constants = ArithConstants;

    // upstream's inliner interface of the dialect: its ops may be inlined anywhere

    fn is_legal_to_inline_op(_: &mlircontext::SSA<'a, O>, _: mlircontext::OpId, _: mlircontext::RegionId, _: bool) -> bool {
        true
    }
}

/// arith's constants (upstream `ArithDialect::materializeConstant`): an `arith.constant` of the
/// value, of the result's type
pub struct ArithConstants;

impl<'a, O: Registry + Contains<Constant<'a>>> Materialize<'a, O> for ArithConstants {
    fn materialize(r: &mut Rewriter<'_, 'a, O>, value: &Attribute<'a>, ty: &Type<'a>) -> Option<ValueId> {
        let state = Constant::state(ConstantParts { result: ty.clone() }, alloc::vec::Vec::new(), None);
        Some(r.put(Constant { value: value.clone() }, state))
    }
}

// The dialect's ops of mlirpass's interfaces (none listed yet)
mlirpass::interfaces!(mlirformat::arith::ArithDialect {});
