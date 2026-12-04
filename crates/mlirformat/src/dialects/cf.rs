use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use core::fmt;
use core::fmt::Write;
use crate::BlockId;
use crate::Attribute;
use crate::Dim;
use crate::Op;
use crate::Parse;
use crate::Print;
use crate::Parser;
use crate::Printer;
use crate::R;
use crate::Shaped;
use crate::ShapedKind;
use crate::Str;
use crate::Type;
use crate::ValueId;
use crate::mlir;

#[mlir::op("cf.br", format = "$dest (`(` $destOperands^ `:` type($destOperands) `)`)? attr-dict", traits(AlwaysSpeculatableImplTrait, ConditionallySpeculatable, IsTerminator), effects())]
pub struct Br<'a> {
    #[successor]
    pub dest: BlockId,
    #[slot(dest_types, name = "destOperands")]
    pub dest_operands: Vec<ValueId>,
    pub dest_types: Vec<Type<'a>>,
}

#[mlir::op(
    "cf.cond_br",
    format = "$condition (`weights` `(` $branch_weights^ `)`)? `,` $trueDest (`(` $trueDestOperands^ `:` type($trueDestOperands) `)`)? `,` $falseDest (`(` $falseDestOperands^ `:` type($falseDestOperands) `)`)? attr-dict"
)]
pub struct CondBr<'a> {
    #[slot(condition_ty)]
    pub condition: ValueId,
    pub branch_weights: Option<Vec<i32>>,
    #[successor(name = "trueDest")]
    pub true_dest: BlockId,
    #[slot(true_types, name = "trueDestOperands")]
    pub true_dest_operands: Vec<ValueId>,
    #[successor(name = "falseDest")]
    pub false_dest: BlockId,
    #[slot(false_types, name = "falseDestOperands")]
    pub false_dest_operands: Vec<ValueId>,
    #[dtype(i1)]
    pub condition_ty: Type<'a>,
    pub true_types: Vec<Type<'a>>,
    pub false_types: Vec<Type<'a>>,
}

#[mlir::op("cf.assert", format = "$arg `,` $msg attr-dict", effects(custom))]
pub struct Assert<'a> {
    #[slot(arg_ty)]
    pub arg: ValueId,
    pub msg: String,
    #[dtype(i1)]
    pub arg_ty: Type<'a>,
}

#[mlir::op("cf.switch", custom, traits(AlwaysSpeculatableImplTrait, AttrSizedOperandSegments, ConditionallySpeculatable, IsTerminator), effects())]
pub struct Switch<'a> {
    #[slot(flag_ty)]
    pub flag: ValueId,
    #[slot(default_types, name = "defaultOperands")]
    pub default_operands: Vec<ValueId>,
    #[slot(case_types, name = "caseOperands")]
    pub case_operands: Vec<ValueId>,
    #[successor(name = "defaultDestination")]
    pub default_destination: BlockId,
    #[successor(name = "caseDestinations")]
    pub case_destinations: Vec<BlockId>,
    pub case_values: Option<Attribute<'a>>,
    pub case_operand_segments: Attribute<'a>,
    pub flag_ty: Type<'a>,
    pub default_types: Vec<Type<'a>>,
    pub case_types: Vec<Type<'a>>,
}

