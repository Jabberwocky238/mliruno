//! The omp ops of a custom form of MLIR's C++ (`OpenMPDialect.cpp`): their clauses, written in
//! any order and printed in the order of the op's clause list, and the clauses that bind the
//! arguments of the entry block (`private(@p %x -> %arg : t)`) before the region

use super::hand::{self, by_hand, named, prop, split, str_of, visible};
use crate::common::{Attribute, FunctionType, NamedAttr, Op, Operation, Role, Str, Template, Type};
use crate::parser::{Parser, R};
use crate::printer::{Printer, Sep};
use crate::traits::Trait;
use crate::{mlir, omp, BlockArg, RegionId, ValueId};
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec;
use alloc::vec::Vec;
use core::fmt::{self, Write};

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

/// A clause of the op's `oilist`
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Cl {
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
    Safelen,
    Schedule,
    Simdlen,
    ThreadLimit,
    Untied,
}

/// A clause binding entry block arguments, in the order MLIR reads and prints them
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Rg {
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
enum Shape {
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

struct Desc {
    shape: Shape,
    clauses: &'static [Cl],
    args: &'static [Rg],
}

fn desc(name: &str) -> Option<Desc> {
    use Cl::*;
    use Rg::*;
    let (shape, clauses, args): (Shape, &'static [Cl], &'static [Rg]) = match name {
        "omp.parallel" => (Shape::Region, &[Allocate, If, NumThreads, ProcBind], &[Private, Reduction]),
        "omp.teams" => (Shape::Region, &[Allocate, DynGroupprivate, If, NumTeams, ThreadLimit], &[Private, Reduction]),
        "omp.sections" => (Shape::Region, &[Allocate, Nowait], &[Private, Reduction]),
        "omp.scope" => (Shape::Region, &[Allocate, Nowait], &[Private, Reduction]),
        "omp.single" => (Shape::Region, &[Allocate, Copyprivate, Nowait], &[Private]),
        "omp.wsloop" => (Shape::Region, &[Allocate, Linear, Nowait, Order, Ordered, Schedule], &[Private, Reduction]),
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
fn attr_of<'a>(text: &str) -> Attribute<'a> {
    Parser::read(text, |q| q.attr()).map(|a| a.owned()).unwrap_or(Attribute::Unit)
}

/// `#omp<kind case>`, `#omp<kind(case)>` where `parens`
fn omp_enum<'a>(kind: &str, case: &str, parens: bool) -> Attribute<'a> {
    attr_of(&if parens { format!("#omp<{kind}({case})>") } else { format!("#omp<{kind} {case}>") })
}

/// The case of `#omp<kind case>` or `#omp<kind(case)>`
fn case_of<'x>(a: &'x Attribute<'_>, kind: &str) -> Option<&'x str> {
    let Attribute::Extended { ext, .. } = a else { return None };
    let body = ext.body.as_deref()?.strip_prefix('<')?.strip_suffix('>')?.strip_prefix(kind)?;
    match body.strip_prefix('(') {
        Some(b) => b.strip_suffix(')'),
        None => body.strip_prefix(' '),
    }
}

/// Whether `t` is `!omp.iterated<..>`, which an iterated list holds apart
fn iterated(t: &Type<'_>) -> bool {
    matches!(t, Type::Extended(e) if e.name == "omp.iterated" || (e.name == "omp" && e.body.as_deref().is_some_and(|b| b.starts_with("<iterated"))))
}

/// What the text of an op reads into
#[derive(Default)]
struct Read<'a> {
    segs: Vec<(&'static str, Vec<ValueId>, Vec<Type<'a>>)>,
    props: Vec<NamedAttr<'a>>,
    args: Vec<(String, Type<'a>)>,
}

impl<'a> Read<'a> {
    fn push(&mut self, seg: &'static str, v: ValueId, t: Type<'a>) {
        match self.segs.iter_mut().find(|(n, ..)| *n == seg) {
            Some((_, vs, ts)) => {
                vs.push(v);
                ts.push(t);
            }
            None => self.segs.push((seg, vec![v], vec![t])),
        }
    }

    fn prop(&mut self, name: &str, value: Attribute<'a>) {
        self.props.retain(|a| a.name != name);
        self.props.push(named(name, value));
    }

    fn unit(&mut self, name: &str) {
        self.props.retain(|a| a.name != name);
        self.props.push(NamedAttr { name: Str::Owned(name.into()), value: None });
    }
}

/// `%v : t`
fn typed<'a>(p: &mut Parser<'a, '_>) -> R<(ValueId, Type<'a>)> {
    let v = p.value()?;
    p.expect(":")?;
    Ok((v, p.ty()?))
}

/// A comma separated list until `)`, `(` already read
fn each<'a>(p: &mut Parser<'a, '_>, mut f: impl FnMut(&mut Parser<'a, '_>) -> R<()>) -> R<()> {
    loop {
        f(p)?;
        if !p.eat(",") {
            break;
        }
    }
    p.expect(")")
}

impl Cl {
    /// The segment of `grainsize`, `num_tasks` and the enum of its modifier
    fn granularity(self) -> (&'static str, &'static str) {
        if self == Cl::Grainsize { ("grainsize", "grainsizetype") } else { ("num_tasks", "numtaskstype") }
    }

    fn keyword(self) -> &'static str {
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
            Cl::Safelen => "safelen",
            Cl::Schedule => "schedule",
            Cl::Simdlen => "simdlen",
            Cl::ThreadLimit => "thread_limit",
            Cl::Untied => "untied",
        }
    }

    /// The properties the clause writes, left out of the attribute dictionary
    fn props(self) -> &'static [&'static str] {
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
    fn parse<'a>(self, p: &mut Parser<'a, '_>, r: &mut Read<'a>) -> R<()> {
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
                    aligns.push(p.attr()?);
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
                let vs = hand::values(p)?;
                p.expect(":")?;
                let ts = hand::types(p)?;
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
                let vs = hand::values(p)?;
                p.expect(":")?;
                let ts = hand::types(p)?;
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
    fn text(self, v: &View<'_, '_>, p: &Printer<'_, '_>) -> Option<String> {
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
                if vs.is_empty() {
                    return None;
                }
                (0..vs.len()).map(|i| format!("{} : {} -> {} : {}", t(avs[i]), ats[i], t(vs[i]), vts[i])).collect::<Vec<_>>().join(", ")
            }
            Cl::Aligned => {
                let (vs, ts) = v.seg("aligned_vars");
                let Some(Attribute::Array(al)) = v.prop("alignments") else { return None };
                if vs.is_empty() {
                    return None;
                }
                (0..vs.len()).map(|i| format!("{} : {} -> {}", t(vs[i]), ts[i], al.get(i).map_or(String::new(), ToString::to_string))).collect::<Vec<_>>().join(", ")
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
                    return None;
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
                let lower = lo.first().map_or(String::new(), |l| format!("{} : {} ", t(*l), lts[0]));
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
    fn keyword(self) -> &'static str {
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

    fn seg(self) -> &'static str {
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
    fn props(self) -> (Option<&'static str>, Option<&'static str>, Option<&'static str>) {
        match self {
            Rg::InReduction => (Some("in_reduction_syms"), Some("in_reduction_byref"), None),
            Rg::Private => (Some("private_syms"), None, None),
            Rg::Reduction => (Some("reduction_syms"), Some("reduction_byref"), Some("reduction_mod")),
            Rg::TaskReduction => (Some("task_reduction_syms"), Some("task_reduction_byref"), None),
            _ => (None, None, None),
        }
    }

    fn all_props(self) -> Vec<&'static str> {
        let (s, b, m) = self.props();
        let mut out: Vec<&'static str> = [s, b, m].into_iter().flatten().collect();
        if self == Rg::Private {
            out.extend(["private_needs_barrier", "private_maps"]);
        }
        out
    }

    /// `(mod: task, byref @sym %x -> %arg [map_idx=0], .. : t, ..) [private_barrier]`
    fn parse<'a>(self, p: &mut Parser<'a, '_>, r: &mut Read<'a>) -> R<()> {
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
        let types = hand::types(p)?;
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
    fn text(self, v: &View<'_, '_>, p: &Printer<'_, '_>, args: &[BlockArg<'_>]) -> Option<String> {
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
                x += &format!("{} -> {}", p.value_text(vs[i]), p.value_text(args[i].value));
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

/// An op split into the operands of its segments
struct View<'o, 'a> {
    op: &'o Operation<'a>,
    segs: Vec<(&'static str, &'o [ValueId], &'o [Type<'a>])>,
}

impl<'o, 'a> View<'o, 'a> {
    fn of<O: Op<'static>>(op: &'o Operation<'a>) -> Option<Self> {
        let names: Vec<&'static str> = O::spec().fields.iter().filter(|f| matches!(f.role, Role::Operand { .. })).map(|f| f.name).collect();
        let sizes = match hand::sizes(op) {
            Some(s) => s,
            None if names.len() == op.operands.len() => vec![1; names.len()],
            None if names.len() == 1 => vec![op.operands.len()],
            None => return None,
        };
        if sizes.len() != names.len() || sizes.iter().sum::<usize>() != op.operands.len() || op.ty.inputs.len() != op.operands.len() {
            return None;
        }
        let mut at = 0;
        let segs = names
            .into_iter()
            .zip(sizes)
            .map(|(n, k)| {
                let s = (n, &op.operands[at..at + k], &op.ty.inputs[at..at + k]);
                at += k;
                s
            })
            .collect();
        Some(View { op, segs })
    }

    fn seg(&self, name: &str) -> (&'o [ValueId], &'o [Type<'a>]) {
        self.segs.iter().find(|(n, ..)| *n == name).map_or((&[], &[]), |(_, v, t)| (v, t))
    }

    fn prop(&self, name: &str) -> Option<&'o Attribute<'a>> {
        prop(self.op, name)
    }

    fn unit(&self, name: &str) -> bool {
        hand::has_prop(self.op, name) && !matches!(self.prop(name), Some(Attribute::Bool(false)))
    }
}

/// The op `O` of what `r` read, its operands in the order of its segments
fn assemble<'a, O: Op<'static>>(p: &mut Parser<'a, '_>, mut r: Read<'a>, dict: Vec<NamedAttr<'a>>, regions: Vec<RegionId>) -> R<Operation<'a>> {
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
    if p.opt().op_info(name).is_some_and(|i| i.traits.contains(&Trait::AttrSizedOperandSegments)) {
        r.props.push(hand::segments(&sizes));
    }
    let (properties, attributes) = split(p, name, r.props, dict);
    let loc = p.opt_loc()?;
    Ok(Operation { name: Str::Borrowed(name), operands, properties, attributes, regions, ty: FunctionType { inputs, results: Vec::new() }, loc, ..Operation::default() })
}

/// The clauses of `clauses` in any order, each once
fn parse_clauses<'a>(p: &mut Parser<'a, '_>, r: &mut Read<'a>, clauses: &[Cl]) -> R<()> {
    let mut seen = Vec::new();
    loop {
        let Some(c) = clauses.iter().copied().find(|c| !seen.contains(c) && p.eat_kw(c.keyword())) else { break };
        seen.push(c);
        c.parse(p, r)?;
    }
    Ok(())
}

