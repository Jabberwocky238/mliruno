//! Extending mlirllvm from outside: a [`Plugin`] adds what it brings to a [`Registry`], which
//! holds everything a compilation looks up by name. Today that is intrinsics (a target's own,
//! or a plugin's: a call to one is checked against its signature and expanded like a built-in's).

use alloc::boxed::Box;

use crate::intrinsics::{Intrinsic, Intrinsics};

/// What a compilation looks things up in: the intrinsics a module may call.
pub struct Registry<'r> {
    intrinsics: Intrinsics<'r>,
}

impl<'r> Registry<'r> {
    /// mlirllvm's own: every built-in intrinsic (those of the targets built in among them).
    pub fn builtin() -> Self {
        Registry { intrinsics: Intrinsics::builtin() }
    }

    /// Nothing registered.
    pub fn empty() -> Self {
        Registry { intrinsics: Intrinsics::empty() }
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

    /// The intrinsics registered, as `compile` and `legalize` take them.
    pub fn intrinsics(&self) -> &Intrinsics<'r> {
        &self.intrinsics
    }
}

/// An extension of mlirllvm: what it registers.
pub trait Plugin {
    fn register(&self, r: &mut Registry<'_>);
}
