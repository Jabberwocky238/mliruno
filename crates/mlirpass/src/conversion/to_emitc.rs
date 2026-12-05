//! `convert-to-emitc` (upstream `ConvertToEmitC.cpp`): the emitc conversions of arith, func,
//! memref and scf (option `filter-dialects`: of those only) on one type conversion, `index` as
//! `size_t` where arith or scf is among them; each dialect's ops converted where they can be,
//! none of them illegal (option `lower-to-cpp`: func's for C++)

use alloc::format;
use alloc::vec::Vec;
use mlircontext::{Error, OpId, SSA};
use mlirformat::{arith, func, memref, scf};
use moremath::Executor;

use super::_emitc::EmitcTypes;
use super::arith_to_emitc::{self, ArithEmitcRegistry};
use super::func_to_emitc::{self, FuncEmitcRegistry};
use super::memref_to_emitc::{self, MemrefEmitcRegistry};
use super::scf_to_emitc::{self, ScfEmitcRegistry};
use crate::pass::{Options, Pass};
use crate::rewrite::{apply_type_conversion, InDialect, Selection, TypeConversion};

/// The dialects convert-to-emitc knows, in the order it converts them
const DIALECTS: [&str; 4] = ["arith", "func", "memref", "scf"];

fn run_on<'a, O: ArithEmitcRegistry<'a> + FuncEmitcRegistry<'a> + MemrefEmitcRegistry<'a> + ScfEmitcRegistry<'a> + mlirformat::Embed<func::FuncDialect<'a>> + mlirformat::Embed<scf::ScfDialect<'a>>, T: TypeConversion>(ssa: &mut SSA<'a, O>, op: OpId, dialects: &[&str], cpp: bool) -> Result<(), Error> {
    for d in DIALECTS.iter().filter(|d| dialects.contains(d)) {
        match *d {
            "arith" => apply_type_conversion::<O, _, (InDialect<arith::ArithDialect<'a>>, ()), ()>(ssa, op, &Selection::<'a, O, arith_to_emitc::PatternsOf<T>>::all())?,
            "func" if cpp => apply_type_conversion::<O, _, (InDialect<func::FuncDialect<'a>>, ()), ()>(ssa, op, &Selection::<'a, O, func_to_emitc::PatternsOf<true, T>>::all())?,
            "func" => apply_type_conversion::<O, _, (InDialect<func::FuncDialect<'a>>, ()), ()>(ssa, op, &Selection::<'a, O, func_to_emitc::PatternsOf<false, T>>::all())?,
            "memref" => apply_type_conversion::<O, _, (InDialect<memref::MemrefDialect<'a>>, ()), ()>(ssa, op, &Selection::<'a, O, memref_to_emitc::PatternsOf<T>>::all())?,
            _ => apply_type_conversion::<O, _, (InDialect<scf::ScfDialect<'a>>, ()), ()>(ssa, op, &Selection::<'a, O, scf_to_emitc::PatternsOf<T>>::all())?,
        }
    }
    Ok(())
}

/// `convert-to-emitc`, on any op: options `filter-dialects`, `lower-to-cpp`
pub struct ConvertToEmitc;

impl<'a, O: ArithEmitcRegistry<'a> + FuncEmitcRegistry<'a> + MemrefEmitcRegistry<'a> + ScfEmitcRegistry<'a> + mlirformat::Embed<func::FuncDialect<'a>> + mlirformat::Embed<scf::ScfDialect<'a>>, X: Executor + Sync> Pass<'a, O, X> for ConvertToEmitc {
    const NAME: &'static str = "convert-to-emitc";
    const OPTIONS: &'static [&'static str] = &["filter-dialects", "lower-to-cpp"];

    fn run(ssa: &mut SSA<'a, O>, op: OpId, options: &Options<'_>, _: &X) -> Result<(), Error> {
        let filter = options.list("filter-dialects");
        let dialects: Vec<&str> = if filter.is_empty() { DIALECTS.to_vec() } else { filter };
        if let Some(d) = dialects.iter().find(|d| !DIALECTS.contains(d)) {
            return Err(Error(format!("dialect does not implement ConvertToEmitCPatternInterface: {d}")));
        }
        let cpp = options.flag("lower-to-cpp", true)?;
        if dialects.iter().any(|d| *d == "arith" || *d == "scf") {
            run_on::<O, EmitcTypes<true, true>>(ssa, op, &dialects, cpp)
        } else {
            run_on::<O, EmitcTypes<false, true>>(ssa, op, &dialects, cpp)
        }
    }
}
