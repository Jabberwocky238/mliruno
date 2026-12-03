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

    fn one(&self, tds: &[PathBuf]) -> Result<Vec<String>, String> {
        let records = match &self.json {
            Some(path) => Records::from_json(&std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?, &tds[0]),
            None => Records::parse(tds, &self.includes),
        }
        .map_err(|e| e.to_string())?;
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
                std::fs::write(&path, d.render(&source, params)).map_err(|e| format!("writing {}: {e}", path.display()))?;
                let generic = d.ops.iter().filter(|o| o.format.is_none()).count();
                Ok(format!("{}: {} ops ({} custom form, {generic} generic only)", path.display(), d.ops.len(), d.ops.len() - generic))
            })
            .collect()
    }
}
