//! Diagnostics: what a reader, a check or a pass reports, kept by a collector its caller hands in
//! (the `SSA` keeps none)

use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;

use crate::{OpId, Str};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Severity {
    Note,
    Remark,
    Warning,
    Error,
}

impl fmt::Display for Severity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Severity::Note => "note",
            Severity::Remark => "remark",
            Severity::Warning => "warning",
            Severity::Error => "error",
        })
    }
}

/// One report: what it is about (an op, a location) and its notes
#[derive(Debug, Clone, PartialEq)]
pub struct Diagnostic<'a> {
    pub severity: Severity,
    pub op: Option<OpId>,
    pub loc: Option<Str<'a>>,
    pub message: String,
    pub notes: Vec<Diagnostic<'a>>,
}

impl<'a> Diagnostic<'a> {
    pub fn new(severity: Severity, message: impl Into<String>) -> Self {
        Self { severity, op: None, loc: None, message: message.into(), notes: Vec::new() }
    }

    pub fn at(mut self, op: OpId) -> Self {
        self.op = Some(op);
        self
    }

    pub fn note(mut self, n: Diagnostic<'a>) -> Self {
        self.notes.push(n);
        self
    }
}

impl fmt::Display for Diagnostic<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(loc) = &self.loc {
            write!(f, "{loc}: ")?;
        }
        write!(f, "{}: {}", self.severity, self.message)?;
        for n in &self.notes {
            write!(f, "\n{n}")?;
        }
        Ok(())
    }
}

/// The reports of a run, in the order they were made
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Diagnostics<'a> {
    list: Vec<Diagnostic<'a>>,
}

impl<'a> Diagnostics<'a> {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn push(&mut self, d: Diagnostic<'a>) {
        self.list.push(d);
    }

    pub fn error(&mut self, op: Option<OpId>, message: impl Into<String>) {
        self.list.push(Diagnostic { op, ..Diagnostic::new(Severity::Error, message) });
    }

    pub fn has_errors(&self) -> bool {
        self.list.iter().any(|d| d.severity == Severity::Error)
    }

    pub fn is_empty(&self) -> bool {
        self.list.is_empty()
    }

    pub fn len(&self) -> usize {
        self.list.len()
    }

    pub fn iter(&self) -> core::slice::Iter<'_, Diagnostic<'a>> {
        self.list.iter()
    }

    pub fn into_vec(self) -> Vec<Diagnostic<'a>> {
        self.list
    }
}

impl<'a> Extend<Diagnostic<'a>> for Diagnostics<'a> {
    fn extend<I: IntoIterator<Item = Diagnostic<'a>>>(&mut self, it: I) {
        self.list.extend(it);
    }
}