fn parse_construct<'a, O: Op<'static>>(p: &mut Parser<'a, '_>) -> R<Operation<'a>> {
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

fn print_construct<O: Op<'static>>(op: &Operation<'_>, p: &mut Printer<'_, '_>) -> Option<fmt::Result> {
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
            let n = v.seg(a.seg()).0.len();
            if n == 0 && a.all_props().iter().any(|x| hand::has_prop(op, x)) {
                return None;
            }
            bound += &a.text(&v, p, args.get(at..at + n)?)?;
            elide.extend(a.all_props());
            at += n;
        }
        if at != args.len() {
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
                _ => p.region(r, false)?,
            }
        }
        p.attr_dict("", &attrs, &[])?;
        p.loc(&op.loc)
    })())
}

/// `omp.loop_nest (%i) : i32 = (%lb) to (%ub) [inclusive] step (%st) [collapse(n)] [tiles(..)] { }`
fn parse_loop_nest<'a, O: Op<'static>>(p: &mut Parser<'a, '_>) -> R<Operation<'a>> {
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

fn print_loop_nest<O: Op<'static>>(op: &Operation<'_>, p: &mut Printer<'_, '_>) -> Option<fmt::Result> {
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

fn v_int(op: &Operation<'_>, name: &str) -> Option<i64> {
    i64::try_from(prop(op, name)?.int().ok()?).ok()
}

/// `omp.private {type = private} @sym : t [init { }] [copy { }] [dealloc { }]`
fn parse_private<'a, O: Op<'static>>(p: &mut Parser<'a, '_>) -> R<Operation<'a>> {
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

fn print_private<O: Op<'static>>(op: &Operation<'_>, p: &mut Printer<'_, '_>) -> Option<fmt::Result> {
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
const MAP_FLAGS: [&str; 19] = [
    "storage", "to", "from", "always", "del", "return_param", "priv", "literal", "implicit", "close", "present", "ompx_hold", "attach", "attach_always", "attach_never", "attach_auto", "ref_ptr", "ref_ptee", "is_device_ptr",
];

/// The words of `map_clauses(..)` as MLIR prints them for the flags `bits`
fn map_words(bits: u32) -> Vec<&'static str> {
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

/// `%x = omp.map.info var_ptr(%p : t, e) map_clauses(to) capture(ByRef) [var_ptr_ptr(..)]
/// [mapper(@m)] [members(%a : [0] : t)] [bounds(%b)] -> t {..}`
fn parse_map_info<'a, O: Op<'static>>(p: &mut Parser<'a, '_>) -> R<Operation<'a>> {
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
            let bt = Parser::read("!omp.map_bounds_ty", |q| q.ty()).map(|t| t.owned())?;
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

fn print_map_info<O: Op<'static>>(op: &Operation<'_>, p: &mut Printer<'_, '_>) -> Option<fmt::Result> {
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

/// `omp.canonical_loop(%cli) %iv : i32 in range(%n) { .. }` (OpenMPDialect.cpp): the induction
/// variable the entry block's argument, the terminators written
#[mlir::op("omp.canonical_loop", custom)]
pub struct CanonicalLoopOp<'a> {
    #[slot(trip_count_ty, name = "tripCount")]
    pub trip_count: ValueId,
    #[slot(cli_ty)]
    pub cli: Vec<ValueId>,
    pub region: RegionId,
    pub trip_count_ty: Type<'a>,
    #[dtype(is = "!omp.cli")]
    pub cli_ty: Type<'a>,
}

