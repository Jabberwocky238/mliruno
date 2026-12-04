#![allow(dead_code)]

use std::fs;
use std::path::{Path, PathBuf};

pub struct Run {
    pub stem: String,
    pub args: Vec<String>,
}

pub struct Fixtures;

impl Fixtures {
    pub fn dir() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures")
    }

    pub fn runs() -> Vec<Run> {
        let mut out: Vec<Run> = fs::read_dir(Self::dir())
            .unwrap()
            .filter_map(|e| {
                let name = e.ok()?.file_name().into_string().ok()?;
                let stem = name.strip_suffix(".args")?.to_owned();
                let args = fs::read_to_string(Self::dir().join(&name)).ok()?.lines().map(str::to_owned).collect();
                Some(Run { stem, args })
            })
            .collect();
        out.sort_by(|a, b| a.stem.cmp(&b.stem));
        out
    }

    /// The workspace's upstream corpus (`tests/corpus`): `generic/` (mlir-opt's generic form of
    /// each upstream test file) and `spirv/` (the SPIR-V chunks that serialize)
    pub fn corpus() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/corpus")
    }

    /// The input of a run (`<name>.<k>`) or a Vulkan test (`<name>`): its own `.in.mlir`, or, where
    /// it is byte for byte the corpus's generic form of its file (scripts/fixtures.py keeps only
    /// the ones that differ), that. The corpus names a file without its leading `Dialect__`.
    pub fn input(stem: &str) -> PathBuf {
        let own = Self::dir().join(format!("{stem}.in.mlir"));
        if own.exists() {
            return own;
        }
        let name = stem.rsplit_once('.').filter(|(_, k)| k.bytes().all(|b| b.is_ascii_digit())).map_or(stem, |(name, _)| name);
        Self::corpus().join("generic").join(format!("{}.mlir", name.strip_prefix("Dialect__").unwrap_or(name)))
    }

    pub fn read(stem: &str, kind: &str) -> String {
        let path = if kind == "in" { Self::input(stem) } else { Self::dir().join(format!("{stem}.{kind}.mlir")) };
        fs::read_to_string(path).unwrap()
    }

    /// The chunks of `text`, but those that use the `test` dialect: mlir-opt's test ops have no
    /// structs, so they do not parse
    pub fn chunks(text: &str) -> Vec<&str> {
        text.split("\n// -----\n").filter(|c| !c.trim().is_empty() && !Self::uses_test_dialect(c)).collect()
    }

    /// Whether `chunk` names an op, type or attribute of the `test` dialect
    pub fn uses_test_dialect(chunk: &str) -> bool {
        chunk.match_indices("test.").any(|(at, _)| matches!(chunk[..at].chars().next_back(), None | Some(' ' | '\n' | '"' | '!' | '#' | '=' | '(' | '<')))
    }

    pub fn anon(s: &str) -> String {
        let name = |c: &char| c.is_ascii_alphanumeric() || matches!(c, '_' | '$' | '.' | '-');
        let mut out = String::new();
        let mut it = s.chars().peekable();
        while let Some(c) = it.next() {
            out.push(c);
            if matches!(c, '%' | '^') {
                out.push('_');
                while it.peek().is_some_and(name) {
                    it.next();
                }
            }
        }
        out
    }
}
