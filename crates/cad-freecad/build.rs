//! The GUI renderer's tests run only where the FreeCAD GUI may be started:
//! `FREECAD_GUI` set (to anything, or to the GUI binary) turns on the
//! `freecad_gui` cfg, and without it those tests are `#[ignore]`.
fn main() {
    println!("cargo::rustc-check-cfg=cfg(freecad_gui)");
    println!("cargo::rerun-if-env-changed=FREECAD_GUI");
    if std::env::var_os("FREECAD_GUI").is_some() {
        println!("cargo::rustc-cfg=freecad_gui");
    }
}