impl crate::common::Print for CanonicalLoopOp<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        let args = p.entry_args(self.region);
        let Some([iv]) = args.as_deref() else { return self.print_generic(p) };
        let iv = iv.value;
        p.op_name(Self::spec().name)?;
        if let Some(c) = self.cli.first() {
            p.write_char('(')?;
            p.value(*c)?;
            p.write_char(')')?;
        }
        p.write_char(' ')?;
        p.value(iv)?;
        write!(p, " : {} in range(", self.trip_count_ty)?;
        p.value(self.trip_count)?;
        p.write_str(") ")?;
        p.region(self.region, false)?;
        p.attr_dict("", &self.attrs, &[])
    }
}

impl crate::common::Parse for CanonicalLoopOp<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        let mut cli = Vec::new();
        if p.eat("(") {
            cli.push(p.value()?);
            p.expect(")")?;
        }
        let iv = String::from(p.sigil('%')?);
        p.expect(":")?;
        let trip_count_ty = p.ty()?;
        p.expect_lit("in")?;
        p.expect_lit("range")?;
        p.expect("(")?;
        let trip_count = p.value()?;
        p.expect(")")?;
        let region = p.region()?;
        let arg = p.new_arg(iv, trip_count_ty.clone(), None);
        p.set_entry_args(region, vec![arg]);
        let attrs = p.opt_dict()?;
        let cli_ty = Type::try_from("!omp.cli").or_else(|e| p.err(e.msg))?.owned();
        let op = CanonicalLoopOp { trip_count, cli, region, trip_count_ty, cli_ty, attrs, loc: p.opt_loc()? };
        Self::owned(op, p)
    }
}

