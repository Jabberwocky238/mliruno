#![allow(non_camel_case_types, unused_imports, clippy::all, rustdoc::all)]
use super::*;

/// A clause of the op's `oilist`
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Cl {
    Affinity,
    Allocate,
    Aligned,
    Copyprivate,
    Depend,
    Detach,
    Device,
    DistSchedule,
    DynGroupprivate,
    Final,
    Grainsize,
    Hint,
    If,
    IsDevicePtr,
    Linear,
    MapEntries,
    MapIterated,
    MemoryOrder,
    Mergeable,
    Nogroup,
    Nontemporal,
    Nowait,
    NumTasks,
    NumTeams,
    NumThreads,
    Order,
    Ordered,
    Priority,
    ProcBind,
    Bind,
    Safelen,
    Schedule,
    Simdlen,
    ThreadLimit,
    Untied,
}

/// A clause binding entry block arguments, in the order MLIR reads and prints them
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Rg {
    HasDeviceAddr,
    HostEval,
    InReduction,
    Map,
    Private,
    Reduction,
    TaskReduction,
    UseDeviceAddr,
    UseDevicePtr,
}

/// Where the operands of the op come in its text, around its clauses
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Shape {
    /// `omp.parallel <clauses> <block args> { }`
    Region,
    /// `omp.taskwait <clauses>`
    Bare,
    /// `omp.atomic.read %v = %x <clauses> : tv, tx, elem`
    Read,
    /// `omp.atomic.write %x = %e <clauses> : tx, te`
    Write,
    /// `omp.atomic.update <clauses> %x : t { }`
    Update,
    /// `omp.atomic.capture <clauses> { }`, its `omp.terminator` left out
    Capture,
    /// `omp.target kernel_type(generic) <clauses> <block args> { }`
    Target,
    /// `omp.critical.declare @name <clauses>`
    Critical,
}

pub(super) struct Desc {
    pub(super) shape: Shape,
    pub(super) clauses: &'static [Cl],
    pub(super) args: &'static [Rg],
}

/// What the text of an op reads into
#[derive(Default)]
pub(super) struct Read<'a> {
    pub(super) segs: Vec<(&'static str, Vec<ValueId>, Vec<Type<'a>>)>,
    pub(super) props: Vec<NamedAttr<'a>>,
    pub(super) args: Vec<(String, Type<'a>)>,
}

impl<'a> Read<'a> {
    pub(super) fn push(&mut self, seg: &'static str, v: ValueId, t: Type<'a>) {
        match self.segs.iter_mut().find(|(n, ..)| *n == seg) {
            Some((_, vs, ts)) => {
                vs.push(v);
                ts.push(t);
            }
            None => self.segs.push((seg, vec![v], vec![t])),
        }
    }

    pub(super) fn prop(&mut self, name: &str, value: Attribute<'a>) {
        self.props.retain(|a| a.name != name);
        self.props.push(named(name, value));
    }

    /// The operands of the group `seg` and their types (none where it read none)
    pub(super) fn take(&mut self, seg: &str) -> (Vec<ValueId>, Vec<Type<'a>>) {
        self.segs.iter_mut().find(|(n, ..)| *n == seg).map_or((Vec::new(), Vec::new()), |(_, v, t)| (core::mem::take(v), core::mem::take(t)))
    }

    /// The one operand of the group `seg` and its type
    pub(super) fn one(&mut self, seg: &str) -> Option<(ValueId, Type<'a>)> {
        let (vs, ts) = self.take(seg);
        vs.into_iter().zip(ts).next()
    }

    /// A group it read that the op has not (none left once its op took its own)
    pub(super) fn left(&self) -> Option<&'static str> {
        self.segs.iter().find(|(_, v, _)| !v.is_empty()).map(|(n, ..)| *n)
    }

    pub(super) fn unit(&mut self, name: &str) {
        self.props.retain(|a| a.name != name);
        self.props.push(NamedAttr { name: Str::Owned(name.into()), value: None });
    }
}

impl Cl {
    /// The segment of `grainsize`, `num_tasks` and the enum of its modifier
    pub(super) fn granularity(self) -> (&'static str, &'static str) {
        if self == Cl::Grainsize { ("grainsize", "grainsizetype") } else { ("num_tasks", "numtaskstype") }
    }

