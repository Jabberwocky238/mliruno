#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

// ---- from omp_ops.rs ----

pub(super) fn desc(name: &str) -> Option<Desc> {
    use Cl::*;
    use Rg::*;
    let (shape, clauses, args): (Shape, &'static [Cl], &'static [Rg]) = match name {
        "omp.parallel" => (Shape::Region, &[Allocate, If, NumThreads, ProcBind], &[Private, Reduction]),
        "omp.teams" => (Shape::Region, &[Allocate, DynGroupprivate, If, NumTeams, ThreadLimit], &[Private, Reduction]),
        "omp.sections" => (Shape::Region, &[Allocate, Nowait], &[Private, Reduction]),
        "omp.scope" => (Shape::Region, &[Allocate, Nowait], &[Private, Reduction]),
        "omp.single" => (Shape::Region, &[Allocate, Copyprivate, Nowait], &[Private]),
        "omp.wsloop" => (Shape::Region, &[Allocate, Linear, Nowait, Order, Ordered, Schedule], &[Private, Reduction]),
        "omp.loop" => (Shape::Region, &[Bind, Order], &[Private, Reduction]),
        "omp.simd" => (Shape::Region, &[Aligned, If, Linear, Nontemporal, Order, Safelen, Simdlen], &[Private, Reduction]),
        "omp.distribute" => (Shape::Region, &[Allocate, DistSchedule, Order], &[Private]),
        "omp.task" => (Shape::Region, &[Affinity, Allocate, Depend, Final, If, Mergeable, Priority, Untied, Detach], &[InReduction, Private]),
        "omp.taskgroup" => (Shape::Region, &[Allocate], &[TaskReduction]),
        "omp.target" => (Shape::Target, &[Allocate, Depend, Device, DynGroupprivate, If, IsDevicePtr, Nowait, ThreadLimit, MapIterated], &[HasDeviceAddr, HostEval, InReduction, Map, Private]),
        "omp.taskwait" => (Shape::Bare, &[Depend, Nowait], &[]),
        "omp.atomic.read" => (Shape::Read, &[Hint, MemoryOrder], &[]),
        "omp.atomic.write" => (Shape::Write, &[Hint, MemoryOrder], &[]),
        "omp.atomic.update" | "omp.atomic.compare" => (Shape::Update, &[Hint, MemoryOrder], &[]),
        "omp.atomic.capture" => (Shape::Capture, &[Hint, MemoryOrder], &[]),
        "omp.critical.declare" => (Shape::Critical, &[Hint], &[]),
        "omp.taskloop.context" => (Shape::Region, &[Allocate, Final, Grainsize, If, Mergeable, Nogroup, NumTasks, Priority, Untied], &[InReduction, Private, Reduction]),
        "omp.target_data" => (Shape::Region, &[Device, If, MapEntries, MapIterated], &[UseDeviceAddr, UseDevicePtr]),
        _ => return None,
    };
    Some(Desc { shape, clauses, args })
}

/// An attribute as MLIR's text has it
pub(super) fn attr_of<'a>(text: &str) -> Attribute<'a> {
    crate::parse::Parser::<'_, '_, crate::parse::NoOps>::read(text, |q| q.attr()).map(|a| a.owned()).unwrap_or(Attribute::Unit)
}

/// `#omp<kind case>`, `#omp<kind(case)>` where `parens`
pub(super) fn omp_enum<'a>(kind: &str, case: &str, parens: bool) -> Attribute<'a> {
    attr_of(&if parens { format!("#omp<{kind}({case})>") } else { format!("#omp<{kind} {case}>") })
}

/// The case of `#omp<kind case>` or `#omp<kind(case)>`
pub(super) fn case_of<'x>(a: &'x Attribute<'_>, kind: &str) -> Option<&'x str> {
    let Attribute::Extended { ext, .. } = a else { return None };
    let body = ext.body.as_deref()?.strip_prefix('<')?.strip_suffix('>')?.strip_prefix(kind)?;
    match body.strip_prefix('(') {
        Some(b) => b.strip_suffix(')'),
        None => body.strip_prefix(' '),
    }
}

/// Whether `t` is `!omp.iterated<..>`, which an iterated list holds apart
pub(super) fn iterated(t: &Type<'_>) -> bool {
    matches!(t, Type::Extended(e) if e.name == "omp.iterated" || (e.name == "omp" && e.body.as_deref().is_some_and(|b| b.starts_with("<iterated"))))
}

/// `%v : t`
pub(super) fn typed<'a, O: crate::Registry<'a>>(p: &mut Parser<'a, '_, O>) -> R<(ValueId, Type<'a>)> {
    let v = p.value()?;
    p.expect(":")?;
    Ok((v, p.ty()?))
}

