use alloc::vec::Vec;
use core::sync::atomic::AtomicU32;

use crate::{ConversionPatterns, ConversionTarget, DialectInterfaces, LlvmOptions};
#[cfg(feature = "dialect.arith")]
use crate::ArithToLlvm;
#[cfg(feature = "dialect.cf")]
use crate::{AssertLowering, CfToLlvm};
#[cfg(feature = "dialect.complex")]
use crate::ComplexToLlvm;
#[cfg(feature = "dialect.func")]
use crate::FuncToLlvm;
#[cfg(feature = "dialect.index")]
use crate::IndexToLlvm;
#[cfg(feature = "dialect.math")]
use crate::MathToLlvm;
#[cfg(feature = "dialect.memref")]
use crate::{MemrefOptions, MemrefToLlvm};
#[cfg(feature = "dialect.ub")]
use crate::UbToLlvm;
#[cfg(feature = "dialect.vector")]
use crate::{VectorOptions, VectorToLlvm};
#[cfg(feature = "dialect.nvvm")]
use crate::NvvmToLlvm;
#[cfg(feature = "dialect.ptr")]
use crate::PtrToLlvm;

pub struct LlvmEnv<'p> {
    pub llvm: LlvmOptions,
    pub counter: &'p AtomicU32,
}

type ToLlvmFn = for<'p> fn(&mut ConversionPatterns<'p>, usize, &LlvmEnv<'p>);

type ToLlvmTargetFn = fn(&mut ConversionTarget<'_>);

pub struct ToLlvmInterfaces {
    by_dialect: Vec<(&'static str, ToLlvmFn)>,
    targets: Vec<(&'static str, ToLlvmTargetFn)>,
    /// The counter of the unique symbols the lowerings that `transform.apply_conversion_patterns`
    /// runs make, which live as long as the context
    pub counter: AtomicU32,
}

impl ToLlvmInterfaces {
    pub fn new() -> Self {
        Self { by_dialect: Vec::new(), targets: Vec::new(), counter: AtomicU32::new(0) }
    }

    pub fn register_target(&mut self, ns: &'static str, f: ToLlvmTargetFn) -> &mut Self {
        self.targets.push((ns, f));
        self
    }

    pub fn target(&self, ns: &str, target: &mut ConversionTarget<'_>) {
        for (_, f) in self.targets.iter().filter(|(n, _)| *n == ns) {
            f(target);
        }
    }

    /// Adds the lowering of dialect `ns`, replacing one already there (a plugin's over a
    /// built-in one).
    pub fn register(&mut self, ns: &'static str, f: ToLlvmFn) -> &mut Self {
        self.by_dialect.retain(|(n, _)| *n != ns);
        self.by_dialect.push((ns, f));
        self
    }

    /// The lowerings a pass uses: those its body's context carries (`Interfaces`' extension, what
    /// plugins added to: `crate::Registry::to_llvm`), else the pass's own `fallback`.
    pub fn of<'s>(ctx: mlirpass::Ctx<'s>, fallback: &'s Self) -> &'s Self {
        ctx.interfaces.extension::<Self>().unwrap_or(fallback)
    }
}

impl Default for ToLlvmInterfaces {
    fn default() -> Self {
        #[cfg(feature = "dialect.arith")]
        fn arith<'p>(p: &mut ConversionPatterns<'p>, i: usize, _: &LlvmEnv<'p>) {
            ArithToLlvm::populate(p, i);
        }
        #[cfg(feature = "dialect.cf")]
        fn cf<'p>(p: &mut ConversionPatterns<'p>, i: usize, e: &LlvmEnv<'p>) {
            CfToLlvm::populate(p, i);
            p.add_with(i, AssertLowering(e.counter));
        }
        #[cfg(feature = "dialect.complex")]
        fn complex<'p>(p: &mut ConversionPatterns<'p>, i: usize, _: &LlvmEnv<'p>) {
            ComplexToLlvm::populate(p, i, false);
        }
        #[cfg(feature = "dialect.func")]
        fn func<'p>(p: &mut ConversionPatterns<'p>, i: usize, e: &LlvmEnv<'p>) {
            FuncToLlvm::populate(p, i, e.llvm);
        }
        #[cfg(feature = "dialect.index")]
        fn index<'p>(p: &mut ConversionPatterns<'p>, i: usize, _: &LlvmEnv<'p>) {
            IndexToLlvm::populate(p, i);
        }
        #[cfg(feature = "dialect.math")]
        fn math<'p>(p: &mut ConversionPatterns<'p>, i: usize, _: &LlvmEnv<'p>) {
            MathToLlvm::populate(p, i, true);
        }
        #[cfg(feature = "dialect.memref")]
        fn memref<'p>(p: &mut ConversionPatterns<'p>, i: usize, e: &LlvmEnv<'p>) {
            MemrefToLlvm::populate(p, i, MemrefOptions { llvm: e.llvm, aligned_alloc: false, generic: false });
        }
        #[cfg(feature = "dialect.ub")]
        fn ub<'p>(p: &mut ConversionPatterns<'p>, i: usize, _: &LlvmEnv<'p>) {
            UbToLlvm::populate(p, i);
        }
        #[cfg(feature = "dialect.vector")]
        fn vector<'p>(p: &mut ConversionPatterns<'p>, i: usize, e: &LlvmEnv<'p>) {
            VectorToLlvm::populate(p, i, VectorOptions { llvm: e.llvm, reassociate_fp_reductions: false, force_32bit_indices: true, use_vector_alignment: false, gep_inbounds_nuw: false, counter: e.counter });
        }
        #[cfg(feature = "dialect.nvvm")]
        fn nvvm<'p>(p: &mut ConversionPatterns<'p>, _: usize, _: &LlvmEnv<'p>) {
            NvvmToLlvm::populate(p);
        }
        #[cfg(feature = "dialect.ptr")]
        fn ptr<'p>(p: &mut ConversionPatterns<'p>, i: usize, e: &LlvmEnv<'p>) {
            PtrToLlvm::populate(p, i, e.llvm);
        }
        #[allow(unused_mut)]
        let mut s = Self::new();
        #[cfg(feature = "dialect.arith")]
        s.register("arith", arith);
        #[cfg(feature = "dialect.cf")]
        s.register("cf", cf);
        #[cfg(feature = "dialect.complex")]
        s.register("complex", complex);
        #[cfg(feature = "dialect.func")]
        s.register("func", func);
        #[cfg(feature = "dialect.index")]
        s.register("index", index);
        #[cfg(feature = "dialect.math")]
        s.register("math", math);
        #[cfg(feature = "dialect.memref")]
        s.register("memref", memref);
        #[cfg(feature = "dialect.ub")]
        s.register("ub", ub);
        #[cfg(feature = "dialect.vector")]
        s.register("vector", vector);
        #[cfg(feature = "dialect.nvvm")]
        s.register("nvvm", nvvm);
        #[cfg(feature = "dialect.ptr")]
        s.register("ptr", ptr);
        s
    }
}

impl DialectInterfaces for ToLlvmInterfaces {
    type Env<'e> = LlvmEnv<'e>;

    fn dialects(&self) -> Vec<&'static str> {
        self.by_dialect.iter().map(|(ns, _)| *ns).collect()
    }

    fn populate<'p>(&self, ns: &str, patterns: &mut ConversionPatterns<'p>, tc: usize, env: &LlvmEnv<'p>) {
        if let Some((_, f)) = self.by_dialect.iter().find(|(n, _)| *n == ns) {
            f(patterns, tc, env);
        }
    }
}