    pub(super) fn keyword(self) -> &'static str {
        match self {
            Cl::Affinity => "affinity",
            Cl::Allocate => "allocate",
            Cl::Aligned => "aligned",
            Cl::Copyprivate => "copyprivate",
            Cl::Depend => "depend",
            Cl::Detach => "detach",
            Cl::Device => "device",
            Cl::DistSchedule => "dist_schedule_static",
            Cl::DynGroupprivate => "dyn_groupprivate",
            Cl::Final => "final",
            Cl::Grainsize => "grainsize",
            Cl::Hint => "hint",
            Cl::If => "if",
            Cl::IsDevicePtr => "is_device_ptr",
            Cl::Linear => "linear",
            Cl::MapEntries => "map_entries",
            Cl::MapIterated => "map_iterated",
            Cl::MemoryOrder => "memory_order",
            Cl::Mergeable => "mergeable",
            Cl::Nogroup => "nogroup",
            Cl::Nontemporal => "nontemporal",
            Cl::Nowait => "nowait",
            Cl::NumTasks => "num_tasks",
            Cl::NumTeams => "num_teams",
            Cl::NumThreads => "num_threads",
            Cl::Order => "order",
            Cl::Ordered => "ordered",
            Cl::Priority => "priority",
            Cl::ProcBind => "proc_bind",
            Cl::Bind => "bind",
            Cl::Safelen => "safelen",
            Cl::Schedule => "schedule",
            Cl::Simdlen => "simdlen",
            Cl::ThreadLimit => "thread_limit",
            Cl::Untied => "untied",
        }
    }

    /// The properties the clause writes, left out of the attribute dictionary
    pub(super) fn props(self) -> &'static [&'static str] {
        match self {
            Cl::Aligned => &["alignments"],
            Cl::Copyprivate => &["copyprivate_syms"],
            Cl::Depend => &["depend_kinds", "depend_iterated_kinds"],
            Cl::DistSchedule => &["dist_schedule_static"],
            Cl::Hint => &["hint"],
            Cl::Linear => &["linear_modifiers"],
            Cl::MemoryOrder => &["memory_order"],
            Cl::Grainsize => &["grainsize_mod"],
            Cl::Mergeable => &["mergeable"],
            Cl::Nogroup => &["nogroup"],
            Cl::NumTasks => &["num_tasks_mod"],
            Cl::Nowait => &["nowait"],
            Cl::Order => &["order", "order_mod"],
            Cl::Ordered => &["ordered"],
            Cl::ProcBind => &["proc_bind_kind"],
            Cl::Bind => &["bind_kind"],
            Cl::DynGroupprivate => &["dyn_groupprivate_access_group", "dyn_groupprivate_fallback"],
            Cl::Safelen => &["safelen"],
            Cl::Schedule => &["schedule_kind", "schedule_mod", "schedule_simd"],
            Cl::Simdlen => &["simdlen"],
            Cl::Untied => &["untied"],
            _ => &[],
        }
    }

    /// Reads the clause after its keyword; `dist_schedule_static` also reads
    /// `dist_schedule_chunk_size(..)`
    pub(super) fn parse<'a, O: crate::Registry<'a>>(self, p: &mut Parser<'a, '_, O>, r: &mut Read<'a>) -> R<()> {
        let unit = matches!(self, Cl::Mergeable | Cl::Nogroup | Cl::Nowait | Cl::Untied | Cl::DistSchedule);
        if !unit {
            p.expect("(")?;
        }
        match self {
            Cl::Affinity => each(p, |p| {
                let (v, t) = typed(p)?;
                r.push(if iterated(&t) { "iterated" } else { "affinity_vars" }, v, t);
                Ok(())
            })?,
            Cl::Allocate => each(p, |p| {
                let (a, at) = typed(p)?;
                p.expect("->")?;
                let (v, vt) = typed(p)?;
                r.push("allocator_vars", a, at);
                r.push("allocate_vars", v, vt);
                Ok(())
            })?,
            Cl::Aligned => {
                let mut aligns = Vec::new();
                each(p, |p| {
                    let (v, t) = typed(p)?;
                    p.expect("->")?;
                    // (an integer without a type an i64, as MLIR reads it)
                    aligns.push(match p.attr()? {
                        Attribute::Int { lit, ty: None } => Attribute::Int { lit, ty: Some(Type::int(64)) },
                        a => a,
                    });
                    r.push("aligned_vars", v, t);
                    Ok(())
                })?;
                r.prop("alignments", Attribute::Array(aligns));
            }
            Cl::Copyprivate => {
                let mut syms = Vec::new();
                each(p, |p| {
                    let v = p.value()?;
                    p.expect("->")?;
                    syms.push(p.attr()?);
                    p.expect(":")?;
                    let t = p.ty()?;
                    r.push("copyprivate_vars", v, t);
                    Ok(())
                })?;
                r.prop("copyprivate_syms", Attribute::Array(syms));
            }
            Cl::Depend => {
                let (mut kinds, mut iter_kinds) = (Vec::new(), Vec::new());
                each(p, |p| {
                    let kind = p.ident()?;
                    p.expect("->")?;
                    let (v, t) = typed(p)?;
                    let k = omp_enum("clause_task_depend", kind, true);
                    if iterated(&t) {
                        iter_kinds.push(k);
                        r.push("depend_iterated", v, t);
                    } else {
                        kinds.push(k);
                        r.push("depend_vars", v, t);
                    }
                    Ok(())
                })?;
                r.prop("depend_kinds", Attribute::Array(kinds));
                r.prop("depend_iterated_kinds", Attribute::Array(iter_kinds));
            }
            Cl::Detach | Cl::Device | Cl::Priority => {
                let seg = match self {
                    Cl::Detach => "event_handle",
                    Cl::Device => "device",
                    _ => "priority",
                };
                let (v, t) = typed(p)?;
                r.push(seg, v, t);
                p.expect(")")?;
            }
            Cl::DistSchedule => {
                r.unit("dist_schedule_static");
                if p.eat_kw("dist_schedule_chunk_size") {
                    p.expect("(")?;
                    let (v, t) = typed(p)?;
                    r.push("dist_schedule_chunk_size", v, t);
                    p.expect(")")?;
                }
            }
            Cl::Final | Cl::If => {
                let v = p.value()?;
                r.push(if self == Cl::Final { "final" } else { "if_expr" }, v, Type::I1);
                p.expect(")")?;
            }
            Cl::Hint => {
                let mut hint = 0i64;
                if !p.eat_kw("none") {
                    each(p, |p| {
                        hint |= match p.ident()? {
                            "uncontended" => 1,
                            "contended" => 2,
                            "nonspeculative" => 4,
                            "speculative" => 8,
                            h => return p.err(format!("{h} is not a valid hint")),
                        };
                        Ok(())
                    })?;
                } else {
                    p.expect(")")?;
                }
                r.prop("hint", Attribute::i64(hint));
            }
            Cl::IsDevicePtr | Cl::MapEntries | Cl::MapIterated | Cl::Nontemporal | Cl::NumThreads | Cl::ThreadLimit => {
                let seg = match self {
                    Cl::IsDevicePtr => "is_device_ptr_vars",
                    Cl::MapEntries => "map_vars",
                    Cl::MapIterated => "map_iterated",
                    Cl::Nontemporal => "nontemporal_vars",
                    Cl::NumThreads => "num_threads_vars",
                    _ => "thread_limit_vars",
                };
                let vs = crate::op::values(p)?;
                p.expect(":")?;
                let ts = crate::op::types(p)?;
                if vs.len() != ts.len() {
                    return p.err("as many types as values");
                }
                for (v, t) in vs.into_iter().zip(ts) {
                    r.push(seg, v, t);
                }
                p.expect(")")?;
            }
            Cl::Linear => {
                let mut mods = Vec::new();
                each(p, |p| {
                    let m = ["val", "ref", "uval"].into_iter().find(|m| p.eat_kw(m));
                    if m.is_some() {
                        p.expect("(")?;
                    }
                    let (v, t) = typed(p)?;
                    p.expect("=")?;
                    let (s, st) = typed(p)?;
                    if m.is_some() {
                        p.expect(")")?;
                    }
                    r.push("linear_vars", v, t);
                    r.push("linear_step_vars", s, st);
                    mods.push(m.map_or(Attribute::Unit, |m| omp_enum("linear_modifier", m, true)));
                    Ok(())
                })?;
                r.prop("linear_modifiers", Attribute::Array(mods));
            }
            Cl::MemoryOrder => {
                let case = p.ident()?;
                r.prop("memory_order", omp_enum("memoryorderkind", case, false));
                p.expect(")")?;
            }
            Cl::Mergeable | Cl::Nogroup | Cl::Nowait | Cl::Untied => r.unit(self.keyword()),
            // `[strict,] %v: t`
            Cl::Grainsize | Cl::NumTasks => {
                let (seg, kind) = self.granularity();
                if !p.at(b'%') {
                    let m = p.ident()?;
                    r.prop(&format!("{seg}_mod"), omp_enum(kind, m, false));
                    p.expect(",")?;
                }
                let (v, t) = typed(p)?;
                r.push(seg, v, t);
                p.expect(")")?;
            }
            Cl::NumTeams => {
                if p.at(b'%') {
                    let (v, t) = typed(p)?;
                    r.push("num_teams_lower", v, t);
                }
                p.expect_lit("to")?;
                let vs = crate::op::values(p)?;
                p.expect(":")?;
                let ts = crate::op::types(p)?;
                for (v, t) in vs.into_iter().zip(ts) {
                    r.push("num_teams_upper_vars", v, t);
                }
                p.expect(")")?;
            }
            Cl::Order => {
                let first = p.ident()?;
                let kind = if p.eat(":") {
                    r.prop("order_mod", omp_enum("order_mod", first, false));
                    p.ident()?
                } else {
                    first
                };
                r.prop("order", omp_enum("orderkind", kind, false));
                p.expect(")")?;
            }
            Cl::Ordered | Cl::Safelen | Cl::Simdlen => {
                let n: i64 = p.number()?;
                r.prop(self.keyword(), Attribute::i64(n));
                p.expect(")")?;
            }
            Cl::ProcBind => {
                let case = p.ident()?;
                r.prop("proc_bind_kind", omp_enum("procbindkind", case, false));
                p.expect(")")?;
            }
            Cl::Bind => {
                let case = p.ident()?;
                r.prop("bind_kind", omp_enum("bindkind", case, false));
                p.expect(")")?;
            }
            // `cgroup, fallback(null), %size : t` (`parseDynGroupprivateClause`), any of them
            Cl::DynGroupprivate => {
                loop {
                    if p.eat_kw("cgroup") {
                        r.prop("dyn_groupprivate_access_group", omp_enum("access_group_modifier", "cgroup", true));
                    } else if p.eat_kw("fallback") {
                        p.expect("(")?;
                        let case = p.ident()?;
                        if !matches!(case, "abort" | "null" | "default_mem") {
                            return p.err(format!("invalid fallback modifier '{case}'"));
                        }
                        r.prop("dyn_groupprivate_fallback", omp_enum("fallback_modifier", case, true));
                        p.expect(")")?;
                    } else {
                        let (v, t) = typed(p)?;
                        r.push("dyn_groupprivate_size", v, t);
                    }
                    if !p.eat(",") {
                        break;
                    }
                }
                p.expect(")")?;
            }
            Cl::Schedule => {
                let kind = p.ident()?;
                r.prop("schedule_kind", omp_enum("schedulekind", kind, false));
                if matches!(kind, "static" | "dynamic" | "guided") && p.eat("=") {
                    let (v, t) = typed(p)?;
                    r.push("schedule_chunk", v, t);
                }
                let mut mods = Vec::new();
                while p.eat(",") {
                    mods.push(p.ident()?);
                }
                if mods == ["simd"] {
                    mods.insert(0, "none");
                }
                if let Some(m) = mods.first() {
                    r.prop("schedule_mod", omp_enum("sched_mod", m, false));
                }
                if mods.len() > 1 {
                    r.unit("schedule_simd");
                }
                p.expect(")")?;
            }
        }
        Ok(())
    }

    /// The clause as the op `v` has it, its keyword with it; `None` where the op has none
    pub(super) fn text<'a, O: crate::Registry<'a>>(self, v: &View<'a>, p: &Printer<'_, '_, 'a, O>) -> Option<String> {
        let t = |x: ValueId| p.value_text(x);
        let pairs = |vs: &[ValueId], ts: &[Type<'_>]| -> String {
            format!("{} : {}", vs.iter().map(|x| t(*x)).collect::<Vec<_>>().join(", "), Sep(ts, ", "))
        };
        let body = match self {
            Cl::Affinity => {
                let (iv, it) = v.seg("iterated");
                let (av, at) = v.seg("affinity_vars");
                if iv.is_empty() && av.is_empty() {
                    return None;
                }
                iv.iter().zip(it).chain(av.iter().zip(at)).map(|(x, ty)| format!("{} : {ty}", t(*x))).collect::<Vec<_>>().join(", ")
            }
            Cl::Allocate => {
                let (vs, vts) = v.seg("allocate_vars");
                let (avs, ats) = v.seg("allocator_vars");
                // (MLIR's oilist writes a clause any of whose groups is there: `allocate()` of
                // allocators alone)
                if vs.is_empty() {
                    return (!avs.is_empty()).then(|| String::from("allocate()"));
                }
                (0..vs.len()).map(|i| format!("{} : {} -> {} : {}", t(avs[i]), ats[i], t(vs[i]), vts[i])).collect::<Vec<_>>().join(", ")
            }
            Cl::Aligned => {
                let (vs, ts) = v.seg("aligned_vars");
                let Some(Attribute::Array(al)) = v.prop("alignments") else { return None };
                if vs.is_empty() {
                    return None;
                }
                // (an integer without a type is an i64, printed with it)
                let align = |a: &Attribute<'_>| match a {
                    Attribute::Int { lit, ty: None } => format!("{lit} : i64"),
                    a => a.to_string(),
                };
                (0..vs.len()).map(|i| format!("{} : {} -> {}", t(vs[i]), ts[i], al.get(i).map_or(String::new(), align))).collect::<Vec<_>>().join(", ")
            }
            Cl::Copyprivate => {
                let (vs, ts) = v.seg("copyprivate_vars");
                let Some(Attribute::Array(syms)) = v.prop("copyprivate_syms") else { return None };
                (0..vs.len()).map(|i| format!("{} -> {} : {}", t(vs[i]), syms.get(i).map_or(String::new(), ToString::to_string), ts[i])).collect::<Vec<_>>().join(", ")
            }
            Cl::Depend => {
                let mut out = Vec::new();
                for (seg, kinds) in [("depend_vars", "depend_kinds"), ("depend_iterated", "depend_iterated_kinds")] {
                    let (vs, ts) = v.seg(seg);
                    let ks = match v.prop(kinds) {
                        Some(Attribute::Array(k)) => k.as_slice(),
                        _ => &[],
                    };
                    for i in 0..vs.len() {
                        out.push(format!("{} -> {} : {}", case_of(ks.get(i)?, "clause_task_depend")?, t(vs[i]), ts[i]));
                    }
                }
                if out.is_empty() {
                    // `depend()` of kinds alone
                    let given = ["depend_kinds", "depend_iterated_kinds"].iter().any(|k| v.prop(k).is_some());
                    return given.then(|| String::from("depend()"));
                }
                out.join(", ")
            }
            Cl::Detach | Cl::Device | Cl::Priority => {
                let seg = match self {
                    Cl::Detach => "event_handle",
                    Cl::Device => "device",
                    _ => "priority",
                };
                let (vs, ts) = v.seg(seg);
                format!("{} : {}", t(*vs.first()?), ts[0])
            }
            Cl::DistSchedule => {
                v.unit("dist_schedule_static").then_some(())?;
                let (vs, ts) = v.seg("dist_schedule_chunk_size");
                return Some(match vs.first() {
                    Some(c) => format!("dist_schedule_static dist_schedule_chunk_size({} : {})", t(*c), ts[0]),
                    None => String::from("dist_schedule_static"),
                });
            }
            Cl::Final | Cl::If => t(*v.seg(if self == Cl::Final { "final" } else { "if_expr" }).0.first()?),
            Cl::Hint => {
                let hint = v.prop("hint")?.int().ok()?;
                if hint == 0 {
                    return None;
                }
                ["uncontended", "contended", "nonspeculative", "speculative"].iter().enumerate().filter(|(i, _)| hint & (1 << i) != 0).map(|(_, h)| *h).collect::<Vec<_>>().join(", ")
            }
            Cl::IsDevicePtr | Cl::MapEntries | Cl::MapIterated | Cl::Nontemporal | Cl::NumThreads | Cl::ThreadLimit => {
                let seg = match self {
                    Cl::IsDevicePtr => "is_device_ptr_vars",
                    Cl::MapEntries => "map_vars",
                    Cl::MapIterated => "map_iterated",
                    Cl::Nontemporal => "nontemporal_vars",
                    Cl::NumThreads => "num_threads_vars",
                    _ => "thread_limit_vars",
                };
                let (vs, ts) = v.seg(seg);
                if vs.is_empty() {
                    return None;
                }
                pairs(vs, ts)
            }
            Cl::Linear => {
                let (vs, ts) = v.seg("linear_vars");
                let (ss, sts) = v.seg("linear_step_vars");
                if vs.is_empty() {
                    return None;
                }
                let mods = match v.prop("linear_modifiers") {
                    Some(Attribute::Array(m)) => m.as_slice(),
                    _ => &[],
                };
                (0..vs.len())
                    .map(|i| {
                        let inner = format!("{} : {} = {} : {}", t(vs[i]), ts[i], t(ss[i]), sts[i]);
                        match mods.get(i).and_then(|m| case_of(m, "linear_modifier")) {
                            Some(m) => format!("{m}({inner})"),
                            None => inner,
                        }
                    })
                    .collect::<Vec<_>>()
                    .join(", ")
            }
            Cl::MemoryOrder => String::from(case_of(v.prop("memory_order")?, "memoryorderkind")?),
            Cl::Mergeable | Cl::Nogroup | Cl::Nowait | Cl::Untied => return v.unit(self.keyword()).then(|| String::from(self.keyword())),
            Cl::Grainsize | Cl::NumTasks => {
                let (seg, kind) = self.granularity();
                let (vs, ts) = v.seg(seg);
                let x = format!("{}: {}", t(*vs.first()?), ts[0]);
                match v.prop(&format!("{seg}_mod")) {
                    Some(m) => format!("{}, {x}", case_of(m, kind)?),
                    None => x,
                }
            }
            Cl::NumTeams => {
                let (lo, lts) = v.seg("num_teams_lower");
                let (up, uts) = v.seg("num_teams_upper_vars");
                if lo.is_empty() && up.is_empty() {
                    return None;
                }
                // `( to ..` without a lower bound: MLIR's printer spaces `to` after its optional group
                let lower = lo.first().map_or(String::from(" "), |l| format!("{} : {} ", t(*l), lts[0]));
                format!("{lower}to {}", pairs(up, uts))
            }
            Cl::Order => {
                let kind = v.prop("order").and_then(|o| case_of(o, "orderkind"));
                let m = v.prop("order_mod").and_then(|o| case_of(o, "order_mod"));
                if kind.is_none() && m.is_none() {
                    return None;
                }
                format!("{}{}", m.map_or(String::new(), |m| format!("{m}:")), kind.unwrap_or(""))
            }
            Cl::Ordered | Cl::Safelen | Cl::Simdlen => format!("{}", v.prop(self.keyword())?.int().ok()?),
            Cl::ProcBind => String::from(case_of(v.prop("proc_bind_kind")?, "procbindkind")?),
            Cl::Bind => String::from(case_of(v.prop("bind_kind")?, "bindkind")?),
            Cl::DynGroupprivate => {
                let mut out = Vec::new();
                if let Some(a) = v.prop("dyn_groupprivate_access_group") {
                    out.push(String::from(case_of(a, "access_group_modifier")?));
                }
                if let Some(a) = v.prop("dyn_groupprivate_fallback") {
                    out.push(format!("fallback({})", case_of(a, "fallback_modifier")?));
                }
                let (vs, ts) = v.seg("dyn_groupprivate_size");
                if let Some(x) = vs.first() {
                    out.push(format!("{} : {}", t(*x), ts[0]));
                }
                if out.is_empty() {
                    return None;
                }
                out.join(", ")
            }
            Cl::Schedule => {
                let mut s = String::from(case_of(v.prop("schedule_kind")?, "schedulekind")?);
                let (cs, cts) = v.seg("schedule_chunk");
                if let Some(c) = cs.first() {
                    s += &format!(" = {} : {}", t(*c), cts[0]);
                }
                if let Some(m) = v.prop("schedule_mod").and_then(|m| case_of(m, "sched_mod")) {
                    s += &format!(", {m}");
                }
                if v.unit("schedule_simd") {
                    s += ", simd";
                }
                s
            }
        };
        Some(format!("{}({body})", self.keyword()))
    }
}

