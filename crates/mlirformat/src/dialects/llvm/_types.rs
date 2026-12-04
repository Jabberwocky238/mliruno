#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

// More llvm ops of a custom form of MLIR's C++ (`LLVMDialect.cpp`): `llvm.mlir.global`, `llvm.mlir.alias`,
// `llvm.shufflevector` (its result type from the mask) and the debug intrinsics


// ---- from llvm.gen.rs ----

#[derive(Debug, Clone, Copy, PartialEq, Eq, mlirformat::__serde::Serialize, mlirformat::__serde::Deserialize, mlir::Cases)]
#[serde(crate = "mlirformat::__serde")]
pub enum AsmDialect {
    #[serde(rename = "att")]
    Att,
    #[serde(rename = "intel")]
    Intel,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, mlirformat::__serde::Serialize, mlirformat::__serde::Deserialize, mlir::Cases)]
#[serde(crate = "mlirformat::__serde")]
pub enum AtomicBinOp {
    #[serde(rename = "xchg")]
    Xchg,
    #[serde(rename = "add")]
    Add,
    #[serde(rename = "sub")]
    Sub,
    #[serde(rename = "_and")]
    And,
    #[serde(rename = "nand")]
    Nand,
    #[serde(rename = "_or")]
    Or,
    #[serde(rename = "_xor")]
    Xor,
    #[serde(rename = "max")]
    Max,
    #[serde(rename = "min")]
    Min,
    #[serde(rename = "umax")]
    Umax,
    #[serde(rename = "umin")]
    Umin,
    #[serde(rename = "fadd")]
    Fadd,
    #[serde(rename = "fsub")]
    Fsub,
    #[serde(rename = "fmax")]
    Fmax,
    #[serde(rename = "fmin")]
    Fmin,
    #[serde(rename = "uinc_wrap")]
    UincWrap,
    #[serde(rename = "udec_wrap")]
    UdecWrap,
    #[serde(rename = "usub_cond")]
    UsubCond,
    #[serde(rename = "usub_sat")]
    UsubSat,
    #[serde(rename = "fmaximum")]
    Fmaximum,
    #[serde(rename = "fminimum")]
    Fminimum,
    #[serde(rename = "fmaximumnum")]
    Fmaximumnum,
    #[serde(rename = "fminimumnum")]
    Fminimumnum,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, mlirformat::__serde::Serialize, mlirformat::__serde::Deserialize, mlir::Cases)]
#[serde(crate = "mlirformat::__serde")]
pub enum AtomicOrdering {
    #[serde(rename = "not_atomic")]
    NotAtomic,
    #[serde(rename = "unordered")]
    Unordered,
    #[serde(rename = "monotonic")]
    Monotonic,
    #[doc(hidden)]
    #[serde(rename = "__3")]
    __3,
    #[serde(rename = "acquire")]
    Acquire,
    #[serde(rename = "release")]
    Release,
    #[serde(rename = "acq_rel")]
    AcqRel,
    #[serde(rename = "seq_cst")]
    SeqCst,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, mlirformat::__serde::Serialize, mlirformat::__serde::Deserialize, mlir::Cases)]
#[serde(crate = "mlirformat::__serde")]
pub enum Comdat {
    #[serde(rename = "any")]
    Any,
    #[serde(rename = "exactmatch")]
    Exactmatch,
    #[serde(rename = "largest")]
    Largest,
    #[serde(rename = "nodeduplicate")]
    Nodeduplicate,
    #[serde(rename = "samesize")]
    Samesize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, mlirformat::__serde::Serialize, mlirformat::__serde::Deserialize, mlir::Cases)]
#[serde(crate = "mlirformat::__serde")]
pub enum FCmpPredicate {
    #[serde(rename = "_false")]
    False,
    #[serde(rename = "oeq")]
    Oeq,
    #[serde(rename = "ogt")]
    Ogt,
    #[serde(rename = "oge")]
    Oge,
    #[serde(rename = "olt")]
    Olt,
    #[serde(rename = "ole")]
    Ole,
    #[serde(rename = "one")]
    One,
    #[serde(rename = "ord")]
    Ord,
    #[serde(rename = "ueq")]
    Ueq,
    #[serde(rename = "ugt")]
    Ugt,
    #[serde(rename = "uge")]
    Uge,
    #[serde(rename = "ult")]
    Ult,
    #[serde(rename = "ule")]
    Ule,
    #[serde(rename = "une")]
    Une,
    #[serde(rename = "uno")]
    Uno,
    #[serde(rename = "_true")]
    True,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, mlirformat::__serde::Serialize, mlirformat::__serde::Deserialize, mlir::Cases)]
#[serde(crate = "mlirformat::__serde")]
pub enum FPExceptionBehavior {
    #[serde(rename = "ignore")]
    Ignore,
    #[serde(rename = "maytrap")]
    Maytrap,
    #[serde(rename = "strict")]
    Strict,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, mlirformat::__serde::Serialize, mlirformat::__serde::Deserialize, mlir::Cases)]
#[serde(crate = "mlirformat::__serde")]
pub enum ICmpPredicate {
    #[serde(rename = "eq")]
    Eq,
    #[serde(rename = "ne")]
    Ne,
    #[serde(rename = "slt")]
    Slt,
    #[serde(rename = "sle")]
    Sle,
    #[serde(rename = "sgt")]
    Sgt,
    #[serde(rename = "sge")]
    Sge,
    #[serde(rename = "ult")]
    Ult,
    #[serde(rename = "ule")]
    Ule,
    #[serde(rename = "ugt")]
    Ugt,
    #[serde(rename = "uge")]
    Uge,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, mlirformat::__serde::Serialize, mlirformat::__serde::Deserialize, mlir::Cases)]
#[serde(crate = "mlirformat::__serde")]
pub enum RoundingMode {
    #[serde(rename = "towardzero")]
    Towardzero,
    #[serde(rename = "tonearest")]
    Tonearest,
    #[serde(rename = "upward")]
    Upward,
    #[serde(rename = "downward")]
    Downward,
    #[serde(rename = "tonearestaway")]
    Tonearestaway,
    #[doc(hidden)]
    #[serde(rename = "__5")]
    __5,
    #[doc(hidden)]
    #[serde(rename = "__6")]
    __6,
    #[serde(rename = "dynamic")]
    Dynamic,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, mlirformat::__serde::Serialize, mlirformat::__serde::Deserialize, mlir::Cases)]
#[serde(crate = "mlirformat::__serde")]
pub enum UnnamedAddr {
    #[serde(rename = "")]
    V,
    #[serde(rename = "local_unnamed_addr")]
    LocalUnnamedAddr,
    #[serde(rename = "unnamed_addr")]
    UnnamedAddr,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, mlirformat::__serde::Serialize, mlirformat::__serde::Deserialize, mlir::Cases)]
#[serde(crate = "mlirformat::__serde")]
pub enum Visibility {
    #[serde(rename = "")]
    V,
    #[serde(rename = "hidden")]
    Hidden,
    #[serde(rename = "protected")]
    Protected,
}

// ---- from llvm_ops.rs ----

pub struct LlvmHand;

impl LlvmHand {
    #[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
    pub fn templates() -> [Template; 9] {
        let hand = |generated: Template, parse: for<'a> fn(&mut Parser<'a, '_, O>) -> R<Operation<'a>>, print: fn(&Operation<'_>, &mut Printer<'_, '_, 'a, O>) -> Option<fmt::Result>| Template { custom: true, parse, print, format: || None, ..generated };
        [
            hand(LLVMFuncOp::template(), Self::parse_func, Self::print_func),
            hand(CallOp::template(), Self::parse_call, Self::print_call),
            hand(CallIntrinsicOp::template(), Self::parse_call_intrinsic, Self::print_call_intrinsic),
            hand(InvokeOp::template(), Self::parse_invoke, Self::print_invoke),
            hand(LandingpadOp::template(), Self::parse_landingpad, Self::print_landingpad),
            hand(ICmpOp::template(), Self::parse_icmp, Self::print_icmp),
            hand(FCmpOp::template(), Self::parse_fcmp, Self::print_fcmp),
            hand(GEPOp::template(), Self::parse_gep, Self::print_gep),
            hand(AllocaOp::template(), Self::parse_alloca, Self::print_alloca),
        ]
    }

    #[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
    pub(super) fn prop<'o, 'a>(op: &'o Operation<'a>, name: &str) -> Option<&'o Attribute<'a>> {
        match &op.properties {
            Some(Attribute::Dict(d)) => d.iter().find(|a| a.name == name).and_then(|a| a.value.as_ref()),
            _ => None,
        }
    }