/// A comma separated list until `)`, `(` already read
pub(super) fn each<'a, O: crate::Registry<'a>>(p: &mut Parser<'a, '_, O>, mut f: impl FnMut(&mut Parser<'a, '_, O>) -> R<()>) -> R<()> {
    loop {
        f(p)?;
        if !p.eat(",") {
            break;
        }
    }
    p.expect(")")
}

/// The clauses of `clauses` in any order, each once
pub(super) fn parse_clauses<'a, O: crate::Registry<'a>>(p: &mut Parser<'a, '_, O>, r: &mut Read<'a>, clauses: &[Cl]) -> R<()> {
    let mut seen = Vec::new();
    loop {
        let Some(c) = clauses.iter().copied().find(|c| !seen.contains(c) && p.eat_kw(c.keyword())) else { break };
        seen.push(c);
        c.parse(p, r)?;
    }
    Ok(())
}

/// What the custom form of the construct `name` reads up to its dictionary: the operands by their
/// groups' names and the properties, and its region (its entry block's arguments those its clauses
/// bind)
pub(super) fn parse_construct<'a, O: crate::Registry<'a>>(p: &mut Parser<'a, '_, O>, name: &str) -> R<(Read<'a>, Option<RegionId>)> {
    let Some(d) = desc(name) else { return p.err(format!("`{name}` is not an omp construct")) };
    let mut r = Read::default();
    let mut region = None;
    match d.shape {
        Shape::Read => {
            let (v, x) = (p.value()?, {
                p.expect("=")?;
                p.value()?
            });
            parse_clauses(p, &mut r, d.clauses)?;
            p.expect(":")?;
            let tv = p.ty()?;
            p.expect(",")?;
            let tx = p.ty()?;
            p.expect(",")?;
            let elem = p.ty()?;
            r.push("x", x, tx);
            r.push("v", v, tv);
            r.prop("element_type", Attribute::Type(elem));
        }
        Shape::Write => {
            let x = p.value()?;
            p.expect("=")?;
            let e = p.value()?;
            parse_clauses(p, &mut r, d.clauses)?;
            p.expect(":")?;
            let tx = p.ty()?;
            p.expect(",")?;
            let te = p.ty()?;
            r.push("x", x, tx);
            r.push("expr", e, te);
        }
        Shape::Critical => {
            let sym = p.sym_name()?;
            r.prop("sym_name", Attribute::str(&sym));
            parse_clauses(p, &mut r, d.clauses)?;
        }
        Shape::Target => {
            p.expect_lit("kernel_type")?;
            p.expect("(")?;
            let k = p.ident()?;
            p.expect(")")?;
            r.prop("kernel_type", omp_enum("kernel_type", k, true));
            parse_clauses(p, &mut r, d.clauses)?;
        }
        _ => parse_clauses(p, &mut r, d.clauses)?,
    }
    if d.shape == Shape::Update {
        let (x, t) = typed(p)?;
        r.push("x", x, t);
    }
    if matches!(d.shape, Shape::Region | Shape::Target | Shape::Update | Shape::Capture) {
        for a in d.args {
            if p.eat_kw(a.keyword()) {
                a.parse(p, &mut r)?;
            }
        }
        // a target's private variables each with its map, `-1` for none (as its C++ reads them)
        if d.shape == Shape::Target
            && !r.props.iter().any(|a| a.name == "private_maps")
            && let Some(Some(Attribute::Array(syms))) = r.props.iter().find(|a| a.name == "private_syms").map(|a| a.value.as_ref())
        {
            let maps = alloc::vec!["-1"; syms.len()].join(", ");
            r.prop("private_maps", attr_of(&format!("array<i64: {maps}>")));
        }
        let args: Vec<_> = core::mem::take(&mut r.args).into_iter().map(|(n, t)| (Str::Owned(n), t, None)).collect();
        let body = if args.is_empty() { p.region()? } else { p.region_with_entry(args)? };
        if d.shape == Shape::Capture {
            p.close_region(body, "omp.terminator")?;
        }
        region = Some(body);
    }
    Ok((r, region))
}

/// The construct `op` named `name` of the operands and properties `v` and the region `body` in its
/// custom form, else (where that would leave something out) in the generic one
pub(super) fn print_construct<'a, O: crate::Registry<'a>>(v: &View<'a>, op: mlircontext::OpId, p: &mut Printer<'_, '_, 'a, O>, name: &str, body: Option<RegionId>) -> fmt::Result {
    match construct_text(v, op, p, name, body) {
        Some((d, text, attrs)) => {
            p.op_name(name)?;
            p.write_str(&text)?;
            if let Some(r) = body {
                match d.shape {
                    Shape::Capture => p.region_body(r, "omp.terminator")?,
                    Shape::Update => p.region_implicit(r, "omp.yield")?,
                    _ => p.region(r, false)?,
                }
            }
            p.attr_dict("", &attrs, &[])?;
            p.loc(&None)
        }
        None => p.generic(op),
    }
}

