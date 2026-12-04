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

macro_rules! binops {
    ($($ty:ident = $name:literal $([$($traits_effects:tt)*])?),* $(,)?) => {$(
        #[mlir::op($name, format = "$lhs `,` $rhs attr-dict `:` type($result)", results(result) $(, $($traits_effects)*)?)]
        pub struct $ty<'a> {
            #[slot(result)]
            pub lhs: ValueId,
            #[slot(result)]
            pub rhs: ValueId,
            pub result: Type<'a>,
        }
    )*};
}

macro_rules! flagged {
    ($format:literal, $field:ident = $key:literal, $attr:literal: $($ty:ident = $name:literal $([$($traits_effects:tt)*])?),* $(,)?) => {$(
        #[mlir::op($name, format = $format, results(result) $(, $($traits_effects)*)?)]
        pub struct $ty<'a> {
            #[slot(result)]
            pub lhs: ValueId,
            #[slot(result)]
            pub rhs: ValueId,
            #[attr(name = $key, dialect = $attr, default = "<none>")]
            pub $field: Option<Attribute<'a>>,
            pub result: Type<'a>,
        }
    )*};
}

macro_rules! exact {
    ($($ty:ident = $name:literal $([$($traits_effects:tt)*])?),* $(,)?) => {$(
        #[mlir::op($name, format = "$lhs `,` $rhs (`exact` $isExact^)? attr-dict `:` type($result)", results(result) $(, $($traits_effects)*)?)]
        pub struct $ty<'a> {
            #[slot(result)]
            pub lhs: ValueId,
            #[slot(result)]
            pub rhs: ValueId,
            #[attr(name = "isExact")]
            pub is_exact: bool,
            pub result: Type<'a>,
        }
    )*};
}

macro_rules! casts {
    ($($ty:ident = $name:literal $([$($traits_effects:tt)*])?),* $(,)?) => {$(
        #[mlir::op($name, format = "$in attr-dict `:` type($in) `to` type($out)", results(out) $(, $($traits_effects)*)?)]
        pub struct $ty<'a> {
            #[slot(in_ty, name = "in")]
            pub input: ValueId,
            pub in_ty: Type<'a>,
            pub out: Type<'a>,
        }
    )*};
}

macro_rules! rounded {
    ($($ty:ident = $name:literal $([$($traits_effects:tt)*])?),* $(,)?) => {$(
        #[mlir::op($name, format = "$lhs `,` $rhs ($roundingmode^)? (`fastmath` `` $fastmath^)? attr-dict `:` type($result)", results(result) $(, $($traits_effects)*)?)]
        pub struct $ty<'a> {
            #[slot(result)]
            pub lhs: ValueId,
            #[slot(result)]
            pub rhs: ValueId,
            #[attr(dialect = "arith.fastmath", default = "<none>")]
            pub fastmath: Option<Attribute<'a>>,
            #[attr(int = "i32")]
            pub roundingmode: Option<RoundingMode>,
            pub result: Type<'a>,
        }
    )*};
}

macro_rules! nneg_casts {
    ($($ty:ident = $name:literal $([$($traits_effects:tt)*])?),* $(,)?) => {$(
        #[mlir::op($name, format = "$in (`nneg` $nonNeg^)? attr-dict `:` type($in) `to` type($out)", results(out) $(, $($traits_effects)*)?)]
        pub struct $ty<'a> {
            #[slot(in_ty, name = "in")]
            pub input: ValueId,
            #[attr(name = "nonNeg")]
            pub non_neg: bool,
            pub in_ty: Type<'a>,
            pub out: Type<'a>,
        }
    )*};
}

macro_rules! predicates {
    ($($(#[$m:meta])* $ty:ident { $($case:ident $(= $kw:literal)?),* $(,)? })*) => {$(
        $(#[$m])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, mlir::Cases)]
        #[allow(non_camel_case_types)]
        pub enum $ty { $($(#[serde(rename = $kw)])? $case),* }
    )*};
}

binops! {
    AndI = "arith.andi" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, IsCommutative, IsIdempotent, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable), effects()], OrI = "arith.ori" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, IsCommutative, IsIdempotent, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable), effects()], XOrI = "arith.xori" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, IsCommutative, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable), effects()],
    MaxSI = "arith.maxsi" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, IsCommutative, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable), effects()], MaxUI = "arith.maxui" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, IsCommutative, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable), effects()], MinSI = "arith.minsi" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, IsCommutative, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable), effects()], MinUI = "arith.minui" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, IsCommutative, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable), effects()],
    RemSI = "arith.remsi" [traits(ConditionallySpeculatable, Elementwise, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable), effects()], RemUI = "arith.remui" [traits(ConditionallySpeculatable, Elementwise, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable), effects()],
    CeilDivSI = "arith.ceildivsi" [traits(ConditionallySpeculatable, Elementwise, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable), effects()], CeilDivUI = "arith.ceildivui" [traits(ConditionallySpeculatable, Elementwise, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable), effects()], FloorDivSI = "arith.floordivsi" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable), effects()],
}

