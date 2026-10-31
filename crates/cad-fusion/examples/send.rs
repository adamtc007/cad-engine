//! Send a script through the worker and print the add-in's reply: the
//! session's per-step probes of T5.4 (dispatch T5, "Un-parked"), by the
//! engine's end of the socket. No gate runs it, and it refuses without
//! `CAD_FUSION=1`, so a build of it reaches nothing.
//!
//!     CAD_FUSION=1 cargo run -p cad-fusion --example send -- SCRIPT [TIMEOUT]

use std::error::Error;
use std::time::Duration;

use cad_fusion::api::{Worker, port_file};

fn main() -> Result<(), Box<dyn Error>> {
    if std::env::var("CAD_FUSION").as_deref() != Ok("1") {
        return Err("CAD_FUSION is not 1".into());
    }
    let mut args = std::env::args().skip(1);
    let path = args.next().ok_or("usage: send SCRIPT [TIMEOUT]")?;
    let timeout = args.next().map_or(Ok(300.0), |t| t.parse::<f64>())?;
    let script = std::fs::read_to_string(path)?;
    let mut worker = Worker::new(port_file());
    let reply = worker.send(&script, Duration::from_secs_f64(timeout))?;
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
