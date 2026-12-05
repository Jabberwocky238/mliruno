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

    

    /// The results [`Self::print_results`] writes, each with its attributes
    pub(super) fn parse_results<'a, O: crate::Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(Vec<Type<'a>>, Vec<Vec<NamedAttr<'a>>>)> {
        p.expect("->")?;
        if { p.ws(); p.peek() } == Some(b'(') { Self::parse_types_with_attrs(p) } else { Ok((vec![p.ty()?], vec![Vec::new()])) }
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

    

    pub(super) fn compatible(t: &Type<'_>) -> bool {
        match t {
            Type::Integer { .. } | Type::Float(_) | Type::Extended(_) => true,
            Type::Shaped(s) => s.kind == ShapedKind::Vector && Self::compatible(&s.elem),
            _ => false,
        }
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