impl Rg {
    pub(super) fn keyword(self) -> &'static str {
        match self {
            Rg::HasDeviceAddr => "has_device_addr",
            Rg::HostEval => "host_eval",
            Rg::InReduction => "in_reduction",
            Rg::Map => "map_entries",
            Rg::Private => "private",
            Rg::Reduction => "reduction",
            Rg::TaskReduction => "task_reduction",
            Rg::UseDeviceAddr => "use_device_addr",
            Rg::UseDevicePtr => "use_device_ptr",
        }
    }

    pub(super) fn seg(self) -> &'static str {
        match self {
            Rg::HasDeviceAddr => "has_device_addr_vars",
            Rg::HostEval => "host_eval_vars",
            Rg::InReduction => "in_reduction_vars",
            Rg::Map => "map_vars",
            Rg::Private => "private_vars",
            Rg::Reduction => "reduction_vars",
            Rg::TaskReduction => "task_reduction_vars",
            Rg::UseDeviceAddr => "use_device_addr_vars",
            Rg::UseDevicePtr => "use_device_ptr_vars",
        }
    }

    /// The properties of its symbols, by-reference flags and modifier
    pub(super) fn props(self) -> (Option<&'static str>, Option<&'static str>, Option<&'static str>) {
        match self {
            Rg::InReduction => (Some("in_reduction_syms"), Some("in_reduction_byref"), None),
            Rg::Private => (Some("private_syms"), None, None),
            Rg::Reduction => (Some("reduction_syms"), Some("reduction_byref"), Some("reduction_mod")),
            Rg::TaskReduction => (Some("task_reduction_syms"), Some("task_reduction_byref"), None),
            _ => (None, None, None),
        }
    }

    pub(super) fn all_props(self) -> Vec<&'static str> {
        let (s, b, m) = self.props();
        let mut out: Vec<&'static str> = [s, b, m].into_iter().flatten().collect();
        if self == Rg::Private {
            out.extend(["private_needs_barrier", "private_maps"]);
        }
        out
    }

    /// `(mod: task, byref @sym %x -> %arg [map_idx=0], .. : t, ..) [private_barrier]`
    pub(super) fn parse<'a, O: crate::Registry<'a>>(self, p: &mut Parser<'a, '_, O>, r: &mut Read<'a>) -> R<()> {
        let (syms_at, byref_at, mod_at) = self.props();
        p.expect("(")?;
        if mod_at.is_some() && p.eat_kw("mod") {
            p.expect(":")?;
            let m = p.ident()?;
            p.expect(",")?;
            r.prop("reduction_mod", omp_enum("reduction_modifier", m, true));
        }
        let (mut syms, mut byref, mut maps, mut vars, mut names) = (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new());
        loop {
            if byref_at.is_some() {
                byref.push(p.eat_kw("byref"));
            }
            if syms_at.is_some() {
                syms.push(p.attr()?);
            }
            vars.push(p.value()?);
            p.expect("->")?;
            names.push(String::from(p.sigil('%')?));
            if self == Rg::Private {
                maps.push(if p.eat("[") {
                    p.expect_lit("map_idx")?;
                    p.expect("=")?;
                    let n: i64 = p.number()?;
                    p.expect("]")?;
                    n
                } else {
                    -1
                });
            }
            if !p.eat(",") {
                break;
            }
        }
        p.expect(":")?;
        let types = crate::op::types(p)?;
        p.expect(")")?;
        if types.len() != vars.len() {
            return p.err("as many types as values");
        }
        if self == Rg::Private && p.eat_kw("private_barrier") {
            r.unit("private_needs_barrier");
        }
        for ((v, n), t) in vars.into_iter().zip(names).zip(types) {
            r.push(self.seg(), v, t.clone());
            r.args.push((n, t));
        }
        if let Some(s) = syms_at {
            r.prop(s, Attribute::Array(syms));
        }
        if let Some(b) = byref_at {
            let flags = byref.iter().map(|b| format!("{b}")).collect::<Vec<_>>().join(", ");
            r.prop(b, attr_of(&if flags.is_empty() { String::from("array<i1>") } else { format!("array<i1: {flags}>") }));
        }
        if maps.iter().any(|m| *m != -1) {
            r.prop("private_maps", attr_of(&format!("array<i64: {}>", maps.iter().map(|m| format!("{m}")).collect::<Vec<_>>().join(", "))));
        }
        Ok(())
    }

    /// The clause with the arguments `args` of the entry block bound by it
    pub(super) fn text<'a, O: crate::Registry<'a>>(self, v: &View<'a>, p: &Printer<'_, '_, 'a, O>, args: &[ValueId]) -> Option<String> {
        let (vs, ts) = v.seg(self.seg());
        if args.is_empty() {
            return Some(String::new());
        }
        let (syms_at, byref_at, mod_at) = self.props();
        let syms = match syms_at.and_then(|s| v.prop(s)) {
            Some(Attribute::Array(s)) => s.as_slice(),
            _ => &[],
        };
        let byref_text: Vec<bool> = match byref_at.and_then(|b| v.prop(b)) {
            Some(Attribute::DenseArray { values, .. }) => values.iter().map(|x| &**x == "true").collect(),
            _ => Vec::new(),
        };
        let maps = if self == Rg::Private { v.prop("private_maps").and_then(Attribute::dense_values).unwrap_or_default() } else { Vec::new() };
        let mut s = format!("{}(", self.keyword());
        if let Some(m) = mod_at.and_then(|m| v.prop(m)).and_then(|m| case_of(m, "reduction_modifier")) {
            s += &format!("mod: {m}, ");
        }
        let items: Vec<String> = (0..vs.len())
            .map(|i| {
                let mut x = String::new();
                if byref_text.get(i) == Some(&true) {
                    x += "byref ";
                }
                if let Some(sym) = syms.get(i) {
                    x += &format!("{sym} ");
                }
                x += &format!("{} -> {}", p.value_text(vs[i]), p.value_text(args[i]));
                if let Some(m) = maps.get(i).filter(|m| **m != -1) {
                    x += &format!(" [map_idx={m}]");
                }
                x
            })
            .collect();
        s += &format!("{} : {}) ", items.join(", "), Sep(ts, ", "));
        if self == Rg::Private && v.unit("private_needs_barrier") {
            s += "private_barrier ";
        }
        Some(s)
    }
}