/// `omp.unroll_heuristic(%cli)` (OpenMPDialect.cpp): `-> ()` after it read and left out
#[mlir::op("omp.unroll_heuristic", custom)]
pub struct UnrollHeuristicOp<'a> {
    #[slot(applyee_ty)]
    pub applyee: ValueId,
    #[dtype(is = "!omp.cli")]
    pub applyee_ty: Type<'a>,
}

impl crate::common::Print for UnrollHeuristicOp<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        p.op_name(Self::spec().name)?;
        p.write_char('(')?;
        p.value(self.applyee)?;
        p.write_char(')')?;
        p.attr_dict("", &self.attrs, &[])
    }
}

impl crate::common::Parse for UnrollHeuristicOp<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        p.expect("(")?;
        let applyee = p.value()?;
        p.expect(")")?;
        if p.eat("->") {
            p.expect("(")?;
            p.expect(")")?;
        }
        let attrs = p.opt_dict()?;
        let applyee_ty = Type::try_from("!omp.cli").or_else(|e| p.err(e.msg))?.owned();
        let op = UnrollHeuristicOp { applyee, applyee_ty, attrs, loc: p.opt_loc()? };
        Self::owned(op, p)
    }
}

/// `omp.unroll_partial(%cli) {unroll_factor = 4 : i64}` (OpenMPDialect.cpp): the factor among the
/// attributes
#[mlir::op("omp.unroll_partial", custom)]
pub struct UnrollPartialOp<'a> {
    #[slot(applyee_ty)]
    pub applyee: ValueId,
    #[attr(int = "i64")]
    pub unroll_factor: Attribute<'a>,
    #[dtype(is = "!omp.cli")]
    pub applyee_ty: Type<'a>,
}