    #[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
    pub(super) fn prop_present(op: &Operation<'_>, name: &str) -> bool {
        matches!(&op.properties, Some(Attribute::Dict(d)) if d.iter().any(|a| a.name == name))
    }

    pub(super) fn int(a: Option<&Attribute<'_>>) -> Option<i64> {
        a?.int().ok()?.try_into().ok()
    }

    #[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
    pub(super) fn visible<'a>(op: &Operation<'a>, elide: &[&str]) -> Vec<NamedAttr<'a>> {
        let props = match &op.properties {
            Some(Attribute::Dict(d)) => d.as_slice(),
            _ => &[],
        };
        let mut all: Vec<NamedAttr<'a>> = props.iter().chain(&op.attributes).filter(|a| !elide.contains(&&*a.name)).cloned().collect();
        all.sort_by(|a, b| a.name.cmp(&b.name));
        all
    }

    #[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
    pub(super) fn fastmath_elided(op: &Operation<'_>) -> bool {
        Self::prop(op, "fastmathFlags").and_then(|a| a.case_of("llvm.fastmath")) == Some("none")
    }

    #[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
    pub(super) fn split<'a, O: crate::Registry<'a>>(p: &Parser<'a, '_, O>, name: &str, mut props: Vec<NamedAttr<'a>>, dict: Vec<NamedAttr<'a>>) -> (Option<Attribute<'a>>, Vec<NamedAttr<'a>>) {
        let spec = p.opt().spec(name);
        let mut attrs = Vec::new();
        for a in dict {
            match spec.is_some_and(|s| s.is_inherent(&a.name)) {
                // one not of its property's kind: MLIR leaves the property unset
                true if a.value.as_ref().is_some_and(|v| !crate::op::inherent_admits(p.opt(), name, &a.name, v)) => {}
                true => props.push(a),
                false => attrs.push(a),
            }
        }
        props.sort_by(|a, b| a.name.cmp(&b.name));
        ((!props.is_empty()).then_some(Attribute::Dict(props)), attrs)
    }

    pub(super) fn named<'a>(name: &str, value: Attribute<'a>) -> NamedAttr<'a> {
        NamedAttr { name: Str::Owned(name.into()), value: Some(value) }
    }

    pub(super) fn types_with_attrs<'a, O: crate::Registry<'a>>(p: &mut Printer<'_, '_, 'a, O>, types: &[Type<'_>], attrs: Option<&Attribute<'_>>) -> fmt::Result {
        p.write_char('(')?;
        for (i, t) in types.iter().enumerate() {
            write!(p, "{}{t}", if i > 0 { ", " } else { "" })?;
            if let Some(d) = attrs.and_then(|a| a.dict_at(i)) {
                write!(p, " {d}")?;
            }
        }
        p.write_char(')')
    }

    pub(super) fn parse_types_with_attrs<'a, O: crate::Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(Vec<Type<'a>>, Vec<Vec<NamedAttr<'a>>>)> {
        p.expect("(")?;
        let items = p.list(")", |p| Ok((p.ty()?, p.opt_dict()?)))?;
        Ok(items.into_iter().unzip())
    }

    #[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
    pub(super) fn print_icmp<'a, O: crate::Registry<'a>>(op: &Operation<'_>, p: &mut Printer<'_, '_, 'a, O>) -> Option<fmt::Result> {
        Self::print_cmp(op, p, &ICMP)
    }

    #[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
    pub(super) fn print_fcmp<'a, O: crate::Registry<'a>>(op: &Operation<'_>, p: &mut Printer<'_, '_, 'a, O>) -> Option<fmt::Result> {
        Self::print_cmp(op, p, &FCMP)
    }

    #[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
    pub(super) fn print_cmp<'a, O: crate::Registry<'a>>(op: &Operation<'_>, p: &mut Printer<'_, '_, 'a, O>, names: &[&str]) -> Option<fmt::Result> {
        let pred = names.get(usize::try_from(Self::int(Self::prop(op, "predicate"))?).ok()?)?;
        let ([a, b], [t, _]) = (op.operands.as_slice(), op.ty.inputs.as_slice()) else { return None };
        let mut elide = vec!["predicate"];
        if Self::fastmath_elided(op) {
            elide.push("fastmathFlags");
        }
        let attrs = Self::visible(op, &elide);
        let ids = p.ids();
        Some((|| {
            p.op_name(&op.name)?;
            write!(p, " \"{pred}\" {}, {}", ids.v(*a), ids.v(*b))?;
            p.attr_dict("", &attrs, &[])?;
            write!(p, " : {t}")?;
            p.loc(&op.loc)
        })())
    }

    #[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
    pub(super) fn parse_icmp<'a, O: crate::Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<Operation<'a>> {
        Self::parse_cmp(p, "llvm.icmp", &ICMP)
    }

    #[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
    pub(super) fn parse_fcmp<'a, O: crate::Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<Operation<'a>> {
        Self::parse_cmp(p, "llvm.fcmp", &FCMP)
    }

    #[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
    pub(super) fn parse_cmp<'a, O: crate::Registry<'a>>(p: &mut Parser<'a, '_, O>, name: &'static str, names: &[&str]) -> R<Operation<'a>> {
        let pred = p.string()?;
        let Some(index) = names.iter().position(|n| *n == pred) else { return p.err(format!("'{pred}' is an incorrect value of the 'predicate' attribute")) };
        let a = p.value()?;
        p.expect(",")?;
        let b = p.value()?;
        let dict = p.opt_dict()?;
        p.expect(":")?;
        let t = p.ty()?;
        let res = match &t {
            Type::Shaped(s) if s.kind == ShapedKind::Vector => Type::Shaped(Box::new(crate::Shaped { elem: Box::new(Type::I1), ..(**s).clone() })),
            _ => Type::I1,
        };
        let mut props = vec![Self::named("predicate", Attribute::i64(i64::try_from(index).unwrap_or(0)))];
        if name == "llvm.fcmp" && !dict.iter().any(|a| a.name == "fastmathFlags") {
            props.push(Self::named("fastmathFlags", Attribute::dialect_with("llvm.fastmath", "none")));
        }
        let (properties, attributes) = Self::split(p, name, props, dict);
        let loc = p.opt_loc()?;
        Ok(Operation { name: name.into(), operands: vec![a, b], properties, attributes, ty: FunctionType { inputs: vec![t.clone(), t], results: vec![res] }, loc, ..Operation::default() })
    }

    pub(super) fn gep_flags(v: i64) -> String {
        let mut parts = Vec::new();
        match v & (GEP_INBOUNDS_FLAG | GEP_NUSW) {
            3 => parts.push("inbounds"),
            GEP_NUSW => parts.push("nusw"),
            GEP_INBOUNDS_FLAG => parts.push("inbounds_flag"),
            _ => {}
        }
        if v & GEP_NUW != 0 {
            parts.push("nuw");
        }
        parts.join("|")
    }

    #[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
    pub(super) fn print_gep<'a, O: crate::Registry<'a>>(op: &Operation<'_>, p: &mut Printer<'_, '_, 'a, O>) -> Option<fmt::Result> {
        let raw = Self::prop(op, "rawConstantIndices")?.dense_values()?;
        let Some(Attribute::Type(elem)) = Self::prop(op, "elem_type") else { return None };
        let flags = Self::gep_flags(Self::int(Self::prop(op, "noWrapFlags")).unwrap_or(0));
        let (base, dynamic) = op.operands.split_first()?;
        if raw.iter().filter(|&&i| i == DYNAMIC_INDEX).count() != dynamic.len() || op.ty.results.len() != 1 {
            return None;
        }
        let attrs = Self::visible(op, &["elem_type", "noWrapFlags", "rawConstantIndices"]);
        let ids = p.ids();
        Some((|| {
            p.op_name(&op.name)?;
            p.write_char(' ')?;
            if !flags.is_empty() {
                write!(p, "{flags} ")?;
            }
            write!(p, "{}[", ids.v(*base))?;
            let mut next = dynamic.iter();
            for (i, &k) in raw.iter().enumerate() {
                p.write_str(if i > 0 { ", " } else { "" })?;
                match (k, next.clone().next()) {
                    (DYNAMIC_INDEX, Some(v)) => {
                        next.next();
                        write!(p, "{}", ids.v(*v))?;
                    }
                    _ => write!(p, "{k}")?,
                }
            }
            p.write_char(']')?;
            p.attr_dict("", &attrs, &[])?;
            p.write_str(" : (")?;
            for (i, t) in op.ty.inputs.iter().enumerate() {
                write!(p, "{}{t}", if i > 0 { ", " } else { "" })?;
            }
            write!(p, ") -> {}, {elem}", op.ty.results[0])?;
            p.loc(&op.loc)
        })())
    }

    #[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
    pub(super) fn parse_gep<'a, O: crate::Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<Operation<'a>> {
        let mut flags = 0i64;
        while { p.ws(); p.peek() } != Some(b'%') {
            flags |= match p.ident()? {
                "inbounds" => GEP_INBOUNDS_FLAG | GEP_NUSW,
                "inbounds_flag" => GEP_INBOUNDS_FLAG,
                "nusw" => GEP_NUSW,
                "nuw" => GEP_NUW,
                "none" => 0,
                other => return p.err(format!("unknown getelementptr flag {other}")),
            };
            p.eat("|");
        }
        let base = p.value()?;
        p.expect("[")?;
        let items = p.list("]", |p| {
            if { p.ws(); p.peek() } == Some(b'%') {
                return Ok(Err(p.value()?));
            }
            let neg = p.eat("-");
            let v: i64 = p.number()?;
            Ok(Ok(if neg { -v } else { v }))
        })?;
        let dict = p.opt_dict()?;
        p.expect(":")?;
        let ty = p.fn_ty()?;
        p.expect(",")?;
        let elem = p.ty()?;
        let mut operands = vec![base];
        let mut raw = Vec::new();
        for item in items {
            match item {
                Ok(k) => raw.push(k),
                Err(v) => {
                    raw.push(DYNAMIC_INDEX);
                    operands.push(v);
                }
            }
        }
        let mut props = vec![Self::named("elem_type", Attribute::Type(elem)), Self::named("rawConstantIndices", Attribute::dense_i32(&raw))];
        props.push(Self::named("noWrapFlags", Attribute::Int { lit: Str::Owned(format!("{flags}")), ty: Some(Type::int(32)) }));
        let (properties, attributes) = Self::split(p, "llvm.getelementptr", props, dict);
        let loc = p.opt_loc()?;
        Ok(Operation { name: "llvm.getelementptr".into(), operands, properties, attributes, ty, loc, ..Operation::default() })
    }

    #[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
    pub(super) fn print_alloca<'a, O: crate::Registry<'a>>(op: &Operation<'_>, p: &mut Printer<'_, '_, 'a, O>) -> Option<fmt::Result> {
        let Some(Attribute::Type(elem)) = Self::prop(op, "elem_type") else { return None };
        let ([n], [t], [r]) = (op.operands.as_slice(), op.ty.inputs.as_slice(), op.ty.results.as_slice()) else { return None };
        let inalloca = Self::prop_present(op, "inalloca");
        let mut elide = vec!["elem_type", "inalloca"];
        if Self::int(Self::prop(op, "alignment")).is_none_or(|a| a == 0) {
            elide.push("alignment");
        }
        let attrs = Self::visible(op, &elide);
        let ids = p.ids();
        Some((|| {
            p.op_name(&op.name)?;
            if inalloca {
                p.write_str(" inalloca")?;
            }
            write!(p, " {} x {elem}", ids.v(*n))?;
            p.attr_dict("", &attrs, &[])?;
            write!(p, " : ({t}) -> {r}")?;
            p.loc(&op.loc)
        })())
    }

    #[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
    pub(super) fn parse_alloca<'a, O: crate::Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<Operation<'a>> {
        let inalloca = p.eat_kw("inalloca");
        let n = p.value()?;
        if !p.eat_kw("x") {
            return p.err(String::from("expected `x`"));
        }
        let elem = p.ty()?;
        let mut dict = p.opt_dict()?;
        dict.retain(|a| Self::int(a.value.as_ref()) != Some(0) || a.name != "alignment");
        p.expect(":")?;
        let ty = p.fn_ty()?;
        if ty.inputs.len() != 1 || ty.results.len() != 1 {
            return p.err(String::from("expected trailing function type with one argument and one result"));
        }
        let mut props = Vec::new();
        if matches!(LlvmType::try_from(&ty.results[0]), Ok(LlvmType::Ptr(_))) {
            props.push(Self::named("elem_type", Attribute::Type(elem)));
        }
        if inalloca {
            props.push(NamedAttr { name: Str::Owned("inalloca".into()), value: None });
        }
        let (properties, attributes) = Self::split(p, "llvm.alloca", props, dict);
        let loc = p.opt_loc()?;
        Ok(Operation { name: "llvm.alloca".into(), operands: vec![n], properties, attributes, ty, loc, ..Operation::default() })
    }

    #[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
    pub(super) fn print_call<'a, O: crate::Registry<'a>>(op: &Operation<'_>, p: &mut Printer<'_, '_, 'a, O>) -> Option<fmt::Result> {
        let (callee_n, bundle_sizes, tags) = Self::bundles(op)?;
        let callee_operands = op.operands.get(..callee_n)?;
        let callee = Self::prop(op, "callee");
        let (indirect, args) = match callee {
            Some(_) => (None, callee_operands),
            None => {
                let (f, rest) = callee_operands.split_first()?;
                (Some(f), rest)
            }
        };
        let arg_types = op.ty.inputs.get(callee_n - args.len()..callee_n)?;
        let (bundle_values, bundle_types) = (&op.operands[callee_n..], &op.ty.inputs[callee_n..]);
        let cconv = Self::prop(op, "CConv").and_then(|a| a.case_of("llvm.cconv")).filter(|c| *c != "ccc");
        let tail = Self::prop(op, "TailCallKind").and_then(|a| a.case_of("llvm.tailcallkind")).filter(|t| *t != "none");
        let mut elide = vec!["callee", "TailCallKind", "var_callee_type", "CConv", "operandSegmentSizes", "op_bundle_sizes", "op_bundle_tags", "arg_attrs", "res_attrs"];
        if Self::fastmath_elided(op) {
            elide.push("fastmathFlags");
        }
        let attrs = Self::visible(op, &elide);
        let ids = p.ids();
        Some((|| {
            p.op_name(&op.name)?;
            p.write_char(' ')?;
            if let Some(c) = cconv {
                write!(p, "{c} ")?;
            }
            if let Some(t) = tail {
                write!(p, "{t} ")?;
            }
            match (callee, indirect) {
                (Some(c), _) => write!(p, "{c}")?,
                (None, Some(f)) => write!(p, "{}", ids.v(*f))?,
                (None, None) => {}
            }
            p.write_char('(')?;
            write!(p, "{}", ids.vs(args, ", "))?;
            p.write_char(')')?;
            if let Some(Attribute::Type(t)) = Self::prop(op, "var_callee_type") {
                write!(p, " vararg({t})")?;
            }
            Self::print_bundles(p, &tags, &bundle_sizes, bundle_values, bundle_types)?;
            p.attr_dict("", &attrs, &[])?;
            p.write_str(" : ")?;
            if indirect.is_some() {
                write!(p, "{}, ", op.ty.inputs[0])?;
            }
            Self::types_with_attrs(p, arg_types, Self::prop(op, "arg_attrs"))?;
            Self::print_results(p, op)?;
            p.loc(&op.loc)
        })())
    }

    #[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
    pub(super) fn parse_call<'a, O: crate::Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<Operation<'a>> {
        let (mut cconv, mut tail) = (None, None);
        while { p.ws(); p.peek() }.is_some_and(|c| c.is_ascii_alphabetic() || c == b'_') {
            let kw = p.ident()?;
            if TAIL_KINDS.contains(&kw) { tail = Some(kw) } else { cconv = Some(kw) }
        }
        let mut operands = Vec::new();
        let callee = if { p.ws(); p.peek() } == Some(b'@') {
            Some(p.symbol()?)
        } else {
            operands.push(p.value()?);
            None
        };
        p.expect("(")?;
        operands.extend(p.list(")", Parser::value)?);
        let var_callee_type = if p.eat_kw("vararg") {
            p.expect("(")?;
            let t = p.ty()?;
            p.expect(")")?;
            Some(t)
        } else {
            None
        };
        let (bundle_values, bundle_types, bundle_sizes, tags) = Self::parse_bundles(p)?;
        let dict = p.opt_dict()?;
        p.expect(":")?;
        let mut inputs = Vec::new();
        if callee.is_none() {
            inputs.push(p.ty()?);
            p.expect(",")?;
        }
        let (arg_types, arg_dicts) = Self::parse_types_with_attrs(p)?;
        inputs.extend(arg_types);
        let (results, res_dicts) = Self::parse_results(p)?;
        let n = i64::try_from(operands.len()).unwrap_or(0);
        let bundle_n = i64::try_from(bundle_values.len()).unwrap_or(0);
        operands.extend(bundle_values);
        inputs.extend(bundle_types);
        let mut props = vec![Self::named("op_bundle_sizes", Attribute::dense_i32(&bundle_sizes)), Self::named("operandSegmentSizes", Attribute::dense_i32(&[n, bundle_n]))];
        if !tags.is_empty() {
            props.push(Self::named("op_bundle_tags", Attribute::Array(tags)));
        }
        if let Some(c) = callee {
            props.push(Self::named("callee", Attribute::SymbolRef(vec![c.into()])));
        }
        props.push(Self::named("CConv", Attribute::dialect_with("llvm.cconv", cconv.unwrap_or("ccc"))));
        props.push(Self::named("TailCallKind", Attribute::dialect_with("llvm.tailcallkind", tail.unwrap_or("none"))));
        if !dict.iter().any(|a| a.name == "fastmathFlags") {
            props.push(Self::named("fastmathFlags", Attribute::dialect_with("llvm.fastmath", "none")));
        }
        if let Some(t) = var_callee_type {
            props.push(Self::named("var_callee_type", Attribute::Type(t)));
        }
        if let Some(a) = Attribute::dicts(arg_dicts) {
            props.push(Self::named("arg_attrs", a));
        }
        if let Some(a) = Attribute::dicts(res_dicts) {
            props.push(Self::named("res_attrs", a));
        }
        let (properties, attributes) = Self::split(p, "llvm.call", props, dict);
        let loc = p.opt_loc()?;
        Ok(Operation { name: "llvm.call".into(), operands, properties, attributes, ty: FunctionType { inputs, results }, loc, ..Operation::default() })
    }

    /// ` -> t`, ` -> (t {attrs})`, ` -> ()` of result types and their attributes
    pub(super) fn print_result_types<'a, O: crate::Registry<'a>>(p: &mut Printer<'_, '_, 'a, O>, results: &[Type<'_>], res_attrs: Option<&Attribute<'_>>) -> fmt::Result {
        p.write_str(" -> ")?;
        match results {
            [t] if res_attrs.and_then(|a| a.dict_at(0)).is_none() && !matches!(t, Type::Function(_)) => write!(p, "{t}"),
            ts => Self::types_with_attrs(p, ts, res_attrs),
        }
    }

    /// The tags of an op's bundles (`op_bundle_tags`), `None` where they are not strings
    pub(super) fn bundle_tags<'o>(tags: Option<&'o Attribute<'_>>) -> Option<Vec<&'o str>> {
        match tags {
            Some(Attribute::Array(ts)) => ts.iter().map(|t| if let Attribute::Str { lit, .. } = t { Some(&**lit) } else { None }).collect(),
            None => Some(Vec::new()),
            Some(_) => None,
        }
    }

    #[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
    /// The operands an `llvm.call`-like op calls with (before its bundles), the operands of each
    /// bundle and the bundles' tags, where those agree
    pub(super) fn bundles<'o>(op: &'o Operation<'_>) -> Option<(usize, Vec<i64>, Vec<&'o str>)> {
        let sizes = Self::prop(op, "operandSegmentSizes")?.dense_values()?;
        let [callee_n, bundle_n] = sizes[..] else { return None };
        let (callee_n, bundle_n) = (usize::try_from(callee_n).ok()?, usize::try_from(bundle_n).ok()?);
        let bundle_sizes = Self::prop(op, "op_bundle_sizes")?.dense_values()?;
        let tags: Vec<&str> = match Self::prop(op, "op_bundle_tags") {
            Some(Attribute::Array(ts)) => ts.iter().map(|t| if let Attribute::Str { lit, .. } = t { Some(&**lit) } else { None }).collect::<Option<_>>()?,
            None => Vec::new(),
            Some(_) => return None,
        };
        if tags.len() != bundle_sizes.len() || bundle_sizes.iter().sum::<i64>() != i64::try_from(bundle_n).ok()? || op.operands.len() != callee_n + bundle_n || op.ty.inputs.len() != callee_n + bundle_n {
            return None;
        }
        Some((callee_n, bundle_sizes, tags))
    }

    /// ` ["tag"(%a, %b : t, u), "other"()]` (LLVMDialect.cpp `printOpBundles`): nothing for no
    /// bundles
    pub(super) fn print_bundles<'a, O: crate::Registry<'a>>(p: &mut Printer<'_, '_, 'a, O>, tags: &[&str], sizes: &[i64], values: &[crate::ValueId], types: &[Type<'_>]) -> fmt::Result {
        if tags.is_empty() {
            return Ok(());
        }
        p.write_str(" [")?;
        let mut at = 0;
        for (i, (tag, &n)) in tags.iter().zip(sizes).enumerate() {
            let n = usize::try_from(n).unwrap_or(0);
            write!(p, "{}\"{tag}\"(", if i > 0 { ", " } else { "" })?;
            if n > 0 {
                p.values(&values[at..at + n], ", ")?;
                p.write_str(" : ")?;
                for (j, t) in types[at..at + n].iter().enumerate() {
                    write!(p, "{}{t}", if j > 0 { ", " } else { "" })?;
                }
            }
            p.write_char(')')?;
            at += n;
        }
        p.write_char(']')
    }

    /// The bundles [`Self::print_bundles`] writes: their operands, types, sizes and tags
    #[allow(clippy::type_complexity)]
    pub(super) fn parse_bundles<'a, O: crate::Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(Vec<crate::ValueId>, Vec<Type<'a>>, Vec<i64>, Vec<Attribute<'a>>)> {
        let (mut bundle_values, mut bundle_types, mut bundle_sizes, mut tags) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
        if !p.eat("[") {
            return Ok((bundle_values, bundle_types, bundle_sizes, tags));
        }
        let bundles = p.list("]", |p| {
            let tag = p.string()?;
            p.expect("(")?;
            let (values, types) = if p.eat(")") {
                (Vec::new(), Vec::new())
            } else {
                let mut values = vec![p.value()?];
                while p.eat(",") {
                    values.push(p.value()?);
                }
                p.expect(":")?;
                let mut types = vec![p.ty()?];
                while p.eat(",") {
                    types.push(p.ty()?);
                }
                p.expect(")")?;
                (values, types)
            };
            if values.len() != types.len() {
                return p.err("operand bundle: as many types as operands");
            }
            Ok((tag, values, types))
        })?;
        for (tag, values, types) in bundles {
            bundle_sizes.push(i64::try_from(values.len()).unwrap_or(0));
            tags.push(Attribute::Str { lit: tag.into(), ty: None });
            bundle_values.extend(values);
            bundle_types.extend(types);
        }
        Ok((bundle_values, bundle_types, bundle_sizes, tags))
    }

    #[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
    /// ` -> t`, ` -> (t {attrs})`, ` -> ()` (`printFunctionSignature`): an op's results
    pub(super) fn print_results<'a, O: crate::Registry<'a>>(p: &mut Printer<'_, '_, 'a, O>, op: &Operation<'_>) -> fmt::Result {
        p.write_str(" -> ")?;
        let res_attrs = Self::prop(op, "res_attrs");
        match op.ty.results.as_slice() {
            [t] if res_attrs.and_then(|a| a.dict_at(0)).is_none() && !matches!(t, Type::Function(_)) => write!(p, "{t}"),
            ts => Self::types_with_attrs(p, ts, res_attrs),
        }
    }

    /// The results [`Self::print_results`] writes, each with its attributes
    pub(super) fn parse_results<'a, O: crate::Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(Vec<Type<'a>>, Vec<Vec<NamedAttr<'a>>>)> {
        p.expect("->")?;
        if { p.ws(); p.peek() } == Some(b'(') { Self::parse_types_with_attrs(p) } else { Ok((vec![p.ty()?], vec![Vec::new()])) }
    }

    #[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
    /// `llvm.call_intrinsic "llvm.round"(%x) [bundles] {attrs} : (f32) -> f32` (LLVMDialect.cpp)
    pub(super) fn print_call_intrinsic<'a, O: crate::Registry<'a>>(op: &Operation<'_>, p: &mut Printer<'_, '_, 'a, O>) -> Option<fmt::Result> {
        let (n, bundle_sizes, tags) = Self::bundles(op)?;
        let Some(Attribute::Str { lit, .. }) = Self::prop(op, "intrin") else { return None };
        let mut elide = vec!["operandSegmentSizes", "op_bundle_sizes", "intrin", "op_bundle_tags", "arg_attrs", "res_attrs"];
        if Self::fastmath_elided(op) {
            elide.push("fastmathFlags");
        }
        let attrs = Self::visible(op, &elide);
        let ids = p.ids();
        Some((|| {
            p.op_name(&op.name)?;
            write!(p, " \"{lit}\"({})", ids.vs(&op.operands[..n], ", "))?;
            Self::print_bundles(p, &tags, &bundle_sizes, &op.operands[n..], &op.ty.inputs[n..])?;
            p.attr_dict("", &attrs, &[])?;
            p.write_str(" : ")?;
            Self::types_with_attrs(p, &op.ty.inputs[..n], Self::prop(op, "arg_attrs"))?;
            Self::print_results(p, op)?;
            p.loc(&op.loc)
        })())
    }

    #[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
    pub(super) fn parse_call_intrinsic<'a, O: crate::Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<Operation<'a>> {
        let intrin = p.string()?;
        p.expect("(")?;
        let mut operands = p.list(")", Parser::value)?;
        let (bundle_values, bundle_types, bundle_sizes, tags) = Self::parse_bundles(p)?;
        let dict = p.opt_dict()?;
        p.expect(":")?;
        let (mut inputs, arg_dicts) = Self::parse_types_with_attrs(p)?;
        let (results, res_dicts) = Self::parse_results(p)?;
        if inputs.len() != operands.len() {
            return p.err("`llvm.call_intrinsic`: a type for each operand");
        }
        let n = i64::try_from(operands.len()).unwrap_or(0);
        let bundle_n = i64::try_from(bundle_values.len()).unwrap_or(0);
        operands.extend(bundle_values);
        inputs.extend(bundle_types);
        let mut props = vec![
            Self::named("intrin", Attribute::Str { lit: intrin.into(), ty: None }),
            Self::named("op_bundle_sizes", Attribute::dense_i32(&bundle_sizes)),
            Self::named("operandSegmentSizes", Attribute::dense_i32(&[n, bundle_n])),
        ];
        if !tags.is_empty() {
            props.push(Self::named("op_bundle_tags", Attribute::Array(tags)));
        }
        if !dict.iter().any(|a| a.name == "fastmathFlags") {
            props.push(Self::named("fastmathFlags", Attribute::dialect_with("llvm.fastmath", "none")));
        }
        if let Some(a) = Attribute::dicts(arg_dicts) {
            props.push(Self::named("arg_attrs", a));
        }
        if let Some(a) = Attribute::dicts(res_dicts) {
            props.push(Self::named("res_attrs", a));
        }
        let (properties, attributes) = Self::split(p, "llvm.call_intrinsic", props, dict);
        let loc = p.opt_loc()?;
        Ok(Operation { name: "llvm.call_intrinsic".into(), operands, properties, attributes, ty: FunctionType { inputs, results }, loc, ..Operation::default() })
    }

    /// `^bb(%a, %b : t, u)`: a successor and the operands it is given
    pub(super) fn print_dest<'a, O: crate::Registry<'a>>(p: &mut Printer<'_, '_, 'a, O>, b: crate::BlockId, vs: &[crate::ValueId], ts: &[Type<'_>]) -> fmt::Result {
        p.successor(b)?;
        if vs.is_empty() {
            return Ok(());
        }
        p.write_char('(')?;
        p.values(vs, ", ")?;
        write!(p, " : {})", crate::Sep(ts, ", "))
    }

    /// What [`Self::print_dest`] writes
    #[allow(clippy::type_complexity)]
    pub(super) fn parse_dest<'a, O: crate::Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(crate::BlockId, Vec<crate::ValueId>, Vec<Type<'a>>)> {
        let b = p.successor()?;
        if !p.eat("(") {
            return Ok((b, Vec::new(), Vec::new()));
        }
        let vs = p.values()?;
        p.expect(":")?;
        let ts = p.types()?;
        p.expect(")")?;
        if vs.len() != ts.len() {
            return p.err("a type for each operand of a successor");
        }
        Ok((b, vs, ts))
    }

    #[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
    /// `llvm.invoke cc @f(%a) to ^ok(..) unwind ^err(..) vararg(t) [bundles] {attrs} : (ta) -> r`
    /// (LLVMDialect.cpp), `%fp, (ta) -> r` after `:` for an indirect one
    pub(super) fn print_invoke<'a, O: crate::Registry<'a>>(op: &Operation<'_>, p: &mut Printer<'_, '_, 'a, O>) -> Option<fmt::Result> {
        let sizes = Self::prop(op, "operandSegmentSizes")?.dense_values()?;
        let [callee_n, normal_n, unwind_n, bundle_n] = sizes[..] else { return None };
        let [callee_n, normal_n, unwind_n, bundle_n] = [callee_n, normal_n, unwind_n, bundle_n].map(|n| usize::try_from(n).unwrap_or(usize::MAX));
        let total = callee_n.checked_add(normal_n)?.checked_add(unwind_n)?.checked_add(bundle_n)?;
        let bundle_sizes = Self::prop(op, "op_bundle_sizes")?.dense_values()?;
        let tags: Vec<&str> = match Self::prop(op, "op_bundle_tags") {
            Some(Attribute::Array(ts)) => ts.iter().map(|t| if let Attribute::Str { lit, .. } = t { Some(&**lit) } else { None }).collect::<Option<_>>()?,
            None => Vec::new(),
            Some(_) => return None,
        };
        let [normal, unwind] = op.successors[..] else { return None };
        if op.operands.len() != total || op.ty.inputs.len() != total || tags.len() != bundle_sizes.len() || bundle_sizes.iter().sum::<i64>() != i64::try_from(bundle_n).ok()? {
            return None;
        }
        let callee = Self::prop(op, "callee");
        let skip = usize::from(callee.is_none());
        if callee_n < skip {
            return None;
        }
        let (vs, ts) = (&op.operands, &op.ty.inputs);
        let (n0, n1, n2) = (callee_n, callee_n + normal_n, callee_n + normal_n + unwind_n);
        let cconv = Self::prop(op, "CConv").and_then(|a| a.case_of("llvm.cconv")).filter(|c| *c != "ccc");
        let attrs = Self::visible(op, &["callee", "operandSegmentSizes", "CConv", "var_callee_type", "op_bundle_sizes", "op_bundle_tags", "arg_attrs", "res_attrs"]);
        let ids = p.ids();
        Some((|| {
            p.op_name(&op.name)?;
            p.write_char(' ')?;
            if let Some(c) = cconv {
                write!(p, "{c} ")?;
            }
            match callee {
                Some(c) => write!(p, "{c}")?,
                None => write!(p, "{}", ids.v(vs[0]))?,
            }
            write!(p, "({}) to ", ids.vs(&vs[skip..n0], ", "))?;
            Self::print_dest(p, normal, &vs[n0..n1], &ts[n0..n1])?;
            p.write_str(" unwind ")?;
            Self::print_dest(p, unwind, &vs[n1..n2], &ts[n1..n2])?;
            if let Some(Attribute::Type(t)) = Self::prop(op, "var_callee_type") {
                write!(p, " vararg({t})")?;
            }
            Self::print_bundles(p, &tags, &bundle_sizes, &vs[n2..], &ts[n2..])?;
            p.attr_dict("", &attrs, &[])?;
            p.write_str(" : ")?;
            if skip == 1 {
                write!(p, "{}, ", ts[0])?;
            }
            Self::types_with_attrs(p, &ts[skip..n0], Self::prop(op, "arg_attrs"))?;
            Self::print_results(p, op)?;
            p.loc(&op.loc)
        })())
    }

    #[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
    pub(super) fn parse_invoke<'a, O: crate::Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<Operation<'a>> {
        let mut cconv = None;
        if { p.ws(); p.peek() }.is_some_and(|c| c.is_ascii_alphabetic() || c == b'_') {
            cconv = Some(p.ident()?);
        }
        let mut operands = Vec::new();
        let callee = if { p.ws(); p.peek() } == Some(b'@') {
            Some(p.symbol()?)
        } else {
            operands.push(p.value()?);
            None
        };
        p.expect("(")?;
        operands.extend(p.list(")", Parser::value)?);
        p.expect_lit("to")?;
        let (normal, normal_vs, normal_ts) = Self::parse_dest(p)?;
        p.expect_lit("unwind")?;
        let (unwind, unwind_vs, unwind_ts) = Self::parse_dest(p)?;
        let var_callee_type = if p.eat_kw("vararg") {
            p.expect("(")?;
            let t = p.ty()?;
            p.expect(")")?;
            Some(t)
        } else {
            None
        };
        let (bundle_values, bundle_types, bundle_sizes, tags) = Self::parse_bundles(p)?;
        let dict = p.opt_dict()?;
        p.expect(":")?;
        let mut inputs = Vec::new();
        if callee.is_none() {
            inputs.push(p.ty()?);
            p.expect(",")?;
        }
        let (arg_types, arg_dicts) = Self::parse_types_with_attrs(p)?;
        inputs.extend(arg_types);
        let (results, res_dicts) = Self::parse_results(p)?;
        if inputs.len() != operands.len() {
            return p.err("`llvm.invoke`: a type for each operand");
        }
        let count = |n: usize| i64::try_from(n).unwrap_or(0);
        let sizes = [count(operands.len()), count(normal_vs.len()), count(unwind_vs.len()), count(bundle_values.len())];
        operands.extend(normal_vs);
        operands.extend(unwind_vs);
        operands.extend(bundle_values);
        inputs.extend(normal_ts);
        inputs.extend(unwind_ts);
        inputs.extend(bundle_types);
        let mut props = vec![Self::named("op_bundle_sizes", Attribute::dense_i32(&bundle_sizes)), Self::named("operandSegmentSizes", Attribute::dense_i32(&sizes))];
        if !tags.is_empty() {
            props.push(Self::named("op_bundle_tags", Attribute::Array(tags)));
        }
        if let Some(c) = callee {
            props.push(Self::named("callee", Attribute::SymbolRef(vec![c.into()])));
        }
        props.push(Self::named("CConv", Attribute::dialect_with("llvm.cconv", cconv.unwrap_or("ccc"))));
        if let Some(t) = var_callee_type {
            props.push(Self::named("var_callee_type", Attribute::Type(t)));
        }
        if let Some(a) = Attribute::dicts(arg_dicts) {
            props.push(Self::named("arg_attrs", a));
        }
        if let Some(a) = Attribute::dicts(res_dicts) {
            props.push(Self::named("res_attrs", a));
        }
        let (properties, attributes) = Self::split(p, "llvm.invoke", props, dict);
        let loc = p.opt_loc()?;
        Ok(Operation { name: "llvm.invoke".into(), operands, successors: vec![normal, unwind], properties, attributes, ty: FunctionType { inputs, results }, loc, ..Operation::default() })
    }

    #[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
    /// `llvm.landingpad cleanup (catch %a : t) (filter %b : !llvm.array<..>) : r` (LLVMDialect.cpp):
    /// a clause of an array a filter, else a catch
    pub(super) fn print_landingpad<'a, O: crate::Registry<'a>>(op: &Operation<'_>, p: &mut Printer<'_, '_, 'a, O>) -> Option<fmt::Result> {
        let [result] = op.ty.results.as_slice() else { return None };
        if op.operands.len() != op.ty.inputs.len() {
            return None;
        }
        let cleanup = Self::prop_present(op, "cleanup");
        let attrs = Self::visible(op, &["cleanup"]);
        let ids = p.ids();
        Some((|| {
            p.op_name(&op.name)?;
            p.write_str(if cleanup { " cleanup " } else { " " })?;
            for (v, t) in op.operands.iter().zip(&op.ty.inputs) {
                let kind = if alloc::format!("{t}").starts_with("!llvm.array<") { "filter" } else { "catch" };
                write!(p, "({kind} {} : {t}) ", ids.v(*v))?;
            }
            p.attr_dict("", &attrs, &[])?;
            write!(p, ": {result}")?;
            p.loc(&op.loc)
        })())
    }

    #[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
    pub(super) fn parse_landingpad<'a, O: crate::Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<Operation<'a>> {
        let cleanup = p.eat_kw("cleanup");
        let (mut operands, mut inputs) = (Vec::new(), Vec::new());
        while p.eat("(") {
            if !p.eat_kw("filter") {
                p.expect_lit("catch")?;
            }
            operands.push(p.value()?);
            p.expect(":")?;
            inputs.push(p.ty()?);
            p.expect(")")?;
        }
        let dict = p.opt_dict()?;
        p.expect(":")?;
        let result = p.ty()?;
        let props = if cleanup { vec![NamedAttr { name: Str::Borrowed("cleanup"), value: None }] } else { Vec::new() };
        let (properties, attributes) = Self::split(p, "llvm.landingpad", props, dict);
        let loc = p.opt_loc()?;
        Ok(Operation { name: "llvm.landingpad".into(), operands, properties, attributes, ty: FunctionType { inputs, results: vec![result] }, loc, ..Operation::default() })
    }

    pub(super) fn compatible(t: &Type<'_>) -> bool {
        match t {
            Type::Integer { .. } | Type::Float(_) | Type::Extended(_) => true,
            Type::Shaped(s) => s.kind == ShapedKind::Vector && Self::compatible(&s.elem),
            _ => false,
        }
    }

    #[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
    pub(super) fn print_func<'a, O: crate::Registry<'a>>(op: &Operation<'_>, p: &mut Printer<'_, '_, 'a, O>) -> Option<fmt::Result> {
        let Some(Attribute::Str { lit: name, .. }) = Self::prop(op, "sym_name") else { return None };
        let Some(Attribute::Type(fty)) = Self::prop(op, "function_type") else { return None };
        let Ok(LlvmType::Func { ret, params, vararg }) = LlvmType::try_from(fty) else { return None };
        let rebuilt: Type<'_> = LlvmType::Func { ret: ret.clone(), params: params.clone(), vararg }.into();
        if rebuilt != *fty {
            return None;
        }
        // `#llvm.vscale_range<minRange = 1 : i32, maxRange = 2 : i32>` as `vscale_range(1, 2)`
        let vscale = match Self::prop(op, "vscale_range") {
            None => None,
            Some(a) => {
                let Attribute::Extended { ext, .. } = a else { return None };
                let ints: Vec<i64> = ext.inner()?.split(',').filter_map(|e| e.split('=').nth(1)?.split(':').next()?.trim().parse().ok()).collect();
                let [min, max] = ints[..] else { return None };
                Some((min, max))
            }
        };
        let linkage = Self::prop(op, "linkage").and_then(|a| a.case_of("llvm.linkage")).filter(|l| *l != "external");
        let visibility = VISIBILITIES.get(usize::try_from(Self::int(Self::prop(op, "visibility_")).unwrap_or(0)).ok()?)?;
        let unnamed = UNNAMED_ADDRS.get(usize::try_from(Self::int(Self::prop(op, "unnamed_addr")).unwrap_or(0)).ok()?)?;
        let cconv = Self::prop(op, "CConv").and_then(|a| a.case_of("llvm.cconv")).filter(|c| *c != "ccc");
        let body = op.regions.first().copied().filter(|r| !p.region_empty(*r));
        let args = body.and_then(|r| p.entry_args(r)).unwrap_or_default();
        if body.is_some() && args.len() != params.len() {
            return None;
        }
        let void = matches!(LlvmType::try_from(&*ret), Ok(LlvmType::Void));
        let (arg_attrs, res_attrs) = (Self::prop(op, "arg_attrs"), Self::prop(op, "res_attrs"));
        let attrs = Self::visible(op, &["sym_name", "function_type", "arg_attrs", "res_attrs", "linkage", "CConv", "visibility_", "comdat", "unnamed_addr", "vscale_range"]);
        Some((|| {
            p.op_name(&op.name)?;
            p.write_char(' ')?;
            for kw in [linkage, Some(*visibility).filter(|v| !v.is_empty()), Some(*unnamed).filter(|u| !u.is_empty()), cconv].into_iter().flatten() {
                write!(p, "{kw} ")?;
            }
            p.sym_name(name)?;
            p.write_char('(')?;
            for (i, t) in params.iter().enumerate() {
                p.write_str(if i > 0 { ", " } else { "" })?;
                match args.get(i) {
                    Some(a) => {
                        p.value(a.value)?;
                        write!(p, ": {t}")?
                    }
                    None => write!(p, "{t}")?,
                }
                if let Some(d) = arg_attrs.and_then(|a| a.dict_at(i)) {
                    write!(p, " {d}")?;
                }
                if let Some(a) = args.get(i) {
                    p.loc(&a.loc)?;
                }
            }
            if vararg {
                p.write_str(if params.is_empty() { "..." } else { ", ..." })?;
            }
            p.write_char(')')?;
            if !void {
                match res_attrs.and_then(|a| a.dict_at(0)) {
                    None if !matches!(&*ret, Type::Function(_)) => write!(p, " -> {ret}")?,
                    _ => {
                        p.write_str(" -> ")?;
                        Self::types_with_attrs(p, core::slice::from_ref(&*ret), res_attrs)?;
                    }
                }
            }
            if let Some((min, max)) = vscale {
                write!(p, " vscale_range({min}, {max})")?;
            }
            if let Some(c) = Self::prop(op, "comdat") {
                write!(p, " comdat({c})")?;
            }
            p.attr_dict("attributes ", &attrs, &[])?;
            if let Some(r) = body {
                p.write_char(' ')?;
                p.region(r, false)?;
            }
            p.loc(&op.loc)
        })())
    }

    #[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
    pub(super) fn parse_func<'a, O: crate::Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<Operation<'a>> {
        let (mut linkage, mut visibility, mut unnamed, mut cconv) = (None, 0i64, 0i64, None);
        while { p.ws(); p.peek() }.is_some_and(|c| c.is_ascii_alphabetic() || c == b'_') {
            let kw = p.ident()?;
            if let Some(i) = VISIBILITIES.iter().position(|v| *v == kw).filter(|&i| i > 0) {
                visibility = i64::try_from(i).unwrap_or(0);
            } else if let Some(i) = UNNAMED_ADDRS.iter().position(|v| *v == kw).filter(|&i| i > 0) {
                unnamed = i64::try_from(i).unwrap_or(0);
            } else if LINKAGES.contains(&kw) {
                linkage = Some(kw);
            } else {
                cconv = Some(kw);
            }
        }
        let sym_name = p.sym_name()?;
        p.expect("(")?;
        let mut vararg = false;
        let entries = p.list(")", |p| {
            if p.eat("...") {
                vararg = true;
                return Ok(None);
            }
            let start = p.here();
            let named = { p.ws(); p.peek() } == Some(b'%');
            let name = if named {
                let n = p.sigil('%')?;
                p.expect(":")?;
                Some(n)
            } else {
                None
            };
            let ty = p.ty()?;
            let dict = p.opt_dict()?;
            let loc = if named { p.opt_loc()? } else { None };
            let loc = if named { p.loc_or_file(loc, start) } else { None };
            Ok(Some((name.map(|n| (n, loc)), ty, dict)))
        })?;
        let (results, res_dicts) = if !p.eat("->") {
            (Vec::new(), Vec::new())
        } else if { p.ws(); p.peek() } == Some(b'(') {
            Self::parse_types_with_attrs(p)?
        } else {
            (vec![p.ty()?], vec![Vec::new()])
        };
        let vscale = if p.eat_kw("vscale_range") {
            p.expect("(")?;
            let min: i64 = p.number()?;
            p.expect(",")?;
            let max: i64 = p.number()?;
            p.expect(")")?;
            Some(Attribute::dialect_with("llvm.vscale_range", format!("minRange = {min} : i32, maxRange = {max} : i32")))
        } else {
            None
        };
        let comdat = if p.eat_kw("comdat") {
            p.expect("(")?;
            let c = p.attr()?;
            p.expect(")")?;
            Some(c)
        } else {
            None
        };
        let dict = if p.eat_kw("attributes") { p.dict()? } else { Vec::new() };
        let body = if { p.ws(); p.peek() } == Some(b'{') { Some(p.region()?) } else { None };
        if entries.iter().rev().skip(1).any(Option::is_none) {
            return p.err("variadic arguments must be in the end of the argument list");
        }
        if !entries.iter().flatten().all(|(_, t, _)| Self::compatible(t)) || !results.iter().all(Self::compatible) {
            return p.err("failed to construct function type: expected LLVM types");
        }
        let (mut args, mut params, mut arg_dicts) = (Vec::new(), Vec::new(), Vec::new());
        for (arg, ty, d) in entries.into_iter().flatten() {
            if let Some((name, loc)) = arg {
                args.push(p.new_arg(name, ty.clone(), loc));
            }
            params.push(ty);
            arg_dicts.push(d);
        }
        if let Some(r) = body {
            p.set_entry(r, args);
        }
        let ret = match results.as_slice() {
            [] => LlvmType::Void.into(),
            [t] => t.clone(),
            _ => return p.err("llvm.func returns at most one value"),
        };
        let function_type: Type<'a> = LlvmType::Func { ret: Box::new(ret), params, vararg }.into();
        let mut props = vec![
            Self::named("sym_name", Attribute::Str { lit: Str::Owned(sym_name), ty: None }),
            Self::named("function_type", Attribute::Type(function_type)),
            Self::named("unnamed_addr", Attribute::i64(unnamed)),
        ];
        props.push(Self::named("linkage", Attribute::dialect_with("llvm.linkage", linkage.unwrap_or("external"))));
        props.push(Self::named("visibility_", Attribute::i64(visibility)));
        props.push(Self::named("CConv", Attribute::dialect_with("llvm.cconv", cconv.unwrap_or("ccc"))));
        if let Some(c) = comdat {
            props.push(Self::named("comdat", c));
        }
        if let Some(v) = vscale {
            props.push(Self::named("vscale_range", v));
        }
        if let Some(a) = Attribute::dicts(arg_dicts) {
            props.push(Self::named("arg_attrs", a));
        }
        if let Some(a) = Attribute::dicts(res_dicts) {
            props.push(Self::named("res_attrs", a));
        }
        let (properties, attributes) = Self::split(p, "llvm.func", props, dict);
        let regions = vec![body.unwrap_or_else(|| p.empty_region())];
        let loc = p.opt_loc()?;
        Ok(Operation { name: "llvm.func".into(), properties, attributes, regions, loc, ..Operation::default() })
    }
}