/// An op's operands by their groups' names (from its `XParts`) and its properties, as its clauses
/// print them
pub(super) struct View<'a> {
    segs: Vec<(&'static str, Vec<ValueId>, Vec<Type<'a>>)>,
    props: Vec<NamedAttr<'a>>,
}

impl<'a> View<'a> {
    pub(super) fn new<O: crate::Registry<'a>>(p: &Printer<'_, '_, 'a, O>, op: mlircontext::OpId, segs: &[(&'static str, &[ValueId])]) -> Self {
        let segs = segs.iter().map(|(n, vs)| (*n, vs.to_vec(), vs.iter().map(|v| p.ssa().value_type(*v).clone()).collect())).collect();
        View { segs, props: p.properties(op) }
    }

    pub(super) fn seg(&self, name: &str) -> (&[ValueId], &[Type<'a>]) {
        self.segs.iter().find(|(n, ..)| *n == name).map_or((&[], &[]), |(_, v, t)| (v.as_slice(), t.as_slice()))
    }

    pub(super) fn prop(&self, name: &str) -> Option<&Attribute<'a>> {
        self.props.iter().find(|a| a.name == name).and_then(|a| a.value.as_ref())
    }

    pub(super) fn has(&self, name: &str) -> bool {
        self.props.iter().any(|a| a.name == name)
    }

    pub(super) fn unit(&self, name: &str) -> bool {
        self.has(name) && !matches!(self.prop(name), Some(Attribute::Bool(false)))
    }
}
