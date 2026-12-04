#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

// ---- from omp_ops.rs ----

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
pub fn templates() -> Vec<Template> {
    macro_rules! ops {
        ($($ty:ident => $parse:ident, $print:ident;)*) => {
            vec![$(by_hand(omp::$ty::template(), $parse::<omp::$ty<'static>>, $print::<omp::$ty<'static>>)),*]
        };
    }
    ops! {
        ParallelOp => parse_construct, print_construct;
        TeamsOp => parse_construct, print_construct;
        SectionsOp => parse_construct, print_construct;
        ScopeOp => parse_construct, print_construct;
        SingleOp => parse_construct, print_construct;
        WsloopOp => parse_construct, print_construct;
        SimdOp => parse_construct, print_construct;
        LoopOp => parse_construct, print_construct;
        DistributeOp => parse_construct, print_construct;
        TaskOp => parse_construct, print_construct;
        TaskgroupOp => parse_construct, print_construct;
        TargetOp => parse_construct, print_construct;
        TaskwaitOp => parse_construct, print_construct;
        AtomicReadOp => parse_construct, print_construct;
        AtomicWriteOp => parse_construct, print_construct;
        AtomicUpdateOp => parse_construct, print_construct;
        AtomicCompareOp => parse_construct, print_construct;
        AtomicCaptureOp => parse_construct, print_construct;
        CriticalDeclareOp => parse_construct, print_construct;
        LoopNestOp => parse_loop_nest, print_loop_nest;
        PrivateClauseOp => parse_private, print_private;
        MapInfoOp => parse_map_info, print_map_info;
        TaskloopContextOp => parse_construct, print_construct;
        TargetDataOp => parse_construct, print_construct;
    }
}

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

#[cfg(any())] // phase 4 2c: gated
/// An attribute as MLIR's text has it
pub(super) fn attr_of<'a>(text: &str) -> Attribute<'a> {
    crate::parse::Parser::<'_, '_, crate::parse::NoOps>::read(text, |q| q.attr()).map(|a| a.owned()).unwrap_or(Attribute::Unit)
}

#[cfg(any())] // phase 4 2c: gated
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

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
/// The op `O` of what `r` read, its operands in the order of its segments
pub(super) fn assemble<'a, O: Op<'static>>(p: &mut Parser<'a, '_, O>, mut r: Read<'a>, dict: Vec<NamedAttr<'a>>, regions: Vec<RegionId>) -> R<Operation<'a>> {
    let name = O::spec().name;
    let names: Vec<&'static str> = O::spec().fields.iter().filter(|f| matches!(f.role, Role::Operand { .. })).map(|f| f.name).collect();
    let (mut operands, mut inputs, mut sizes) = (Vec::new(), Vec::new(), Vec::new());
    for n in &names {
        let (vs, ts) = r.segs.iter_mut().find(|(s, ..)| s == n).map_or((Vec::new(), Vec::new()), |(_, v, t)| (core::mem::take(v), core::mem::take(t)));
        sizes.push(vs.len());
        operands.extend(vs);
        inputs.extend(ts);
    }
    if let Some((s, ..)) = r.segs.iter().find(|(_, v, _)| !v.is_empty()) {
        return p.err(format!("`{name}` has no operands `{s}`"));
    }
    if p.opt().traits(name).is_some_and(|t| t.set.attr_sized_operand_segments) {
        r.props.push(hand::segments(&sizes));
    }
    let (properties, attributes) = split(p, name, r.props, dict);
    let loc = p.opt_loc()?;
    Ok(Operation { name: Str::Borrowed(name), operands, properties, attributes, regions, ty: FunctionType { inputs, results: Vec::new() }, loc, ..Operation::default() })
}

