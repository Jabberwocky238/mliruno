use crate::common::{Attribute, FunctionType, NamedAttr, Operation, ShapedKind, Str, Template, Type};
use crate::printer::Printer;
use crate::llvm::{AllocaOp, CallIntrinsicOp, CallOp, FCmpOp, GEPOp, ICmpOp, InvokeOp, LLVMFuncOp, LandingpadOp};
use crate::llvm_types::LlvmType;
use crate::parser::{Parser, R};
use alloc::boxed::Box;
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use core::fmt::{self, Write};

pub struct LlvmHand;

const ICMP: [&str; 10] = ["eq", "ne", "slt", "sle", "sgt", "sge", "ult", "ule", "ugt", "uge"];

const FCMP: [&str; 16] = ["_false", "oeq", "ogt", "oge", "olt", "ole", "one", "ord", "ueq", "ugt", "uge", "ult", "ule", "une", "uno", "_true"];

const LINKAGES: [&str; 11] = ["private", "internal", "available_externally", "linkonce", "weak", "common", "appending", "extern_weak", "linkonce_odr", "weak_odr", "external"];

const VISIBILITIES: [&str; 3] = ["", "hidden", "protected"];

const UNNAMED_ADDRS: [&str; 3] = ["", "local_unnamed_addr", "unnamed_addr"];

const TAIL_KINDS: [&str; 4] = ["none", "tail", "musttail", "notail"];

const DYNAMIC_INDEX: i64 = i32::MIN as i64;

const GEP_INBOUNDS_FLAG: i64 = 1;
const GEP_NUSW: i64 = 2;
const GEP_NUW: i64 = 4;

impl LlvmHand {
    pub fn templates() -> [Template; 9] {
        let hand = |generated: Template, parse: for<'a> fn(&mut Parser<'a, '_>) -> R<Operation<'a>>, print: fn(&Operation<'_>, &mut Printer<'_, '_>) -> Option<fmt::Result>| Template { custom: true, parse, print, format: || None, ..generated };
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

    fn prop<'o, 'a>(op: &'o Operation<'a>, name: &str) -> Option<&'o Attribute<'a>> {
        match &op.properties {
            Some(Attribute::Dict(d)) => d.iter().find(|a| a.name == name).and_then(|a| a.value.as_ref()),
            _ => None,
        }
    }

    fn prop_present(op: &Operation<'_>, name: &str) -> bool {
        matches!(&op.properties, Some(Attribute::Dict(d)) if d.iter().any(|a| a.name == name))
    }

    fn int(a: Option<&Attribute<'_>>) -> Option<i64> {
        a?.int().ok()?.try_into().ok()
    }

    fn visible<'a>(op: &Operation<'a>, elide: &[&str]) -> Vec<NamedAttr<'a>> {
        let props = match &op.properties {
            Some(Attribute::Dict(d)) => d.as_slice(),
            _ => &[],
        };
        let mut all: Vec<NamedAttr<'a>> = props.iter().chain(&op.attributes).filter(|a| !elide.contains(&&*a.name)).cloned().collect();
        all.sort_by(|a, b| a.name.cmp(&b.name));
        all
    }

    fn fastmath_elided(op: &Operation<'_>) -> bool {
        Self::prop(op, "fastmathFlags").and_then(|a| a.case_of("llvm.fastmath")) == Some("none")
    }