exact! {
    DivSI = "arith.divsi" [traits(ConditionallySpeculatable, Elementwise, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable), effects()], DivUI = "arith.divui" [traits(ConditionallySpeculatable, Elementwise, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable), effects()], ShRSI = "arith.shrsi" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable), effects()], ShRUI = "arith.shrui" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable), effects()],
}

flagged! { "$lhs `,` $rhs (`overflow` `` $overflowFlags^)? attr-dict `:` type($result)", overflow_flags = "overflowFlags", "arith.overflow":
    AddI = "arith.addi" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, IsCommutative, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable), effects()], SubI = "arith.subi" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable), effects()], MulI = "arith.muli" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, IsCommutative, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable), effects()], ShLI = "arith.shli" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable), effects()],
}

flagged! { "$lhs `,` $rhs (`fastmath` `` $fastmath^)? attr-dict `:` type($result)", fastmath = "fastmath", "arith.fastmath":
    RemF = "arith.remf" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable), effects()],
    MaximumF = "arith.maximumf" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, IsCommutative, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable), effects()], MinimumF = "arith.minimumf" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, IsCommutative, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable), effects()], MaxNumF = "arith.maxnumf" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, IsCommutative, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable), effects()], MinNumF = "arith.minnumf" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, IsCommutative, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable), effects()],
}

rounded! { AddF = "arith.addf" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, IsCommutative, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable), effects()], SubF = "arith.subf" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable), effects()], MulF = "arith.mulf" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, IsCommutative, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable), effects()], DivF = "arith.divf" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable), effects()] }

nneg_casts! { IndexCastUI = "arith.index_castui" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultShape, Scalarizable, Tensorizable, Vectorizable), effects()], ExtUI = "arith.extui" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultShape, Scalarizable, Tensorizable, Vectorizable), effects()], UIToFP = "arith.uitofp" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultShape, Scalarizable, Tensorizable, Vectorizable), effects()] }

casts! {
    IndexCast = "arith.index_cast" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultShape, Scalarizable, Tensorizable, Vectorizable), effects()], ExtSI = "arith.extsi" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultShape, Scalarizable, Tensorizable, Vectorizable), effects()],
    SIToFP = "arith.sitofp" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultShape, Scalarizable, Tensorizable, Vectorizable), effects()], FPToSI = "arith.fptosi" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultShape, Scalarizable, Tensorizable, Vectorizable), effects()], FPToUI = "arith.fptoui" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultShape, Scalarizable, Tensorizable, Vectorizable), effects()], Bitcast = "arith.bitcast" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultShape, Scalarizable, Tensorizable, Vectorizable), effects()],
}

predicates! {
    CmpIPredicate { eq, ne, slt, sle, sgt, sge, ult, ule, ugt, uge }
    CmpFPredicate {
        AlwaysFalse = "false", oeq, ogt, oge, olt, ole, one, ord, ueq, ugt, uge, ult, ule, une, uno, AlwaysTrue = "true",
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, mlir::Cases)]
#[allow(non_camel_case_types)]
pub enum RoundingMode {
    to_nearest_even,
    downward,
    upward,
    toward_zero,
    to_nearest_away,
}

#[mlir::op("arith.extf", format = "$in (`fastmath` `` $fastmath^)? attr-dict `:` type($in) `to` type($out)", results(out), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultShape, Scalarizable, Tensorizable, Vectorizable), effects())]
pub struct ExtF<'a> {
    #[slot(in_ty, name = "in")]
    pub input: ValueId,
    #[attr(dialect = "arith.fastmath")]
    pub fastmath: Option<Attribute<'a>>,
    pub in_ty: Type<'a>,
    pub out: Type<'a>,
}

#[mlir::op(
    "arith.truncf",
    format = "$in ($roundingmode^)? (`fastmath` `` $fastmath^)? attr-dict `:` type($in) `to` type($out)",
    results(out)
)]
pub struct TruncF<'a> {
    #[slot(in_ty, name = "in")]
    pub input: ValueId,
    #[attr(int = "i32")]
    pub roundingmode: Option<RoundingMode>,
    #[attr(dialect = "arith.fastmath")]
    pub fastmath: Option<Attribute<'a>>,
    pub in_ty: Type<'a>,
    pub out: Type<'a>,
}

