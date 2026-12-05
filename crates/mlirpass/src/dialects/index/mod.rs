//! mlirpass's side of MLIR 23.1.5's `index` dialect: the folds of its ops (one file each, sharing
//! `_fold.rs`) and how it makes constants (`index.constant`)

use mlircontext::{Contains, Registry};
use mlirformat::index::{ConstantOp, AddOp, SubOp, MulOp, DivSOp, DivUOp, RemSOp, RemUOp, MaxSOp, MaxUOp, MinSOp, MinUOp, ShlOp, ShrSOp, ShrUOp, AndOp, OrOp, XOrOp};

use crate::rewrite::DialectRewrites;

mod _fold;
mod constant;
mod add;
mod sub;
mod mul;
mod divs;
mod divu;
mod rems;
mod remu;
mod maxs;
mod maxu;
mod mins;
mod minu;
mod shl;
mod shrs;
mod shru;
mod and;
mod or;
mod xor;

pub use _fold::IndexConstants;

impl<'a, O: Registry + Contains<ConstantOp<'a>> + Contains<AddOp<'a>> + Contains<SubOp<'a>> + Contains<MulOp<'a>> + Contains<DivSOp<'a>> + Contains<DivUOp<'a>> + Contains<RemSOp<'a>> + Contains<RemUOp<'a>> + Contains<MaxSOp<'a>> + Contains<MaxUOp<'a>> + Contains<MinSOp<'a>> + Contains<MinUOp<'a>> + Contains<ShlOp<'a>> + Contains<ShrSOp<'a>> + Contains<ShrUOp<'a>> + Contains<AndOp<'a>> + Contains<OrOp<'a>> + Contains<XOrOp<'a>>> DialectRewrites<'a, O> for mlirformat::index::IndexDialect<'a> {
    type Folds = (ConstantOp<'a>, (AddOp<'a>, (SubOp<'a>, (MulOp<'a>, (DivSOp<'a>, (DivUOp<'a>, (RemSOp<'a>, (RemUOp<'a>, (MaxSOp<'a>, (MaxUOp<'a>, (MinSOp<'a>, (MinUOp<'a>, (ShlOp<'a>, (ShrSOp<'a>, (ShrUOp<'a>, (AndOp<'a>, (OrOp<'a>, (XOrOp<'a>, ()))))))))))))))))));
    type Canonicalizations = ();
    type Constants = IndexConstants;

    // upstream's inliner interface of the dialect: its ops may be inlined anywhere

    fn is_legal_to_inline_op(_: &mlircontext::SSA<'a, O>, _: mlircontext::OpId, _: mlircontext::RegionId, _: bool) -> bool {
        true
    }

    fn is_legal_to_inline_region(_: &mlircontext::SSA<'a, O>, _: mlircontext::RegionId, _: mlircontext::RegionId, _: bool) -> bool {
        true
    }
}

// The dialect's ops of mlirpass's interfaces (none listed yet)
mlirpass::interfaces!(mlirformat::index::IndexDialect {});