pub(super) trait PeekWs {
    fn peek_ws(&mut self) -> Option<u8>;
}

// ---- from llvm_types.rs ----

#[derive(Debug, Clone, PartialEq)]
pub enum LlvmType<'a> {
    Ptr(u32),
    Void,
    Label,
    Metadata,
    X86Amx,
    PpcFp128,
    Array(u64, Box<Type<'a>>),
    Struct { name: Option<String>, packed: bool, body: Option<Vec<Type<'a>>>, opaque: bool },
    Func { ret: Box<Type<'a>>, params: Vec<Type<'a>>, vararg: bool },
    Target { name: String, types: Vec<Type<'a>>, ints: Vec<u32> },
}

impl<'a> LlvmType<'a> {
    #[inline]
    pub fn ptr() -> Type<'a> {
        LlvmType::Ptr(0).into()
    }

    #[inline]
    pub fn literal(body: Vec<Type<'a>>) -> Type<'a> {
        LlvmType::Struct { name: None, packed: false, body: Some(body), opaque: false }.into()
    }

    #[inline]
    pub fn array(n: u64, t: Type<'a>) -> Type<'a> {
        LlvmType::Array(n, t.into()).into()
    }

    #[inline]
    pub fn void() -> Type<'a> {
        LlvmType::Void.into()
    }

    pub(super) fn parts(&self, ctx: &mut Vec<(String, bool)>) -> (&'static str, Option<String>) {
        let list = |ts: &[Type<'a>], ctx: &mut Vec<(String, bool)>| ts.iter().map(|t| Self::nested(t, ctx)).collect::<Vec<_>>().join(", ");
        match self {
            LlvmType::Ptr(0) => ("ptr", None),
            LlvmType::Ptr(n) => ("ptr", Some(format!("<{n}>"))),
            LlvmType::Void => ("void", None),
            LlvmType::Label => ("label", None),
            LlvmType::Metadata => ("metadata", None),
            LlvmType::X86Amx => ("x86_amx", None),
            LlvmType::PpcFp128 => ("ppc_fp128", None),
            LlvmType::Array(n, t) => ("array", Some(format!("<{n} x {}>", Self::nested(t, ctx)))),
            LlvmType::Struct { name, packed, body, opaque } => {
                let mut s = String::from("<");
                if let Some(n) = name {
                    s.push_str(&format!("\"{n}\""));
                    if body.is_none() && !opaque {
                        s.push('>');
                        return ("struct", Some(s));
                    }
                    s.push_str(", ");
                }
                if *opaque {
                    s.push_str("opaque>");
                    return ("struct", Some(s));
                }
                if *packed {
                    s.push_str("packed ");
                }
                let b = body.as_deref().unwrap_or(&[]);
                let pushed = name.as_ref().map(|n| {
                    ctx.push((n.clone(), true));
                    let c = b.iter().all(|t| Self::compatible_in(t, ctx));
                    ctx.last_mut().expect("pushed").1 = c;
                });
                s.push_str(&format!("({})", list(b, ctx)));
                if pushed.is_some() {
                    ctx.pop();
                }
                s.push('>');
                ("struct", Some(s))
            }
            LlvmType::Func { ret, params, vararg } => {
                let mut ps = list(params, ctx);
                if *vararg {
                    ps = if ps.is_empty() { String::from("...") } else { format!("{ps}, ...") };
                }
                ("func", Some(format!("<{} ({ps})>", Self::nested(ret, ctx))))
            }
            LlvmType::Target { name, types, ints } => {
                let mut s = format!("<\"{name}\"");
                for t in types {
                    s.push_str(&format!(", {}", Self::nested(t, ctx)));
                }
                for n in ints {
                    s.push_str(&format!(", {n}"));
                }
                s.push('>');
                ("target", Some(s))
            }
        }
    }

    pub(super) fn nested(t: &Type<'a>, ctx: &mut Vec<(String, bool)>) -> String {
        match LlvmType::try_from(t) {
            Ok(l) if Self::compatible_in(t, ctx) => {
                let (m, b) = l.parts(ctx);
                format!("{m}{}", b.unwrap_or_default())
            }
            Ok(l) => {
                let (m, b) = l.parts(ctx);
                format!("!llvm.{m}{}", b.unwrap_or_default())
            }
            Err(()) => format!("{t}"),
        }
    }

    pub(super) fn parse_nested(s: &str) -> Option<(Type<'static>, &str)> {
        let s = s.trim_start();
        let word_end = s.find(|c: char| !c.is_ascii_alphanumeric() && c != '_').unwrap_or(s.len());
        let (word, rest) = s.split_at(word_end);
        let llvm = match word {
            "ptr" | "void" | "label" | "metadata" | "x86_amx" | "ppc_fp128" | "array" | "struct" | "func" | "target" => true,
            _ => false,
        };
        if llvm {
            let body_len = if rest.starts_with('<') { Self::group_len(rest)? } else { 0 };
            let ty = LlvmType::from_parts(word, (body_len > 0).then(|| &rest[..body_len]))?;
            return Some((ty.into(), &rest[body_len..]));
        }
        // a type alone: a parser of no op
        let mut p = crate::parse::Parser::<'_, '_, crate::parse::NoOps>::new(s);
        let ty = p.ty().ok().and_then(|t| Content::convert(&t).ok())?;
        let used = p.pos();
        Some((ty, &s[used..]))
    }

    pub(super) fn group_len(s: &str) -> Option<usize> {
        let mut depth = 0i32;
        let mut quote = false;
        for (i, c) in s.char_indices() {
            match c {
                '"' => quote = !quote,
                _ if quote => {}
                '<' | '(' | '[' | '{' => depth += 1,
                '>' | ')' | ']' | '}' => {
                    depth -= 1;
                    if depth == 0 {
                        return Some(i + 1);
                    }
                }
                _ => {}
            }
        }
        None
    }

    pub(super) fn list(mut s: &str) -> Option<Vec<Type<'static>>> {
        let mut out = Vec::new();
        s = s.trim();
        while !s.is_empty() {
            let (t, rest) = Self::parse_nested(s)?;
            out.push(t);
            s = rest.trim_start();
            s = s.strip_prefix(',').unwrap_or(s).trim_start();
        }
        Some(out)
    }

    pub(super) fn from_parts(mnemonic: &str, body: Option<&str>) -> Option<LlvmType<'static>> {
        let inner = body.map(|b| &b[1..b.len() - 1]);
        Some(match mnemonic {
            "ptr" => LlvmType::Ptr(inner.map_or(Some(0), |n| n.trim().parse().ok())?),
            "void" => LlvmType::Void,
            "label" => LlvmType::Label,
            "metadata" => LlvmType::Metadata,
            "x86_amx" => LlvmType::X86Amx,
            "ppc_fp128" => LlvmType::PpcFp128,
            "array" => {
                let (n, t) = inner?.split_once(" x ")?;
                LlvmType::Array(n.trim().parse().ok()?, Self::parse_nested(t)?.0.into())
            }
            "struct" => {
                let mut s = inner?.trim();
                let mut name = None;
                if let Some(after) = s.strip_prefix('"') {
                    let end = after.find('"')?;
                    name = Some(String::from(&after[..end]));
                    s = after[end + 1..].trim_start().strip_prefix(',').unwrap_or(&after[end + 1..]).trim_start();
                }
                let packed = s.starts_with("packed");
                if packed {
                    s = s["packed".len()..].trim_start();
                }
                let opaque = s == "opaque";
                let body = if opaque || s.is_empty() && name.is_some() { None } else { Some(Self::list(s.strip_prefix('(')?.strip_suffix(')')?)?) };
                LlvmType::Struct { name, packed, body, opaque }
            }
            "func" => {
                let s = inner?.trim();
                let (ret, rest) = Self::parse_nested(s)?;
                let params = rest.trim().strip_prefix('(')?.strip_suffix(')')?.trim();
                let (params, vararg) = match params.strip_suffix("...") {
                    Some(p) => (p.trim().trim_end_matches(',').trim(), true),
                    None => (params, false),
                };
                LlvmType::Func { ret: ret.into(), params: Self::list(params)?, vararg }
            }
            "target" => {
                let after = inner?.trim().strip_prefix('"')?;
                let end = after.find('"')?;
                let name = String::from(&after[..end]);
                let mut rest = after[end + 1..].trim_start();
                let (mut types, mut ints) = (Vec::new(), Vec::new());
                while let Some(r) = rest.strip_prefix(',') {
                    let r = r.trim_start();
                    if r.starts_with(|c: char| c.is_ascii_digit()) {
                        let n = r.find(|c: char| !c.is_ascii_digit()).unwrap_or(r.len());
                        ints.push(r[..n].parse().ok()?);
                        rest = r[n..].trim_start();
                    } else {
                        if !ints.is_empty() {
                            return None;
                        }
                        let (t, r) = Self::parse_nested(r)?;
                        types.push(t);
                        rest = r.trim_start();
                    }
                }
                if !rest.is_empty() {
                    return None;
                }
                LlvmType::Target { name, types, ints }
            }
            _ => return None,
        })
    }

    #[inline]
    pub fn compatible(t: &Type<'_>) -> bool {
        Self::compatible_in(t, &mut Vec::new())
    }

    pub(super) fn compatible_in(t: &Type<'_>, ctx: &mut Vec<(String, bool)>) -> bool {
        match t {
            Type::Integer { signedness, .. } => *signedness == Signedness::Signless,
            Type::Float(k) => matches!(k, FloatKind::BF16 | FloatKind::F16 | FloatKind::F32 | FloatKind::F64 | FloatKind::F80 | FloatKind::F128),
            Type::Shaped(s) if s.kind == ShapedKind::Vector => s.shape.as_ref().is_some_and(|d| d.len() == 1) && Self::compatible_in(&s.elem, ctx) && !matches!(*s.elem, Type::Index),
            Type::Extended(_) => match LlvmType::try_from(t) {
                Ok(LlvmType::Array(_, e)) => Self::compatible_in(&e, ctx),
                Ok(LlvmType::Struct { name, body: Some(b), .. }) => {
                    ctx.push((name.unwrap_or_default(), true));
                    let c = b.iter().all(|e| Self::compatible_in(e, ctx));
                    ctx.pop();
                    c
                }
                Ok(LlvmType::Struct { name: Some(n), body: None, opaque: false, .. }) => ctx.iter().rev().find(|(m, _)| *m == n).is_none_or(|(_, c)| *c),
                Ok(LlvmType::Func { ret, params, .. }) => Self::compatible_in(&ret, ctx) && params.iter().all(|p| Self::compatible_in(p, ctx)),
                Ok(_) => true,
                Err(()) => false,
            },
            _ => false,
        }
    }
}

impl TryFrom<&Type<'_>> for LlvmType<'static> {
    type Error = ();

    #[inline]
    fn try_from(t: &Type<'_>) -> Result<Self, ()> {
        let Type::Extended(e) = t else { return Err(()) };
        let m = e.name.strip_prefix("llvm.").ok_or(())?;
        LlvmType::from_parts(m, e.body.as_deref()).ok_or(())
    }
}