#[mlir::op("arith.select", custom, results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, Scalarizable, Tensorizable, Vectorizable), effects())]
pub struct Select<'a> {
    #[slot(condition_ty)]
    pub condition: ValueId,
    #[slot(result, name = "trueValue")]
    pub true_value: ValueId,
    #[slot(result, name = "falseValue")]
    pub false_value: ValueId,
    pub condition_ty: Type<'a>,
    pub result: Type<'a>,
}

impl Print for Select<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        p.op_name(Self::spec().name)?;
        let ids = p.ids();
        write!(p, " {}, {}, {}", ids.v(self.condition), ids.v(self.true_value), ids.v(self.false_value))?;
        p.attr_dict("", &self.attrs, &[])?;
        match self.condition_ty {
            Type::I1 => write!(p, " : {}", self.result)?,
            ref c => write!(p, " : {c}, {}", self.result)?,
        }
        p.loc(&self.loc)
    }
}

impl Parse for Select<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        let condition = p.value()?;
        p.expect(",")?;
        let true_value = p.value()?;
        p.expect(",")?;
        let false_value = p.value()?;
        let attrs = p.opt_dict()?;
        p.expect(":")?;
        let first = p.ty()?;
        let (condition_ty, result) = if p.eat(",") { (first, p.ty()?) } else { (Type::I1, first) };
        let op = Select { condition, true_value, false_value, condition_ty, result, attrs, loc: p.opt_loc()? };
        Self::owned(op, p)
    }
}

macro_rules! float_unary {
    ($($ty:ident = $name:literal $([$($traits_effects:tt)*])?),* $(,)?) => {$(
        #[mlir::op($name, format = "$operand (`fastmath` `` $fastmath^)? attr-dict `:` type($result)", results(result) $(, $($traits_effects)*)?)]
        pub struct $ty<'a> {
            #[slot(result)]
            pub operand: ValueId,
            #[attr(dialect = "arith.fastmath", default = "<none>")]
            pub fastmath: Option<Attribute<'a>>,
            pub result: Type<'a>,
        }
    )*};
}

float_unary! { NegF = "arith.negf" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable), effects()], FlushDenormals = "arith.flush_denormals" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultType, Scalarizable, Tensorizable, Vectorizable), effects()] }

#[mlir::op("arith.cmpi", format = "$predicate `,` $lhs `,` $rhs attr-dict `:` type($lhs)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameTypeOperands, Scalarizable, Tensorizable, Vectorizable), effects())]
pub struct CmpI<'a> {
    pub predicate: CmpIPredicate,
    #[slot(ty)]
    pub lhs: ValueId,
    #[slot(ty)]
    pub rhs: ValueId,
    pub ty: Type<'a>,
    #[dtype(i1 = ty)]
    pub result: Type<'a>,
}

#[mlir::op("arith.cmpf", format = "$predicate `,` $lhs `,` $rhs (`fastmath` `` $fastmath^)? attr-dict `:` type($lhs)", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameTypeOperands, Scalarizable, Tensorizable, Vectorizable), effects())]
pub struct CmpF<'a> {
    pub predicate: CmpFPredicate,
    #[slot(ty)]
    pub lhs: ValueId,
    #[slot(ty)]
    pub rhs: ValueId,
    #[attr(dialect = "arith.fastmath", default = "<none>")]
    pub fastmath: Option<Attribute<'a>>,
    pub ty: Type<'a>,
    #[dtype(i1 = ty)]
    pub result: Type<'a>,
}

#[mlir::op("arith.constant", format = "attr-dict $value", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, ConstantLike), effects())]
pub struct Constant<'a> {
    pub value: Attribute<'a>,
    #[dtype(of = value)]
    pub result: Type<'a>,
}

#[mlir::op("arith.trunci", format = "$in (`overflow` `` $overflowFlags^)? attr-dict `:` type($in) `to` type($out)", results(out), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, SameOperandsAndResultShape, Scalarizable, Tensorizable, Vectorizable), effects())]
pub struct TruncI<'a> {
    #[slot(in_ty, name = "in")]
    pub input: ValueId,
    #[attr(dialect = "arith.overflow", default = "<none>", name = "overflowFlags")]
    pub overflow_flags: Option<Attribute<'a>>,
    pub in_ty: Type<'a>,
    pub out: Type<'a>,
}