#[cfg(any())] // phase 4 2c: gated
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

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
pub(super) fn parse_construct<'a, O: Op<'static>>(p: &mut Parser<'a, '_, O>) -> R<Operation<'a>> {
    let name = O::spec().name;
    let Some(d) = desc(name) else { return p.err(format!("`{name}` is not an omp construct")) };
    let mut r = Read::default();
    let mut regions = Vec::new();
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
        let body = p.region()?;
        if d.shape == Shape::Capture {
            p.close_region(body, "omp.terminator");
        }
        let args: Vec<_> = core::mem::take(&mut r.args).into_iter().map(|(n, t)| p.new_arg(n, t, None)).collect();
        if !args.is_empty() {
            p.set_entry_args(body, args);
        }
        regions.push(body);
    }
    let dict = p.opt_dict()?;
    assemble::<O>(p, r, dict, regions)
}

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
pub(super) fn print_construct<'a, O: Op<'static>>(op: &Operation<'_>, p: &mut Printer<'_, '_, 'a, O>) -> Option<fmt::Result> {
    let d = desc(&op.name)?;
    let v = View::of::<O>(op)?;
    let mut elide: Vec<&str> = vec!["operandSegmentSizes"];
    let mut clauses = Vec::new();
    for c in d.clauses {
        match c.text(&v, p) {
            Some(t) => clauses.push(t),
            // what the text would leave out of a clause it has not (but a hint of none)
            None if c.props().iter().any(|n| hand::has_prop(op, n) && !(*n == "hint" && v.prop(n).and_then(|h| h.int().ok()) == Some(0))) => return None,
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
    let body = op.regions.first().copied();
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
    let attrs = visible(op, &elide);
    Some((|| {
        p.op_name(&op.name)?;
        p.write_str(&head)?;
        for c in &clauses {
            write!(p, " {c}")?;
        }
        p.write_str(&tail)?;
        if let Some(r) = body {
            write!(p, " {bound}")?;
            match d.shape {
                Shape::Capture => p.region_body(r, "omp.terminator")?,
                Shape::Update => p.region_implicit(r, "omp.yield")?,
                _ => p.region(r, false)?,
            }
        }
        p.attr_dict("", &attrs, &[])?;
        p.loc(&op.loc)
    })())
}

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
/// `omp.loop_nest (%i) : i32 = (%lb) to (%ub) [inclusive] step (%st) [collapse(n)] [tiles(..)] { }`
pub(super) fn parse_loop_nest<'a, O: Op<'static>>(p: &mut Parser<'a, '_, O>) -> R<Operation<'a>> {
    p.expect("(")?;
    let mut names = Vec::new();
    while !p.eat(")") {
        names.push(String::from(p.sigil('%')?));
        p.eat(",");
    }
    p.expect(":")?;
    let ty = p.ty()?;
    p.expect("=")?;
    p.expect("(")?;
    let lbs = p.list(")", |p| p.value())?;
    p.expect_lit("to")?;
    p.expect("(")?;
    let ubs = p.list(")", |p| p.value())?;
    let mut props = Vec::new();
    if p.eat_kw("inclusive") {
        props.push(NamedAttr { name: Str::Borrowed("loop_inclusive"), value: None });
    }
    p.expect_lit("step")?;
    p.expect("(")?;
    let steps = p.list(")", |p| p.value())?;
    if p.eat_kw("collapse") {
        p.expect("(")?;
        let n: i64 = p.number()?;
        p.expect(")")?;
        if n > 1 {
            props.push(named("collapse_num_loops", Attribute::i64(n)));
        }
    }
    if p.eat_kw("tiles") {
        p.expect("(")?;
        let mut tiles = Vec::new();
        while !p.eat(")") {
            let n: i64 = p.number()?;
            tiles.push(format!("{n}"));
            p.eat(",");
        }
        props.push(named("tile_sizes", attr_of(&format!("array<i64: {}>", tiles.join(", ")))));
    }
    let body = p.region()?;
    let args = names.into_iter().map(|n| p.new_arg(n, ty.clone(), None)).collect();
    p.set_entry_args(body, args);
    let dict = p.opt_dict()?;
    let operands: Vec<ValueId> = lbs.into_iter().chain(ubs).chain(steps).collect();
    let inputs = operands.iter().map(|_| ty.clone()).collect();
    let name = O::spec().name;
    let (properties, attributes) = split(p, name, props, dict);
    let loc = p.opt_loc()?;
    Ok(Operation { name: Str::Borrowed(name), operands, properties, attributes, regions: vec![body], ty: FunctionType { inputs, results: Vec::new() }, loc, ..Operation::default() })
}

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
pub(super) fn print_loop_nest<'a, O: Op<'static>>(op: &Operation<'_>, p: &mut Printer<'_, '_, 'a, O>) -> Option<fmt::Result> {
    let [body] = op.regions.as_slice() else { return None };
    let args = p.entry_args(*body)?;
    let n = args.len();
    if n == 0 || op.operands.len() != 3 * n {
        return None;
    }
    let (lbs, rest) = op.operands.split_at(n);
    let (ubs, steps) = rest.split_at(n);
    let collapse = v_int(op, "collapse_num_loops").filter(|c| *c > 1);
    let tiles = prop(op, "tile_sizes").and_then(Attribute::dense_values);
    let attrs = visible(op, &["loop_inclusive", "collapse_num_loops", "tile_sizes"]);
    let inclusive = hand::has_prop(op, "loop_inclusive");
    Some((|| {
        p.op_name(&op.name)?;
        p.write_str(" (")?;
        for (i, a) in args.iter().enumerate() {
            p.write_str(if i > 0 { ", " } else { "" })?;
            p.value(a.value)?;
        }
        write!(p, ") : {} = (", args[0].ty)?;
        p.values(lbs, ", ")?;
        p.write_str(") to (")?;
        p.values(ubs, ", ")?;
        p.write_str(") ")?;
        if inclusive {
            p.write_str("inclusive ")?;
        }
        p.write_str("step (")?;
        p.values(steps, ", ")?;
        p.write_str(") ")?;
        if let Some(c) = collapse {
            write!(p, "collapse({c}) ")?;
        }
        if let Some(t) = &tiles {
            write!(p, "tiles({}) ", t.iter().map(|x| format!("{x}")).collect::<Vec<_>>().join(", "))?;
        }
        p.region(*body, false)?;
        p.attr_dict("", &attrs, &[])?;
        p.loc(&op.loc)
    })())
}

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
pub(super) fn v_int(op: &Operation<'_>, name: &str) -> Option<i64> {
    i64::try_from(prop(op, name)?.int().ok()?).ok()
}

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
/// `omp.private {type = private} @sym : t [init { }] [copy { }] [dealloc { }]`
pub(super) fn parse_private<'a, O: Op<'static>>(p: &mut Parser<'a, '_, O>) -> R<Operation<'a>> {
    p.expect("{")?;
    p.expect_lit("type")?;
    p.expect("=")?;
    let kind = p.ident()?;
    p.expect("}")?;
    let sym = p.sym_name()?;
    p.expect(":")?;
    let ty = p.ty()?;
    let mut regions = Vec::new();
    for kw in ["init", "copy", "dealloc"] {
        regions.push(if p.eat_kw(kw) { p.region()? } else { p.empty_region() });
    }
    let dict = p.opt_dict()?;
    let props = vec![
        named("data_sharing_type", attr_of(&format!("#omp<data_sharing_type{{type = {kind}}}>"))),
        named("sym_name", Attribute::str(&sym)),
        named("type", Attribute::Type(ty)),
    ];
    let name = O::spec().name;
    let (properties, attributes) = split(p, name, props, dict);
    let loc = p.opt_loc()?;
    Ok(Operation { name: Str::Borrowed(name), properties, attributes, regions, loc, ..Operation::default() })
}

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
pub(super) fn print_private<'a, O: Op<'static>>(op: &Operation<'_>, p: &mut Printer<'_, '_, 'a, O>) -> Option<fmt::Result> {
    let Attribute::Extended { ext, .. } = prop(op, "data_sharing_type")? else { return None };
    let kind = ext.body.as_deref()?.strip_prefix("<data_sharing_type{type = ")?.strip_suffix("}>")?;
    let sym = str_of(prop(op, "sym_name")?)?;
    let Attribute::Type(ty) = prop(op, "type")? else { return None };
    if op.regions.len() != 3 || !op.operands.is_empty() {
        return None;
    }
    let attrs = visible(op, &["data_sharing_type", "sym_name", "type"]);
    Some((|| {
        p.op_name(&op.name)?;
        write!(p, " {{type = {kind}}} ")?;
        p.sym_name(sym)?;
        write!(p, " : {ty}")?;
        for (kw, r) in ["init", "copy", "dealloc"].iter().zip(&op.regions) {
            if !p.region_empty(*r) {
                write!(p, " {kw} ")?;
                p.region(*r, true)?;
            }
        }
        p.attr_dict("", &attrs, &[])?;
        p.loc(&op.loc)
    })())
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

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
/// `%x = omp.map.info var_ptr(%p : t, e) map_clauses(to) capture(ByRef) [var_ptr_ptr(..)]
/// [mapper(@m)] [members(%a : [0] : t)] [bounds(%b)] -> t {..}`
pub(super) fn parse_map_info<'a, O: Op<'static>>(p: &mut Parser<'a, '_, O>) -> R<Operation<'a>> {
    let mut r = Read::default();
    p.expect_lit("var_ptr")?;
    p.expect("(")?;
    let (v, t) = typed(p)?;
    r.push("var_ptr", v, t);
    p.expect(",")?;
    let e = p.ty()?;
    r.prop("var_ptr_type", Attribute::Type(e));
    p.expect(")")?;
    p.expect_lit("map_clauses")?;
    p.expect("(")?;
    let mut bits = 0u32;
    each(p, |p| {
        let w = p.ident()?;
        let set = |f: &str| MAP_FLAGS.iter().position(|x| *x == f).map_or(0, |i| 1u32 << i);
        bits |= match w {
            "tofrom" => set("to") | set("from"),
            "delete" => set("del"),
            "private" => set("priv"),
            w => set(w),
        };
        Ok(())
    })?;
    let flags: Vec<&str> = MAP_FLAGS.iter().enumerate().filter(|(i, _)| bits & (1 << i) != 0).map(|(_, f)| *f).collect();
    r.prop("map_type", attr_of(&format!("#omp<clause_map_flags {}>", if flags.is_empty() { String::from("none") } else { flags.join("|") })));
    p.expect_lit("capture")?;
    p.expect("(")?;
    let c = p.ident()?;
    r.prop("map_capture_type", omp_enum("variable_capture_kind", c, true));
    p.expect(")")?;
    loop {
        if p.eat_kw("var_ptr_ptr") {
            p.expect("(")?;
            let (v, t) = typed(p)?;
            r.push("var_ptr_ptr", v, t);
            p.expect(",")?;
            let e = p.ty()?;
            r.prop("var_ptr_ptr_type", Attribute::Type(e));
            p.expect(")")?;
        } else if p.eat_kw("mapper") {
            p.expect("(")?;
            let m = p.attr()?;
            r.prop("mapper_id", m);
            p.expect(")")?;
        } else if p.eat_kw("members") {
            p.expect("(")?;
            let vs = hand::values(p)?;
            p.expect(":")?;
            let mut idx = Vec::new();
            loop {
                p.expect("[")?;
                let mut one = Vec::new();
                while !p.eat("]") {
                    let n: i64 = p.number()?;
                    one.push(format!("{n}"));
                    p.eat(",");
                }
                idx.push(format!("[{}]", one.join(", ")));
                if !p.eat(",") {
                    break;
                }
            }
            r.prop("members_index", attr_of(&format!("[{}]", idx.join(", "))));
            p.expect(":")?;
            let ts = hand::types(p)?;
            for (v, t) in vs.into_iter().zip(ts) {
                r.push("members", v, t);
            }
            p.expect(")")?;
        } else if p.eat_kw("bounds") {
            p.expect("(")?;
            let vs = hand::values(p)?;
            p.expect(")")?;
            let bt = crate::parse::Parser::<'_, '_, crate::parse::NoOps>::read("!omp.map_bounds_ty", |q| q.ty()).map(|t| t.owned())?;
            for v in vs {
                r.push("bounds", v, bt.clone());
            }
        } else {
            break;
        }
    }
    p.expect("->")?;
    let result = p.ty()?;
    let dict = p.opt_dict()?;
    let mut op = assemble::<O>(p, r, dict, Vec::new())?;
    op.ty.results = vec![result];
    Ok(op)
}