    fn split<'a>(p: &Parser<'a, '_>, name: &str, mut props: Vec<NamedAttr<'a>>, dict: Vec<NamedAttr<'a>>) -> (Option<Attribute<'a>>, Vec<NamedAttr<'a>>) {
        let inherent = p.opt().op_info(name).map_or(&[][..], |i| i.inherent);
        let mut attrs = Vec::new();
        for a in dict {
            if inherent.contains(&&*a.name) { props.push(a) } else { attrs.push(a) }
        }
        props.sort_by(|a, b| a.name.cmp(&b.name));
        ((!props.is_empty()).then_some(Attribute::Dict(props)), attrs)
    }

    fn named<'a>(name: &str, value: Attribute<'a>) -> NamedAttr<'a> {
        NamedAttr { name: Str::Owned(name.into()), value: Some(value) }
    }

    fn types_with_attrs(p: &mut Printer<'_, '_>, types: &[Type<'_>], attrs: Option<&Attribute<'_>>) -> fmt::Result {
        p.write_char('(')?;
        for (i, t) in types.iter().enumerate() {
            write!(p, "{}{t}", if i > 0 { ", " } else { "" })?;
            if let Some(d) = attrs.and_then(|a| a.dict_at(i)) {
                write!(p, " {d}")?;
            }
        }
        p.write_char(')')
    }

    fn parse_types_with_attrs<'a>(p: &mut Parser<'a, '_>) -> R<(Vec<Type<'a>>, Vec<Vec<NamedAttr<'a>>>)> {
        p.expect("(")?;
        let items = p.list(")", |p| Ok((p.ty()?, p.opt_dict()?)))?;
        Ok(items.into_iter().unzip())
    }

    fn print_icmp(op: &Operation<'_>, p: &mut Printer<'_, '_>) -> Option<fmt::Result> {
        Self::print_cmp(op, p, &ICMP)
    }

    fn print_fcmp(op: &Operation<'_>, p: &mut Printer<'_, '_>) -> Option<fmt::Result> {
        Self::print_cmp(op, p, &FCMP)
    }

    fn print_cmp(op: &Operation<'_>, p: &mut Printer<'_, '_>, names: &[&str]) -> Option<fmt::Result> {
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

    fn parse_icmp<'a>(p: &mut Parser<'a, '_>) -> R<Operation<'a>> {
        Self::parse_cmp(p, "llvm.icmp", &ICMP)
    }

    fn parse_fcmp<'a>(p: &mut Parser<'a, '_>) -> R<Operation<'a>> {
        Self::parse_cmp(p, "llvm.fcmp", &FCMP)
    }

    fn parse_cmp<'a>(p: &mut Parser<'a, '_>, name: &'static str, names: &[&str]) -> R<Operation<'a>> {
        let pred = p.string()?;
        let Some(index) = names.iter().position(|n| *n == pred) else { return p.err(format!("'{pred}' is an incorrect value of the 'predicate' attribute")) };
        let a = p.value()?;
        p.expect(",")?;
        let b = p.value()?;
        let dict = p.opt_dict()?;
        p.expect(":")?;
        let t = p.ty()?;
        let res = match &t {
            Type::Shaped(s) if s.kind == ShapedKind::Vector => Type::Shaped(Box::new(crate::common::Shaped { elem: Box::new(Type::I1), ..(**s).clone() })),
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

    fn gep_flags(v: i64) -> String {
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

    fn print_gep(op: &Operation<'_>, p: &mut Printer<'_, '_>) -> Option<fmt::Result> {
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

    fn parse_gep<'a>(p: &mut Parser<'a, '_>) -> R<Operation<'a>> {
        let mut flags = 0i64;
        while p.peek_ws() != Some(b'%') {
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
            if p.peek_ws() == Some(b'%') {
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

    fn print_alloca(op: &Operation<'_>, p: &mut Printer<'_, '_>) -> Option<fmt::Result> {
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

    fn parse_alloca<'a>(p: &mut Parser<'a, '_>) -> R<Operation<'a>> {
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

    fn print_call(op: &Operation<'_>, p: &mut Printer<'_, '_>) -> Option<fmt::Result> {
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

    fn parse_call<'a>(p: &mut Parser<'a, '_>) -> R<Operation<'a>> {
        let (mut cconv, mut tail) = (None, None);
        while p.peek_ws().is_some_and(|c| c.is_ascii_alphabetic() || c == b'_') {
            let kw = p.ident()?;
            if TAIL_KINDS.contains(&kw) { tail = Some(kw) } else { cconv = Some(kw) }
        }
        let mut operands = Vec::new();
        let callee = if p.peek_ws() == Some(b'@') {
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

    /// The operands an `llvm.call`-like op calls with (before its bundles), the operands of each
    /// bundle and the bundles' tags, where those agree
    fn bundles<'o>(op: &'o Operation<'_>) -> Option<(usize, Vec<i64>, Vec<&'o str>)> {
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
    fn print_bundles(p: &mut Printer<'_, '_>, tags: &[&str], sizes: &[i64], values: &[crate::ValueId], types: &[Type<'_>]) -> fmt::Result {
        if tags.is_empty() {
            return Ok(());
        }
        let ids = p.ids();
        p.write_str(" [")?;
        let mut at = 0;
        for (i, (tag, &n)) in tags.iter().zip(sizes).enumerate() {
            let n = usize::try_from(n).unwrap_or(0);
            write!(p, "{}\"{tag}\"(", if i > 0 { ", " } else { "" })?;
            if n > 0 {
                write!(p, "{}", ids.vs(&values[at..at + n], ", "))?;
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
    fn parse_bundles<'a>(p: &mut Parser<'a, '_>) -> R<(Vec<crate::ValueId>, Vec<Type<'a>>, Vec<i64>, Vec<Attribute<'a>>)> {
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

    /// ` -> t`, ` -> (t {attrs})`, ` -> ()` (`printFunctionSignature`): an op's results
    fn print_results(p: &mut Printer<'_, '_>, op: &Operation<'_>) -> fmt::Result {
        p.write_str(" -> ")?;
        let res_attrs = Self::prop(op, "res_attrs");
        match op.ty.results.as_slice() {
            [t] if res_attrs.and_then(|a| a.dict_at(0)).is_none() && !matches!(t, Type::Function(_)) => write!(p, "{t}"),
            ts => Self::types_with_attrs(p, ts, res_attrs),
        }
    }

    /// The results [`Self::print_results`] writes, each with its attributes
    fn parse_results<'a>(p: &mut Parser<'a, '_>) -> R<(Vec<Type<'a>>, Vec<Vec<NamedAttr<'a>>>)> {
        p.expect("->")?;
        if p.peek_ws() == Some(b'(') { Self::parse_types_with_attrs(p) } else { Ok((vec![p.ty()?], vec![Vec::new()])) }
    }

    /// `llvm.call_intrinsic "llvm.round"(%x) [bundles] {attrs} : (f32) -> f32` (LLVMDialect.cpp)
    fn print_call_intrinsic(op: &Operation<'_>, p: &mut Printer<'_, '_>) -> Option<fmt::Result> {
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

    fn parse_call_intrinsic<'a>(p: &mut Parser<'a, '_>) -> R<Operation<'a>> {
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
    fn print_dest(p: &mut Printer<'_, '_>, b: crate::BlockId, vs: &[crate::ValueId], ts: &[Type<'_>]) -> fmt::Result {
        p.successor(b)?;
        if vs.is_empty() {
            return Ok(());
        }
        let ids = p.ids();
        write!(p, "({} : {})", ids.vs(vs, ", "), crate::printer::Sep(ts, ", "))
    }

    /// What [`Self::print_dest`] writes
    #[allow(clippy::type_complexity)]
    fn parse_dest<'a>(p: &mut Parser<'a, '_>) -> R<(crate::BlockId, Vec<crate::ValueId>, Vec<Type<'a>>)> {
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

    /// `llvm.invoke cc @f(%a) to ^ok(..) unwind ^err(..) vararg(t) [bundles] {attrs} : (ta) -> r`
    /// (LLVMDialect.cpp), `%fp, (ta) -> r` after `:` for an indirect one
    fn print_invoke(op: &Operation<'_>, p: &mut Printer<'_, '_>) -> Option<fmt::Result> {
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

    fn parse_invoke<'a>(p: &mut Parser<'a, '_>) -> R<Operation<'a>> {
        let mut cconv = None;
        if p.peek_ws().is_some_and(|c| c.is_ascii_alphabetic() || c == b'_') {
            cconv = Some(p.ident()?);
        }
        let mut operands = Vec::new();
        let callee = if p.peek_ws() == Some(b'@') {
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

    /// `llvm.landingpad cleanup (catch %a : t) (filter %b : !llvm.array<..>) : r` (LLVMDialect.cpp):
    /// a clause of an array a filter, else a catch
    fn print_landingpad(op: &Operation<'_>, p: &mut Printer<'_, '_>) -> Option<fmt::Result> {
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

    fn parse_landingpad<'a>(p: &mut Parser<'a, '_>) -> R<Operation<'a>> {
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

    fn compatible(t: &Type<'_>) -> bool {
        match t {
            Type::Integer { .. } | Type::Float(_) | Type::Extended(_) => true,
            Type::Shaped(s) => s.kind == ShapedKind::Vector && Self::compatible(&s.elem),
            _ => false,
        }
    }

    fn print_func(op: &Operation<'_>, p: &mut Printer<'_, '_>) -> Option<fmt::Result> {
        let Some(Attribute::Str { lit: name, .. }) = Self::prop(op, "sym_name") else { return None };
        let Some(Attribute::Type(fty)) = Self::prop(op, "function_type") else { return None };
        let Ok(LlvmType::Func { ret, params, vararg }) = LlvmType::try_from(fty) else { return None };
        let rebuilt: Type<'_> = LlvmType::Func { ret: ret.clone(), params: params.clone(), vararg }.into();
        if Self::prop(op, "vscale_range").is_some() || rebuilt != *fty {
            return None;
        }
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

    fn parse_func<'a>(p: &mut Parser<'a, '_>) -> R<Operation<'a>> {
        let (mut linkage, mut visibility, mut unnamed, mut cconv) = (None, 0i64, 0i64, None);
        while p.peek_ws().is_some_and(|c| c.is_ascii_alphabetic() || c == b'_') {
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
            let named = p.peek_ws() == Some(b'%');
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
        } else if p.peek_ws() == Some(b'(') {
            Self::parse_types_with_attrs(p)?
        } else {
            (vec![p.ty()?], vec![Vec::new()])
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
        let body = if p.peek_ws() == Some(b'{') { Some(p.region()?) } else { None };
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

trait PeekWs {
    fn peek_ws(&mut self) -> Option<u8>;
}

impl PeekWs for Parser<'_, '_> {
    fn peek_ws(&mut self) -> Option<u8> {
        self.here();
        self.peek()
    }
}