macro_rules! extended_mul {
    ($($ty:ident = $name:literal $([$($traits_effects:tt)*])?),* $(,)?) => {$(
        #[mlir::op($name, format = "$lhs `,` $rhs attr-dict `:` type($lhs)", results(low, high) $(, $($traits_effects)*)?)]
        pub struct $ty<'a> {
            #[slot(low)]
            pub lhs: ValueId,
            #[slot(low)]
            pub rhs: ValueId,
            pub low: Type<'a>,
            #[dtype(eq = low)]
            pub high: Type<'a>,
        }
    )*};
}

extended_mul! { MulSIExtended = "arith.mulsi_extended" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, IsCommutative, Scalarizable, Tensorizable, Vectorizable), effects()], MulUIExtended = "arith.mului_extended" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, IsCommutative, Scalarizable, Tensorizable, Vectorizable), effects()] }

#[mlir::op("arith.addui_extended", format = "$lhs `,` $rhs attr-dict `:` type($sum) `,` type($overflow)", results(sum, overflow), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, IsCommutative, Scalarizable, Tensorizable, Vectorizable), effects())]
pub struct AddUIExtended<'a> {
    #[slot(sum)]
    pub lhs: ValueId,
    #[slot(sum)]
    pub rhs: ValueId,
    pub sum: Type<'a>,
    pub overflow: Type<'a>,
}

#[mlir::op("arith.subui_extended", format = "$lhs `,` $rhs attr-dict `:` type($diff) `,` type($borrow)", results(diff, borrow), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, Elementwise, Scalarizable, Tensorizable, Vectorizable), effects())]
pub struct SubUIExtended<'a> {
    #[slot(diff)]
    pub lhs: ValueId,
    #[slot(diff)]
    pub rhs: ValueId,
    pub diff: Type<'a>,
    pub borrow: Type<'a>,
}

#[mlir::op(
    "arith.convertf",
    format = "$in ($roundingmode^)? (`fastmath` `` $fastmath^)? attr-dict `:` type($in) `to` type($out)",
    results(out)
)]
pub struct ConvertF<'a> {
    #[slot(in_ty, name = "in")]
    pub input: ValueId,
    #[attr(int = "i32")]
    pub roundingmode: Option<RoundingMode>,
    #[attr(dialect = "arith.fastmath")]
    pub fastmath: Option<Attribute<'a>>,
    pub in_ty: Type<'a>,
    pub out: Type<'a>,
}

#[mlir::op(
    "arith.scaling_extf",
    format = "$in `,` $scale (`fastmath` `` $fastmath^)? attr-dict `:` type($in) `,` type($scale) `to` type($out)",
    results(out)
)]
pub struct ScalingExtF<'a> {
    #[slot(in_ty, name = "in")]
    pub input: ValueId,
    #[slot(scale_ty)]
    pub scale: ValueId,
    #[attr(dialect = "arith.fastmath")]
    pub fastmath: Option<Attribute<'a>>,
    pub in_ty: Type<'a>,
    pub scale_ty: Type<'a>,
    pub out: Type<'a>,
}

#[mlir::op(
    "arith.scaling_truncf",
    format = "$in `,` $scale ($roundingmode^)? (`fastmath` `` $fastmath^)? attr-dict `:` type($in) `,` type($scale) `to` type($out)",
    results(out)
)]
pub struct ScalingTruncF<'a> {
    #[slot(in_ty, name = "in")]
    pub input: ValueId,
    #[slot(scale_ty)]
    pub scale: ValueId,
    #[attr(int = "i32")]
    pub roundingmode: Option<RoundingMode>,
    #[attr(dialect = "arith.fastmath")]
    pub fastmath: Option<Attribute<'a>>,
    pub in_ty: Type<'a>,
    pub scale_ty: Type<'a>,
    pub out: Type<'a>,
}

#[mlir::dialect(
    "arith",
    ops = [AndI, OrI, XOrI, MaxSI, MaxUI, MinSI, MinUI, DivSI, DivUI, RemSI, RemUI, CeilDivSI, CeilDivUI, FloorDivSI, ShRSI, ShRUI, AddI, SubI, MulI, ShLI, AddF, SubF, MulF, DivF, RemF, MaximumF, MinimumF, MaxNumF, MinNumF, IndexCast, IndexCastUI, ExtSI, ExtUI, SIToFP, UIToFP, FPToSI, FPToUI, Bitcast, NegF, CmpI, CmpF, Constant, ExtF, TruncF, Select, TruncI, MulSIExtended, MulUIExtended, AddUIExtended, SubUIExtended, FlushDenormals, ConvertF, ScalingExtF, ScalingTruncF],
    materializer
)]
pub struct ArithDialect;