#[cfg(any())] // phase 4 2c: gated, still on the old Operation; to move onto the SSA
pub(super) fn print_map_info<'a, O: Op<'static>>(op: &Operation<'_>, p: &mut Printer<'_, '_, 'a, O>) -> Option<fmt::Result> {
    let v = View::of::<O>(op)?;
    let [result] = op.ty.results.as_slice() else { return None };
    let (vp, vpt) = v.seg("var_ptr");
    let Attribute::Type(e) = v.prop("var_ptr_type")? else { return None };
    let Attribute::Extended { ext, .. } = v.prop("map_type")? else { return None };
    let flags = ext.body.as_deref()?.strip_prefix("<clause_map_flags ")?.strip_suffix('>')?;
    let bits = flags.split('|').map(|f| MAP_FLAGS.iter().position(|x| *x == f).map(|i| 1u32 << i).or((f == "none").then_some(0))).sum::<Option<u32>>()?;
    let capture = case_of(v.prop("map_capture_type")?, "variable_capture_kind")?;
    let t = |x: ValueId| p.value_text(x);
    let mut s = format!(" var_ptr({} : {}, {e}) map_clauses({}) capture({capture})", t(*vp.first()?), vpt[0], map_words(bits).join(", "));
    let (vpp, vppt) = v.seg("var_ptr_ptr");
    if let Some(x) = vpp.first() {
        let Attribute::Type(e2) = v.prop("var_ptr_ptr_type")? else { return None };
        s += &format!(" var_ptr_ptr({} : {}, {e2})", t(*x), vppt[0]);
    }
    if let Some(m) = v.prop("mapper_id") {
        s += &format!(" mapper({m})");
    }
    let (ms, mts) = v.seg("members");
    if !ms.is_empty() {
        let Attribute::Array(idx) = v.prop("members_index")? else { return None };
        let idx: Vec<String> = idx
            .iter()
            .map(|a| match a {
                Attribute::Array(xs) => xs.iter().map(|x| x.int().ok().map(|n| format!("{n}"))).collect::<Option<Vec<_>>>().map(|xs| format!("[{}]", xs.join(", "))),
                _ => None,
            })
            .collect::<Option<_>>()?;
        s += &format!(" members({} : {} : {})", ms.iter().map(|x| t(*x)).collect::<Vec<_>>().join(", "), idx.join(", "), Sep(mts, ", "));
    }
    let (bs, _) = v.seg("bounds");
    if !bs.is_empty() {
        s += &format!(" bounds({})", bs.iter().map(|x| t(*x)).collect::<Vec<_>>().join(", "));
    }
    let mut elide = vec!["operandSegmentSizes", "var_ptr_type", "map_type", "map_capture_type", "var_ptr_ptr_type", "mapper_id", "members_index"];
    if matches!(v.prop("partial_map"), Some(Attribute::Bool(false))) {
        elide.push("partial_map");
    }
    let attrs = visible(op, &elide);
    Some((|| {
        p.op_name(&op.name)?;
        p.write_str(&s)?;
        write!(p, " -> {result}")?;
        p.attr_dict("", &attrs, &[])?;
        p.loc(&op.loc)
    })())
}
