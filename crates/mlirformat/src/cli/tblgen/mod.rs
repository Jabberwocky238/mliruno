mod interfaces;
mod records;
mod td;

use std::path::PathBuf;

use records::Records;

#[derive(clap::Args)]
pub struct Args {
    #[arg(required = true)]
    td: Vec<PathBuf>,
    #[arg(short = 'I', long = "include")]
    includes: Vec<PathBuf>,
    #[arg(short, long, default_value = ".")]
    out: PathBuf,
    #[arg(long)]
    json: Option<PathBuf>,
    #[arg(long)]
    dump_json: bool,
    #[arg(long)]
    dialect: Option<String>,
    /// Writes a trait for each op interface of the `.td` files, `<out>/<file>.gen.rs` each
    #[arg(long)]
    interfaces: bool,
    #[arg(long = "params", value_name = "NS=PATH")]
    params: Vec<String>,
    /// A file of hand-written op structs (`#[mlir::op("name")] pub struct X`): an op of the
    /// name is not generated, and the dialect lists `super::<file>::X` for it
    #[arg(long = "hand", value_name = "FILE")]
    hand: Vec<PathBuf>,
    /// A `custom<NAME>` directive the dialect's plugin registers (`MlirOpt::directive`): the ops
    /// whose formats name it get their custom form
    #[arg(long = "directive", value_name = "NAME")]
    directive: Vec<String>,
}

impl Args {
    pub fn run(self) -> Result<(), String> {
        if let Some(bad) = self.params.iter().find(|p| !p.contains('=')) {
            return Err(format!("--params `{bad}`: expected `<namespace>=<path>`"));
        }
        if self.json.is_some() && self.td.len() != 1 {
            return Err("--json reads the records of exactly one `.td` file".into());
        }
        if self.dump_json {
            let [td] = self.td.as_slice() else { return Err("--dump-json takes exactly one `.td` file".into()) };
            print!("{}", td::dump_json(core::slice::from_ref(td), &self.includes).map_err(|e| e.to_string())?);
            return Ok(());
        }
        if self.interfaces {
            return interfaces::run(&self.td, &self.includes, &self.out).map(|lines| lines.iter().for_each(|l| println!("{l}")));
        }
        if self.dialect.is_some() {
            return self.one(&self.td).map(|lines| lines.iter().for_each(|l| println!("{l}")));
        }
        let reports: Vec<Result<Vec<String>, String>> = std::thread::scope(|s| {
            let workers: Vec<_> = self.td.iter().map(|td| s.spawn(|| self.one(core::slice::from_ref(td)))).collect();
            workers.into_iter().map(|w| w.join().unwrap_or_else(|_| Err("generator thread panicked".into()))).collect()
        });
        let mut failed = Vec::new();
        for (td, report) in self.td.iter().zip(reports) {
            match report {
                Ok(lines) => lines.iter().for_each(|l| println!("{l}")),
                Err(e) => failed.push(format!("{}: {e}", td.display())),
            }
        }
        if failed.is_empty() { Ok(()) } else { Err(failed.join("\n")) }
    }

    /// The hand-written op structs of the `--hand` files: an op's name to the struct's path.
    /// A struct is `#[mlir::op("name")] pub struct X`, or `X = "name"` a macro of the file
    /// expands to one; a file the file `include!`s is read as part of it.
    fn hand_ops(&self) -> Result<std::collections::BTreeMap<String, String>, String> {
        let mut out = std::collections::BTreeMap::new();
        for file in &self.hand {
            let module = file.file_stem().map(|s| s.to_string_lossy().into_owned()).ok_or_else(|| format!("{}: no file name", file.display()))?;
            let mut files = vec![file.clone()];
            while let Some(file) = files.pop() {
                let text = std::fs::read_to_string(&file).map_err(|e| format!("{}: {e}", file.display()))?;
                let mut rest = text.as_str();
                while let Some(at) = rest.find("#[mlir::op(\"") {
                    rest = &rest[at + 12..];
                    let name = rest.split('"').next().unwrap_or_default().to_string();
                    let Some(s) = rest.find("pub struct ") else { return Err(format!("{}: `{name}` has no struct", file.display())) };
                    rest = &rest[s + 11..];
                    let ident: String = rest.chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect();
                    out.insert(name, format!("super::{module}::{ident}"));
                }
                for line in text.lines().map(str::trim) {
                    if let Some(inc) = line.strip_prefix("include!(\"").and_then(|l| l.split('"').next()) {
                        files.push(file.with_file_name(inc));
                    }
                    let Some((ident, value)) = line.split_once(" = \"") else { continue };
                    let name = value.split('"').next().unwrap_or_default();
                    let is_ident = ident.starts_with(|c: char| c.is_ascii_uppercase()) && ident.chars().all(|c| c.is_alphanumeric() || c == '_');
                    if is_ident && name.contains('.') && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '.') {
                        out.insert(name.to_string(), format!("super::{module}::{ident}"));
                    }
                }
            }
        }
        Ok(out)
    }

    fn one(&self, tds: &[PathBuf]) -> Result<Vec<String>, String> {
        let records = match &self.json {
            Some(path) => Records::from_json(&std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?, &tds[0]),
            None => Records::parse(tds, &self.includes),
        }
        .map_err(|e| e.to_string())?;
        let mut records = records;
        records.directives = self.directive.clone();
        let hand = self.hand_ops()?;
        let source = tds.iter().filter_map(|td| td.file_name()).map(|f| f.to_string_lossy()).collect::<Vec<_>>().join("`, `");
        let dialects: Vec<_> = records.dialects(self.dialect.as_deref()).into_iter().filter(|d| !d.ops.is_empty()).collect();
        if dialects.is_empty() {
            return Err("no dialect with ops defined in it".into());
        }
        dialects
            .iter()
            .map(|d| {
                let path = self.out.join(d.file_name());
                let params = self.params.iter().find_map(|p| p.split_once('=').filter(|(ns, _)| *ns == d.name).map(|(_, path)| path));
                std::fs::write(&path, d.render(&source, params, &hand)).map_err(|e| format!("writing {}: {e}", path.display()))?;
                let ops: Vec<_> = d.ops.iter().filter(|o| !hand.contains_key(&o.name)).collect();
                let generic = ops.iter().filter(|o| o.format.is_none()).count();
                let by_hand = d.ops.len() - ops.len();
                Ok(format!("{}: {} ops ({} custom form, {generic} generic only, {by_hand} by hand)", path.display(), ops.len(), ops.len() - generic))
            })
            .collect()
    }
}
