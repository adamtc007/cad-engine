//! Build a `.cad` file's first COUNT items on Fusion, through the emitter and
//! the worker, and print Fusion's report: the session's per-step probes of
//! T5.4 (dispatch T5, "Un-parked"). No gate runs it, and it refuses without
//! `CAD_FUSION=1`.
//!
//!     CAD_FUSION=1 cargo run -p cad-fusion --example build -- FILE [COUNT]

use std::error::Error;
use std::time::Duration;

use cad_fusion::api::{Worker, body_script, port_file, sheets_not_emitted};
use cad_lower::api::lower::lower_prefix;
use cad_vocab::api::{check::check, lexicon::Lexicon};

fn main() -> Result<(), Box<dyn Error>> {
    if std::env::var("CAD_FUSION").as_deref() != Ok("1") {
        return Err("CAD_FUSION is not 1".into());
    }
    let mut args = std::env::args().skip(1);
    let path = args.next().ok_or("usage: build FILE [COUNT]")?;
    let count = args.next().map_or(Ok(usize::MAX), |c| c.parse::<usize>())?;
    let source = std::fs::read_to_string(&path)?;
    let mut lexicon = Lexicon::base().map_err(|e| format!("{e:?}"))?;
    let base = std::path::Path::new(&path)
        .parent()
        .ok_or("the design has no directory")?;
    for (file, _) in check(&source, &lexicon).libraries().to_vec() {
        let text = std::fs::read_to_string(base.join(&file))?;
        lexicon.add_library(file, text);
    }
    let r = check(&source, &lexicon);
    if !r.is_clean() {
        return Err(format!("{:?}", r.problems()).into());
    }
    let count = count.min(r.program().items().len());
    let body = lower_prefix(r.board(), r.program(), count).map_err(|e| format!("{e:?}"))?;
    let out = std::env::current_dir()?.join("target/fusion-out/build");
    std::fs::create_dir_all(&out)?;
    for sheet in sheets_not_emitted(&body) {
        println!("{sheet}");
    }
    let script = body_script(&body, &out)?;
    let mut worker = Worker::new(port_file());
    let reply = worker.send(&script, Duration::from_secs(120))?;
    print!("{}", reply.stdout());
    eprint!("{}", reply.stderr());
    eprintln!(
        "fusion {} ok {} seconds {} resent {}",
        reply.fusion(),
        reply.ok(),
        reply.seconds(),
        worker.resent()
    );
    match reply.error() {
        Some(e) => Err(e.to_string().into()),
        None => Ok(()),
    }
}
