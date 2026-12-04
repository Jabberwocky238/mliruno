use crate::Str;
use core::fmt;
use core::fmt::Write;
use alloc::format;
use crate::Attribute;
use crate::Extended;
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
        #[mlir::op($name, format = "$lhs `,` $rhs attr-dict", results(ty) $(, $($traits_effects)*)?)]
        pub struct $ty<'a> {
            #[slot(ty)]
            pub lhs: ValueId,
            #[slot(ty)]
            pub rhs: ValueId,
            #[dtype(is = index)]
            pub ty: Type<'a>,
        }
    )*};
}

macro_rules! casts {
    ($($ty:ident = $name:literal $([$($traits_effects:tt)*])?),* $(,)?) => {$(
        #[mlir::op($name, format = "$input attr-dict `:` type($input) `to` type($output)", results(output) $(, $($traits_effects)*)?)]
        pub struct $ty<'a> {
            #[slot(in_ty)]
            pub input: ValueId,
            pub in_ty: Type<'a>,
            pub output: Type<'a>,
        }
    )*};
}

binops! {
    AddOp = "index.add" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsCommutative), effects()], SubOp = "index.sub" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects()], MulOp = "index.mul" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsCommutative), effects()], DivSOp = "index.divs" [effects()], DivUOp = "index.divu" [effects()],
    CeilDivSOp = "index.ceildivs" [effects()], CeilDivUOp = "index.ceildivu" [effects()], FloorDivSOp = "index.floordivs" [effects()], RemSOp = "index.rems" [effects()],
    RemUOp = "index.remu" [effects()], MaxSOp = "index.maxs" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsCommutative), effects()], MaxUOp = "index.maxu" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsCommutative), effects()], MinSOp = "index.mins" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsCommutative), effects()], MinUOp = "index.minu" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsCommutative), effects()],
    ShlOp = "index.shl" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects()], ShrSOp = "index.shrs" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects()], ShrUOp = "index.shru" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects()], AndOp = "index.and" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsCommutative), effects()], OrOp = "index.or" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsCommutative), effects()],
    XOrOp = "index.xor" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsCommutative), effects()],
}

casts! { CastSOp = "index.casts" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects()], CastUOp = "index.castu" [traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects()] }

#[mlir::op("index.constant", format = "attr-dict $value", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, ConstantLike), effects())]
pub struct ConstantOp<'a> {
    #[attr(int = "index")]
    pub value: i64,
    #[dtype(is = index)]
    pub result: Type<'a>,
}

#[mlir::op("index.bool.constant", format = "attr-dict $value", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, ConstantLike), effects())]
pub struct BoolConstantOp<'a> {
    pub value: Attribute<'a>,
    #[dtype(is = i1)]
    pub result: Type<'a>,
}

#[mlir::op("index.sizeof", format = "attr-dict", results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects())]
pub struct SizeOfOp<'a> {
    #[dtype(is = index)]
    pub result: Type<'a>,
}

#[mlir::op("index.cmp", custom, results(result), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects())]
pub struct CmpOp<'a> {
    pub pred: Attribute<'a>,
    #[slot(ty)]
    pub lhs: ValueId,
    #[slot(ty)]
    pub rhs: ValueId,
    pub ty: Type<'a>,
    pub result: Type<'a>,
}

impl CmpOp<'_> {
    #[inline]
    fn predicate(&self) -> Option<&str> {
        let Attribute::Extended { ext, ty: None } = &self.pred else { return None };
        let Extended { name, body: Some(body), .. } = &**ext else { return None };
        (name == "index").then_some(())?;
        body.strip_prefix("<cmp_predicate ")?.strip_suffix('>')
    }
}

impl Print for CmpOp<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        if self.ty != Type::Index || self.result != Type::I1 {
            return Err(fmt::Error);
        }
        p.op_name(Self::spec().name)?;
        let ids = p.ids();
        write!(p, " {}({}, {})", self.predicate().ok_or(fmt::Error)?, ids.v(self.lhs), ids.v(self.rhs))?;
        p.attr_dict("", &self.attrs, &[])?;
        p.loc(&self.loc)
    }
}

impl Parse for CmpOp<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        let predicate = p.ident()?;
        p.expect("(")?;
        let lhs = p.value()?;
        p.expect(",")?;
        let rhs = p.value()?;
        p.expect(")")?;
        let pred = Attribute::Extended { ext: alloc::boxed::Box::new(Extended { name: Str::Borrowed("index"), body: Some(Str::Owned(format!("<cmp_predicate {predicate}>"))), params: alloc::vec::Vec::new() }), ty: None };
        let op = CmpOp { pred, lhs, rhs, ty: Type::Index, result: Type::I1, attrs: p.opt_dict()?, loc: p.opt_loc()? };
        Self::owned(op, p)
    }
}

#[mlir::dialect(
    "index",
    ops = [AddOp, SubOp, MulOp, DivSOp, DivUOp, CeilDivSOp, CeilDivUOp, FloorDivSOp, RemSOp, RemUOp, MaxSOp, MaxUOp, MinSOp, MinUOp, ShlOp, ShrSOp, ShrUOp, AndOp, OrOp, XOrOp, CastSOp, CastUOp, ConstantOp, BoolConstantOp, SizeOfOp, CmpOp],
    materializer
)]
pub struct IndexDialect;