/// Writes `^bb1(%a, %b : i32, i32)`
fn dest(p: &mut Printer<'_, '_>, b: BlockId, vs: &[ValueId], tys: &[Type<'_>]) -> fmt::Result {
    p.successor(b)?;
    if vs.is_empty() {
        return Ok(());
    }
    p.write_char('(')?;
    p.values(vs, ", ")?;
    p.write_str(" : ")?;
    for (i, t) in tys.iter().enumerate() {
        write!(p, "{}{t}", if i > 0 { ", " } else { "" })?;
    }
    p.write_char(')')
}

impl<'a> Switch<'a> {
    fn width(&self) -> u32 {
        match self.flag_ty {
            Type::Integer { width, .. } => width,
            _ => 64,
        }
    }

    fn values(&self) -> Option<Vec<i128>> {
        let Some((name, body, Some(Shaped { shape: Some(dims), .. }))) = self.case_values.as_ref().and_then(|a| match a {
            Attribute::Builtin { name, body, ty: Some(t) } => Some((name, body, t.shaped())),
            _ => None,
        }) else {
            return self.case_values.is_none().then(Vec::new);
        };
        let [Dim::Static(n)] = dims[..] else { return None };
        let body = body.strip_prefix('<')?.strip_suffix('>')?;
        let numbers: Vec<i128> = body.trim_matches(['[', ']']).split(',').map(|v| v.trim().parse().ok()).collect::<Option<_>>()?;
        (name == "dense").then_some(())?;
        match numbers[..] {
            [v] if !body.starts_with('[') => Some(vec![v; usize::try_from(n).ok()?]),
            _ => Some(numbers),
        }
    }

    #[inline]
    fn segments(&self) -> Option<Vec<usize>> {
        let Attribute::DenseArray { values, .. } = &self.case_operand_segments else { return None };
        values.iter().map(|v| v.parse().ok()).collect()
    }

    #[allow(clippy::type_complexity)]
    fn dest<'s>(p: &mut Parser<'s, '_>) -> R<(BlockId, Vec<ValueId>, Vec<Type<'s>>)> {
        let name = p.successor()?;
        let (mut values, mut types) = (Vec::new(), Vec::new());
        if p.eat("(") {
            values.push(p.value()?);
            while p.eat(",") {
                values.push(p.value()?);
            }
            p.expect(":")?;
            types.push(p.ty()?);
            while p.eat(",") {
                types.push(p.ty()?);
            }
            p.expect(")")?;
        }
        Ok((name, values, types))
    }

    fn dense(values: &[i128], flag_ty: &Type<'a>) -> Attribute<'a> {
        let body = match values {
            [first, rest @ ..] if rest.iter().all(|v| v == first) => format!("<{first}>"),
            _ => format!("<[{}]>", values.iter().map(|v| format!("{v}")).collect::<Vec<_>>().join(", ")),
        };
        let n = i64::try_from(values.len()).unwrap_or(i64::MAX);
        let ty = Type::Shaped(alloc::boxed::Box::new(Shaped { kind: ShapedKind::Vector, shape: Some(vec![Dim::Static(n)]), elem: alloc::boxed::Box::new(flag_ty.clone()), extras: Vec::new() }));
        Attribute::Builtin { name: Str::Borrowed("dense"), body: Str::Owned(body), ty: Some(*alloc::boxed::Box::new(ty)) }
    }
}

impl Print for Switch<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        let (values, segments) = (self.values().ok_or(fmt::Error)?, self.segments().ok_or(fmt::Error)?);
        if values.len() != segments.len() || values.len() != self.case_destinations.len() {
            return Err(fmt::Error);
        }
        let modulus = 1i128 << self.width();
        p.op_name(Self::spec().name)?;
        p.write_char(' ')?;
        p.value(self.flag)?;
        write!(p, " : {}, [", self.flag_ty)?;
        p.nested(|p| {
            p.nl()?;
            p.write_str("default: ")?;
            dest(p, self.default_destination, &self.default_operands, &self.default_types)?;
            let mut at = 0;
            for ((value, n), to) in values.iter().zip(&segments).zip(&self.case_destinations) {
                let ops = self.case_operands.get(at..at + n).ok_or(fmt::Error)?;
                let tys = self.case_types.get(at..at + n).ok_or(fmt::Error)?;
                at += n;
                p.write_char(',')?;
                p.nl()?;
                write!(p, "{}: ", value.rem_euclid(modulus))?;
                dest(p, *to, ops, tys)?;
            }
            Ok(())
        })?;
        if !values.is_empty() {
            p.nl()?;
        }
        p.write_char(']')?;
        p.attr_dict("", &self.attrs, &[])?;
        p.loc(&self.loc)
    }
}

impl Parse for Switch<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        let flag = p.value()?;
        p.expect(":")?;
        let flag_ty = p.ty()?;
        let width = match flag_ty {
            Type::Integer { width, .. } => width,
            _ => 64,
        };
        p.expect(",")?;
        p.expect("[")?;
        p.expect_lit("default")?;
        p.expect(":")?;
        let (default_destination, default_operands, default_types) = Switch::dest(p)?;
        let (mut values, mut segments, mut case_destinations, mut case_operands, mut case_types) = (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new());
        while p.eat(",") {
            let raw = p.bare_attr()?.int().or_else(|e| p.err(e.0))?;
            let modulus = 1i128 << width;
            values.push(if raw >= modulus / 2 { raw - modulus } else { raw });
            p.expect(":")?;
            let (name, ops, tys) = Switch::dest(p)?;
            segments.push(Str::Owned(format!("{}", ops.len())));
            case_destinations.push(name);
            case_operands.extend(ops);
            case_types.extend(tys);
        }
        p.expect("]")?;
        let op = Switch {
            case_values: (!values.is_empty()).then(|| Switch::dense(&values, &flag_ty)),
            case_operand_segments: Attribute::DenseArray { ty: Type::int(32), values: segments.into() },
            flag,
            default_operands,
            case_operands,
            default_destination,
            case_destinations,
            flag_ty,
            default_types,
            case_types,
            attrs: p.opt_dict()?,
            loc: p.opt_loc()?,
        };
        Self::owned(op, p)
    }
}

#[mlir::dialect(
    "cf",
    ops = [Br, CondBr, Assert, Switch],
    dependents = ["arith"]
)]
pub struct CfDialect;
