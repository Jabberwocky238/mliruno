//! A module (LLVM's `Module`): its target, named types, globals and functions. Metadata,
//! attribute groups, comdats and debug records are not kept.

use alloc::string::String;
use alloc::vec::Vec;

use super::func::Function;
use super::ty::Type;
use super::value::Constant;

/// A global variable.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Global {
    pub name: String,
    /// `None` is `external`.
    pub linkage: Option<String>,
    /// What is written between the linkage and `global` / `constant` (`dso_local`, `hidden`,
    /// `unnamed_addr`, `addrspace(1)`), as written; `thread_local` is [`Global::thread_local`].
    pub prefix: Vec<String>,
    pub thread_local: Option<String>,
    pub constant: bool,
    pub ty: Type,
    pub init: Option<Constant>,
    pub align: Option<u64>,
    pub section: Option<String>,
    /// What is written after the initializer but `align` and `section` (`comdat`), as written.
    pub suffix: Vec<String>,
}

impl Global {
    pub fn is_declaration(&self) -> bool {
        self.init.is_none()
    }
}

/// A module.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Module {
    pub source_filename: Option<String>,
    pub datalayout: Option<String>,
    pub triple: Option<String>,
    /// `%name = type ...`: `None` is `opaque`.
    pub types: Vec<(String, Option<Type>)>,
    pub globals: Vec<Global>,
    pub functions: Vec<Function>,
}

impl Module {
    pub fn function(&self, name: &str) -> Option<&Function> {
        self.functions.iter().find(|f| f.name == name)
    }

    pub fn function_mut(&mut self, name: &str) -> Option<&mut Function> {
        self.functions.iter_mut().find(|f| f.name == name)
    }

    pub fn global(&self, name: &str) -> Option<&Global> {
        self.globals.iter().find(|g| g.name == name)
    }

    /// The body of the named struct `name`.
    pub fn named_type(&self, name: &str) -> Option<&Type> {
        self.types.iter().find(|t| t.0 == name).and_then(|t| t.1.as_ref())
    }
}
