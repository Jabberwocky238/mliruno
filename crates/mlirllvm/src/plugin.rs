//! Extending mlirllvm from outside: a [`Plugin`] adds what it brings to a [`Registry`], which
//! holds everything a compilation looks up by name: intrinsics (a target's own, or a plugin's: a
//! call to one is checked against its signature and expanded like a built-in's) and the passes
//! of `-O1`..`-O3` and `-passes=`.

use alloc::boxed::Box;

use crate::intrinsics::{Intrinsic, Intrinsics};
use crate::opt::{Pass, Passes};

/// What a compilation looks things up in: the intrinsics a module may call, the passes.
pub struct Registry<'r> {
    intrinsics: Intrinsics<'r>,
    passes: Passes<'r>,
}

impl<'r> Registry<'r> {
    /// mlirllvm's own: every built-in intrinsic (those of the targets built in among them) and
    /// pass.
    pub fn builtin() -> Self {
        Registry { intrinsics: Intrinsics::builtin(), passes: Passes::builtin() }
    }

    /// What `p` brings, added (replacing anything of the same name).
    pub fn load(&mut self, p: &dyn Plugin) -> &mut Self {
        p.register(self);
        self
    }

    /// Adds an intrinsic (replacing one of its name).
    pub fn intrinsic(&mut self, i: Box<dyn Intrinsic + 'r>) -> &mut Self {
        self.intrinsics.register(i);
        self
    }

    /// Adds a pass (replacing one of its name).
    pub fn pass(&mut self, p: Pass<'r>) -> &mut Self {
        self.passes.register(p);
        self
    }

    /// The passes registered.
    pub fn passes(&self) -> &Passes<'r> {
        &self.passes
    }

    /// The intrinsics registered, as `legalize` takes them.
    pub fn intrinsics(&self) -> &Intrinsics<'r> {
        &self.intrinsics
    }
}

/// An extension of mlirllvm: what it registers.
pub trait Plugin {
    fn register(&self, r: &mut Registry<'_>);
}
