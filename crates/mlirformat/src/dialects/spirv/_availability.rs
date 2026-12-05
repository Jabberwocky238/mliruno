//! SPIR-V's enums as llvm-project 23.1.5's SPIR-V ODS gives them: each case's value, its
//! availability (the versions, extensions and capabilities it needs) and the capabilities a
//! capability implies; the tables are `_availability_tables.rs`, read by the functions here

use alloc::string::String;
use alloc::vec::Vec;

use super::_availability_tables::{ENUMS, ENUM_ATTRS};

/// What a case needs: versions (`min` / `max`, minor of 1.x) and alternatives of extensions and
/// of capabilities (each inner slice: any one of)
pub(super) struct Avail<'t> {
    pub(super) min: Option<u8>,
    pub(super) max: Option<u8>,
    pub(super) exts: &'t [&'t [&'t str]],
    pub(super) caps: &'t [&'t [&'t str]],
}

pub(super) struct Case<'t> {
    pub(super) name: &'t str,
    pub(super) value: u32,
    pub(super) avail: Avail<'t>,
    pub(super) implies: &'t [&'t str],
}

pub(super) struct EnumSpec<'t> {
    pub(super) class: &'t str,
    pub(super) bits: bool,
    pub(super) cases: &'t [Case<'t>],
}

/// What a SPIR-V enum case needs to be available
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Availability<'t> {
    /// The first SPIR-V version (1.x: its minor) it is in
    pub min_version: Option<u8>,
    /// The last version it is in
    pub max_version: Option<u8>,
    /// Extensions it needs: every inner list met by one of it
    pub extensions: &'t [&'t [&'t str]],
    /// Capabilities it needs: every inner list met by one of it
    pub capabilities: &'t [&'t [&'t str]],
}

fn spec(kind: &str) -> Option<&EnumSpec<'_>> {
    ENUMS.iter().find(|e| e.class == kind)
}

fn case<'t>(kind: &str, name: &str) -> Option<&'t Case<'t>> {
    ENUMS.iter().find(|e| e.class == kind)?.cases.iter().find(|c| c.name == name.trim())
}

/// The value of case `case` of enum `kind` (its class name, `StorageClass`); for a bit enum
/// `case` may be cases joined by `|`
pub fn enum_value(kind: &str, case_name: &str) -> Option<u32> {
    let e = spec(kind)?;
    let one = |n: &str| e.cases.iter().find(|c| c.name == n.trim()).map(|c| c.value);
    if e.bits {
        case_name.split('|').try_fold(0, |acc, n| Some(acc | one(n)?))
    } else {
        one(case_name)
    }
}

/// `value` of enum `kind` as MLIR writes it: its case, for a bit enum its cases joined by `|`
pub fn enum_text(kind: &str, value: u32) -> Option<String> {
    let e = spec(kind)?;
    if e.bits && value == 0 {
        return e.cases.iter().find(|c| c.value == 0).map(|c| String::from(c.name));
    }
    let cases: Vec<&Case<'_>> = if e.bits { (0..32).filter(|b| value & (1 << b) != 0).filter_map(|b| e.cases.iter().find(|c| c.value == 1 << b)).collect() } else { e.cases.iter().filter(|c| c.value == value).take(1).collect() };
    let covered = cases.iter().fold(0, |acc, c| acc | c.value);
    (!cases.is_empty() && (!e.bits || covered == value)).then(|| cases.iter().map(|c| c.name).collect::<Vec<_>>().join("|"))
}

/// What case `case` of enum `kind` needs (`None`: no such case)
pub fn availability<'t>(kind: &str, case_name: &str) -> Option<Availability<'t>> {
    let c = case(kind, case_name)?;
    Some(Availability { min_version: c.avail.min, max_version: c.avail.max, extensions: c.avail.exts, capabilities: c.avail.caps })
}

/// The capabilities capability `cap` implies directly (empty for an unknown one)
pub fn implied_capabilities<'t>(cap: &str) -> &'t [&'t str] {
    case("Capability", cap).map_or(&[], |c| c.implies)
}

/// The enum class the `#spirv.<mnemonic>` attribute carries (`storage_class`: `StorageClass`)
pub fn enum_class<'t>(mnemonic: &str) -> Option<&'t str> {
    ENUM_ATTRS.iter().find(|(m, _)| *m == mnemonic).map(|(_, c)| *c)
}

/// The mnemonic of the `#spirv.<mnemonic>` attribute carrying enum `kind`
pub fn enum_mnemonic<'t>(kind: &str) -> Option<&'t str> {
    ENUM_ATTRS.iter().find(|(_, c)| *c == kind).map(|(m, _)| *m)
}
