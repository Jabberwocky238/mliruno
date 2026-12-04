//! `-O0` .. `-O3` on LLVM IR (LLVM's `opt` and `PassBuilder`): passes over a function or the
//! whole module, a [`Passes`] registry of them by name (as `-passes=` names them), and the
//! pipeline of each [`OptLevel`].
//!
//! A pipeline runs its passes in order; consecutive function passes run as a group on each
//! function (LLVM's function pass manager under the module one), the functions spread over an
//! executor: a pass sees one function and the rest of the module, so the result is the same on
//! one thread or many.
//!
//! Each pass is one file, its tests the output of LLVM 23.1.5's `opt -passes=<pass>` on the
//! inputs under `tests/opt/<pass>/` (`scripts/opt/expect.sh` writes the expected files).

mod basicaa;
mod dom;
mod earlycse;
mod fold;
mod gvn;
mod instcombine;
mod known;
mod instsimplify;
mod licm;
mod loops;
mod loopsimplify;
mod mem2reg;
mod poison;
mod range;
mod sccp;
mod simplify;
mod simplifycfg;
mod sroa;
mod tailcallelim;
mod uses;

use alloc::boxed::Box;
use alloc::format;
use alloc::vec::Vec;

use crate::codegen::{Layout, OptLevel};
use crate::ir::{ConstKind, Constant, Error, Function, Module, Op, Param, ParamAttrs, Type};

pub use earlycse::EarlyCse;
pub use gvn::Gvn;
pub use instcombine::InstCombine;
pub use instsimplify::InstSimplify;
pub use licm::Licm;
pub use mem2reg::Mem2Reg;
pub use sccp::Sccp;
pub use simplifycfg::SimplifyCfg;
pub use sroa::Sroa;
pub use tailcallelim::TailCallElim;

/// What a function pass sees of the module besides its function: everything but the functions
/// with bodies (they are being worked on, each by its own pass run); the declarations are
/// there.
pub struct Context<'m> {
    pub module: &'m Module,
    /// The module's data layout (LLVM's defaults when it has none).
    pub layout: Layout,
}

impl<'m> Context<'m> {
    pub fn new(module: &'m Module) -> Context<'m> {
        let layout = Layout::new(module.datalayout.as_deref().unwrap_or("e"), 64, &module.types);
        Context { module, layout }
    }
}

/// A pass over one function at a time.
pub trait FunctionPass: Sync {
    /// Its name in `-passes=`.
    fn name(&self) -> &str;

    /// Runs on `f`: whether it changed it.
    fn run(&self, f: &mut Function, cx: &Context<'_>) -> bool;
}

/// A pass over the whole module (one that looks across functions: inlining, dead functions).
pub trait ModulePass: Sync {
    fn name(&self) -> &str;

    fn run(&self, m: &mut Module) -> bool;
}

/// A pass of either kind.
pub enum Pass<'p> {
    Function(Box<dyn FunctionPass + 'p>),
    Module(Box<dyn ModulePass + 'p>),
}

impl Pass<'_> {
    pub fn name(&self) -> &str {
        match self {
            Pass::Function(p) => p.name(),
            Pass::Module(p) => p.name(),
        }
    }
}

/// The passes known by name.
pub struct Passes<'p> {
    passes: Vec<Pass<'p>>,
}

impl<'p> Passes<'p> {
    /// mlirllvm's own.
    pub fn builtin() -> Self {
        let mut p = Passes { passes: Vec::new() };
        p.register(Pass::Function(Box::new(Mem2Reg)));
        p.register(Pass::Function(Box::new(InstSimplify)));
        p.register(Pass::Function(Box::new(EarlyCse)));
        p.register(Pass::Function(Box::new(SimplifyCfg)));
        p.register(Pass::Function(Box::new(Licm)));
        p.register(Pass::Function(Box::new(TailCallElim)));
        p.register(Pass::Function(Box::new(Sccp)));
        p.register(Pass::Function(Box::new(Gvn)));
        p.register(Pass::Function(Box::new(InstCombine)));
        p.register(Pass::Function(Box::new(Sroa)));
        p
    }

    /// Adds a pass (replacing one of its name).
    pub fn register(&mut self, p: Pass<'p>) -> &mut Self {
        self.passes.retain(|q| q.name() != p.name());
        self.passes.push(p);
        self
    }

    pub fn get(&self, name: &str) -> Option<&Pass<'p>> {
        self.passes.iter().find(|p| p.name() == name)
    }

    /// The pipeline `-passes=a,b,c` names.
    pub fn parse(&self, text: &str) -> Result<Pipeline<'_, 'p>, Error> {
        let steps = text.split(',').map(str::trim).filter(|s| !s.is_empty()).map(|n| self.get(n).ok_or_else(|| Error(format!("no pass {n:?}")))).collect::<Result<Vec<_>, _>>()?;
        Ok(Pipeline { steps })
    }