impl crate::common::Print for UnrollPartialOp<'_> {
    fn print(&self, p: &mut Printer<'_, '_>) -> fmt::Result {
        p.op_name(Self::spec().name)?;
        p.write_char('(')?;
        p.value(self.applyee)?;
        p.write_char(')')?;
        let mut all = alloc::vec![crate::common::NamedAttr::of("unroll_factor", self.unroll_factor.clone())];
        all.extend(self.attrs.iter().cloned());
        all.sort_by(|a, b| a.name.cmp(&b.name));
        p.attr_dict("", &all, &[])
    }
}

impl crate::common::Parse for UnrollPartialOp<'_> {
    fn parse(p: &mut Parser<'_, '_>) -> R<Self> {
        p.expect("(")?;
        let applyee = p.value()?;
        p.expect(")")?;
        let mut attrs = p.opt_dict()?;
        let Some(at) = attrs.iter().position(|a| a.name == "unroll_factor") else { return p.err("expected `unroll_factor`") };
        let Some(unroll_factor) = attrs.remove(at).value else { return p.err("`unroll_factor` takes a value") };
        let applyee_ty = Type::try_from("!omp.cli").or_else(|e| p.err(e.msg))?.owned();
        let op = UnrollPartialOp { applyee, unroll_factor, applyee_ty, attrs, loc: p.opt_loc()? };
        Self::owned(op, p)
    }
}