/// What `print_construct` writes between the name and the region, and the attributes after
fn construct_text<'a, O: crate::Registry<'a>>(v: &View<'a>, op: mlircontext::OpId, p: &Printer<'_, '_, 'a, O>, name: &str, body: Option<RegionId>) -> Option<(Desc, String, Vec<NamedAttr<'a>>)> {
    let d = desc(name)?;
    let mut elide: Vec<&str> = vec!["operandSegmentSizes"];
    let mut clauses = Vec::new();
    for c in d.clauses {
        match c.text(&v, p) {
            Some(t) => clauses.push(t),
            // what the text would leave out of a clause it has not (but a hint of none)
            None if c.props().iter().any(|n| v.has(n) && !(*n == "hint" && v.prop(n).and_then(|h| h.int().ok()) == Some(0))) => return None,
            None => {}
        }
        elide.extend(c.props());
    }
    let (mut head, mut tail) = (String::new(), String::new());
    match d.shape {
        Shape::Read => {
            let (x, tx) = v.seg("x");
            let (vv, tv) = v.seg("v");
            let Attribute::Type(elem) = v.prop("element_type")? else { return None };
            head = format!(" {} = {}", p.value_text(*vv.first()?), p.value_text(*x.first()?));
            tail = format!(" : {}, {}, {elem}", tv[0], tx[0]);
            elide.push("element_type");
        }
        Shape::Write => {
            let (x, tx) = v.seg("x");
            let (e, te) = v.seg("expr");
            head = format!(" {} = {}", p.value_text(*x.first()?), p.value_text(*e.first()?));
            tail = format!(" : {}, {}", tx[0], te[0]);
        }
        Shape::Critical => {
            head = format!(" @{}", str_of(v.prop("sym_name")?)?);
            elide.push("sym_name");
        }
        Shape::Target => {
            head = format!(" kernel_type({})", case_of(v.prop("kernel_type")?, "kernel_type")?);
            elide.push("kernel_type");
        }
        Shape::Update => {
            let (x, tx) = v.seg("x");
            tail = format!(" {} : {}", p.value_text(*x.first()?), tx[0]);
        }
        _ => {}
    }
    let mut bound = String::new();
    if let Some(r) = body {
        let args = p.entry_args(r).unwrap_or_default();
        let mut at = 0;
        for a in d.args {
            // (a clause of no variables MLIR does not print, nor its properties)
            let n = v.seg(a.seg()).0.len();
            bound += &a.text(&v, p, args.get(at..at + n)?)?;
            elide.extend(a.all_props());
            at += n;
        }
        // an update's entry argument is its own (the value read), written with the region
        if at != args.len() && d.shape != Shape::Update {
            return None;
        }
    }
    let attrs = visible(p, op, &elide);
    let mut text = head;
    for c in &clauses {
        text += &format!(" {c}");
    }
    text += &tail;
    if body.is_some() {
        text += &format!(" {bound}");
    }
    Some((d, text, attrs))
}
/// The flags of `map_clauses(..)`, by their bits
pub(super) const MAP_FLAGS: [&str; 19] = [
    "storage", "to", "from", "always", "del", "return_param", "priv", "literal", "implicit", "close", "present", "ompx_hold", "attach", "attach_always", "attach_never", "attach_auto", "ref_ptr", "ref_ptee", "is_device_ptr",
];

/// The words of `map_clauses(..)` as MLIR prints them for the flags `bits`
pub(super) fn map_words(bits: u32) -> Vec<&'static str> {
    let has = |name: &str| MAP_FLAGS.iter().position(|f| *f == name).is_some_and(|i| bits & (1 << i) != 0);
    let mut out = Vec::new();
    for w in ["always", "implicit", "ompx_hold", "close", "present"] {
        if has(w) {
            out.push(w);
        }
    }
    match (has("to"), has("from")) {
        (true, true) => out.push("tofrom"),
        (false, true) => out.push("from"),
        (true, false) => out.push("to"),
        _ => {}
    }
    for (w, f) in [("delete", "del"), ("return_param", "return_param"), ("storage", "storage"), ("private", "priv"), ("literal", "literal"), ("attach", "attach"), ("attach_always", "attach_always"), ("attach_never", "attach_never"), ("attach_auto", "attach_auto"), ("ref_ptr", "ref_ptr"), ("ref_ptee", "ref_ptee"), ("is_device_ptr", "is_device_ptr")] {
        if has(f) {
            out.push(w);
        }
    }
    if bits == 0 {
        out.push("none");
    }
    out
}

