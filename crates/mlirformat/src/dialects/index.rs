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



#[mlir::op("index.add", format = "$lhs `,` $rhs attr-dict", results(ty), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsCommutative), effects())]
pub struct AddOp<'a> {
    #[slot(ty)]
    pub lhs: ValueId,
    #[slot(ty)]
    pub rhs: ValueId,
    #[dtype(is = index)]
    pub ty: Type<'a>,
}
#[mlir::op("index.sub", format = "$lhs `,` $rhs attr-dict", results(ty), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects())]
pub struct SubOp<'a> {
    #[slot(ty)]
    pub lhs: ValueId,
    #[slot(ty)]
    pub rhs: ValueId,
    #[dtype(is = index)]
    pub ty: Type<'a>,
}
#[mlir::op("index.mul", format = "$lhs `,` $rhs attr-dict", results(ty), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsCommutative), effects())]
pub struct MulOp<'a> {
    #[slot(ty)]
    pub lhs: ValueId,
    #[slot(ty)]
    pub rhs: ValueId,
    #[dtype(is = index)]
    pub ty: Type<'a>,
}
#[mlir::op("index.divs", format = "$lhs `,` $rhs attr-dict", results(ty), effects())]
pub struct DivSOp<'a> {
    #[slot(ty)]
    pub lhs: ValueId,
    #[slot(ty)]
    pub rhs: ValueId,
    #[dtype(is = index)]
    pub ty: Type<'a>,
}
#[mlir::op("index.divu", format = "$lhs `,` $rhs attr-dict", results(ty), effects())]
pub struct DivUOp<'a> {
    #[slot(ty)]
    pub lhs: ValueId,
    #[slot(ty)]
    pub rhs: ValueId,
    #[dtype(is = index)]
    pub ty: Type<'a>,
}
#[mlir::op("index.ceildivs", format = "$lhs `,` $rhs attr-dict", results(ty), effects())]
pub struct CeilDivSOp<'a> {
    #[slot(ty)]
    pub lhs: ValueId,
    #[slot(ty)]
    pub rhs: ValueId,
    #[dtype(is = index)]
    pub ty: Type<'a>,
}
#[mlir::op("index.ceildivu", format = "$lhs `,` $rhs attr-dict", results(ty), effects())]
pub struct CeilDivUOp<'a> {
    #[slot(ty)]
    pub lhs: ValueId,
    #[slot(ty)]
    pub rhs: ValueId,
    #[dtype(is = index)]
    pub ty: Type<'a>,
}
#[mlir::op("index.floordivs", format = "$lhs `,` $rhs attr-dict", results(ty), effects())]
pub struct FloorDivSOp<'a> {
    #[slot(ty)]
    pub lhs: ValueId,
    #[slot(ty)]
    pub rhs: ValueId,
    #[dtype(is = index)]
    pub ty: Type<'a>,
}
#[mlir::op("index.rems", format = "$lhs `,` $rhs attr-dict", results(ty), effects())]
pub struct RemSOp<'a> {
    #[slot(ty)]
    pub lhs: ValueId,
    #[slot(ty)]
    pub rhs: ValueId,
    #[dtype(is = index)]
    pub ty: Type<'a>,
}
#[mlir::op("index.remu", format = "$lhs `,` $rhs attr-dict", results(ty), effects())]
pub struct RemUOp<'a> {
    #[slot(ty)]
    pub lhs: ValueId,
    #[slot(ty)]
    pub rhs: ValueId,
    #[dtype(is = index)]
    pub ty: Type<'a>,
}
#[mlir::op("index.maxs", format = "$lhs `,` $rhs attr-dict", results(ty), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsCommutative), effects())]
pub struct MaxSOp<'a> {
    #[slot(ty)]
    pub lhs: ValueId,
    #[slot(ty)]
    pub rhs: ValueId,
    #[dtype(is = index)]
    pub ty: Type<'a>,
}
#[mlir::op("index.maxu", format = "$lhs `,` $rhs attr-dict", results(ty), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsCommutative), effects())]
pub struct MaxUOp<'a> {
    #[slot(ty)]
    pub lhs: ValueId,
    #[slot(ty)]
    pub rhs: ValueId,
    #[dtype(is = index)]
    pub ty: Type<'a>,
}
#[mlir::op("index.mins", format = "$lhs `,` $rhs attr-dict", results(ty), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsCommutative), effects())]
pub struct MinSOp<'a> {
    #[slot(ty)]
    pub lhs: ValueId,
    #[slot(ty)]
    pub rhs: ValueId,
    #[dtype(is = index)]
    pub ty: Type<'a>,
}
#[mlir::op("index.minu", format = "$lhs `,` $rhs attr-dict", results(ty), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsCommutative), effects())]
pub struct MinUOp<'a> {
    #[slot(ty)]
    pub lhs: ValueId,
    #[slot(ty)]
    pub rhs: ValueId,
    #[dtype(is = index)]
    pub ty: Type<'a>,
}
#[mlir::op("index.shl", format = "$lhs `,` $rhs attr-dict", results(ty), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects())]
pub struct ShlOp<'a> {
    #[slot(ty)]
    pub lhs: ValueId,
    #[slot(ty)]
    pub rhs: ValueId,
    #[dtype(is = index)]
    pub ty: Type<'a>,
}
#[mlir::op("index.shrs", format = "$lhs `,` $rhs attr-dict", results(ty), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects())]
pub struct ShrSOp<'a> {
    #[slot(ty)]
    pub lhs: ValueId,
    #[slot(ty)]
    pub rhs: ValueId,
    #[dtype(is = index)]
    pub ty: Type<'a>,
}
#[mlir::op("index.shru", format = "$lhs `,` $rhs attr-dict", results(ty), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects())]
pub struct ShrUOp<'a> {
    #[slot(ty)]
    pub lhs: ValueId,
    #[slot(ty)]
    pub rhs: ValueId,
    #[dtype(is = index)]
    pub ty: Type<'a>,
}
#[mlir::op("index.and", format = "$lhs `,` $rhs attr-dict", results(ty), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsCommutative), effects())]
pub struct AndOp<'a> {
    #[slot(ty)]
    pub lhs: ValueId,
    #[slot(ty)]
    pub rhs: ValueId,
    #[dtype(is = index)]
    pub ty: Type<'a>,
}
#[mlir::op("index.or", format = "$lhs `,` $rhs attr-dict", results(ty), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsCommutative), effects())]
pub struct OrOp<'a> {
    #[slot(ty)]
    pub lhs: ValueId,
    #[slot(ty)]
    pub rhs: ValueId,
    #[dtype(is = index)]
    pub ty: Type<'a>,
}
#[mlir::op("index.xor", format = "$lhs `,` $rhs attr-dict", results(ty), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsCommutative), effects())]
pub struct XOrOp<'a> {
    #[slot(ty)]
    pub lhs: ValueId,
    #[slot(ty)]
    pub rhs: ValueId,
    #[dtype(is = index)]
    pub ty: Type<'a>,
}


#[mlir::op("index.casts", format = "$input attr-dict `:` type($input) `to` type($output)", results(output), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects())]
pub struct CastSOp<'a> {
    #[slot(in_ty)]
    pub input: ValueId,
    pub in_ty: Type<'a>,
    pub output: Type<'a>,
}
#[mlir::op("index.castu", format = "$input attr-dict `:` type($input) `to` type($output)", results(output), traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable), effects())]
pub struct CastUOp<'a> {
    #[slot(in_ty)]
    pub input: ValueId,
    pub in_ty: Type<'a>,
    pub output: Type<'a>,
}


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