    /// The pipeline of a level (LLVM's `buildPerModuleDefaultPipeline`, with the passes there
    /// are).
    pub fn level(&self, level: OptLevel) -> Pipeline<'_, 'p> {
        let names: &[&str] = match level {
            OptLevel::O0 => &[],
            OptLevel::O1 => &["sroa", "mem2reg", "early-cse", "tailcallelim", "simplifycfg", "licm", "sccp", "instcombine", "simplifycfg"],
            // and GVN after the loop passes, as LLVM's O2 and O3 have it
            OptLevel::O2 | OptLevel::O3 => &["sroa", "mem2reg", "early-cse", "tailcallelim", "simplifycfg", "licm", "gvn", "sccp", "instcombine", "simplifycfg"],
        };
        Pipeline { steps: names.iter().filter_map(|n| self.get(n)).collect() }
    }
}

/// Passes in order.
pub struct Pipeline<'r, 'p> {
    steps: Vec<&'r Pass<'p>>,
}

impl Pipeline<'_, '_> {
    /// Runs on `m`, a group of function passes on each function as a task of `x`.
    pub fn run<X: moremath::Executor + Sync>(&self, m: &mut Module, x: &X) {
        let mut k = 0;
        while k < self.steps.len() {
            if let Pass::Module(p) = self.steps[k] {
                p.run(m);
                k += 1;
                continue;
            }
            let start = k;
            while k < self.steps.len() && matches!(self.steps[k], Pass::Function(_)) {
                k += 1;
            }
            let group: Vec<&dyn FunctionPass> = self.steps[start..k]
                .iter()
                .filter_map(|p| match p {
                    Pass::Function(f) => Some(&**f),
                    Pass::Module(_) => None,
                })
                .collect();
            // the definitions out, the declarations left for the passes to see
            let mut fs = Vec::new();
            let mut defined = Vec::new();
            for f in core::mem::take(&mut m.functions) {
                defined.push(!f.is_declaration());
                if f.is_declaration() {
                    m.functions.push(f);
                } else {
                    fs.push(f);
                }
            }
            {
                let cx = Context::new(m);
                let (cx, group) = (&cx, &group);
                let tasks: Vec<_> = fs
                    .iter_mut()
                    .map(|f| {
                        move || {
                            for p in group {
                                p.run(f, cx);
                            }
                        }
                    })
                    .collect();
                moremath::Executor::execute(x, tasks);
            }
            let (mut decls, mut defs) = (core::mem::take(&mut m.functions).into_iter(), fs.into_iter());
            m.functions = defined.iter().filter_map(|&d| if d { defs.next() } else { decls.next() }).collect();
            declare_intrinsics(m);
        }
    }
}

/// The intrinsics the functions call that the module does not declare, declared at its end in
/// the order the functions call them (as LLVM's `getOrInsertDeclaration` adds one when a pass
/// first calls it: a function pass here sees the module but cannot change it).
fn declare_intrinsics(m: &mut Module) {
    let mut new: Vec<Function> = Vec::new();
    for f in &m.functions {
        for (_, i) in f.walk() {
            let inst = f.inst(i);
            let Op::Call(c) = &inst.op else { continue };
            let Some(Constant { kind: ConstKind::Global(name), .. }) = inst.args.first().and_then(|a| a.as_const()) else { continue };
            if !name.starts_with("llvm.") || m.function(name).is_some() || new.iter().any(|d| d.name == *name) {
                continue;
            }
            let Type::Function(ft) = &c.fty else { continue };
            new.push(Function {
                name: name.clone(),
                ret: ft.ret.clone(),
                params: ft.params.iter().map(|t| Param { ty: t.clone(), attrs: ParamAttrs::default(), name: None }).collect(),
                vararg: ft.vararg,
                ..Function::default()
            });
        }
    }
    m.functions.extend(new);
}

/// `opt`'s output for a test: `input` through `pipeline` on one thread and on many (the same,
/// or it panics), printed as `expected` is once read back; `expected` is `opt`'s (the source
/// file's name dropped from both).
#[cfg(test)]
fn check(pipeline: &str, input: &str, expected: &str) {
    use alloc::string::ToString;
    let passes = Passes::builtin();
    let pipe = passes.parse(pipeline).unwrap();
    let read = |s: &str| {
        let mut m = crate::ir::parse(s).unwrap_or_else(|e| panic!("{}", e.0));
        m.source_filename = None;
        m
    };
    // attribute groups are not compared: opt numbers them anew and gives its own to the
    // declarations it makes
    let ungrouped = |mut m: crate::ir::Module| {
        m.attr_groups.clear();
        for g in &mut m.globals {
            g.groups.clear();
        }
        for f in &mut m.functions {
            f.groups.clear();
            for i in &mut f.insts {
                if let crate::ir::Op::Call(c) | crate::ir::Op::Invoke { call: c, .. } = &mut i.op {
                    c.attrs.groups.clear();
                }
            }
        }
        m.to_string()
    };
    let mut one = read(input);
    pipe.run(&mut one, &moremath::ThreadSingle);
    let mut many = read(input);
    pipe.run(&mut many, &moremath::ThreadMulti::default());
    let (one, many) = (ungrouped(one), ungrouped(many));
    assert_eq!(one, many, "{pipeline}: one thread and many differ");
    let want = ungrouped(read(expected));
    if one != want {
        panic!("{pipeline}: not opt's\n--- got\n{one}\n--- opt\n{want}");
    }
}
