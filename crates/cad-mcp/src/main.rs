//! `cad-mcp`: the MCP server, speaking JSON-RPC over stdio; `cad-mcp demo
//! <name>|all`, a demo run headless from a release (cad-core-006 ruling 9);
//! and `cad-mcp render <design> --sheet <name> --out <path>`, a sheet drawn
//! as SVG and PDF by the GUI's renderer (T6.7); and `cad-mcp inspect
//! <file.step>`, what cad-inspect reads of a STEP file, as JSON (T7.5).

use rmcp::ServiceExt;

mod demo;
mod render;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Some((first, rest)) = args.split_first()
        && first == "demo"
    {
        // the build runs here, before any server: blocking is the point
        std::process::exit(demo::run(rest));
    }
    if let Some((first, rest)) = args.split_first()
        && first == "render"
    {
        std::process::exit(render::run(rest));
    }
    if let Some((first, rest)) = args.split_first()
        && first == "inspect"
    {
        std::process::exit(cad_mcp::api::inspect_cli(rest));
    }
    let service = cad_mcp::api::CadServer::new()
        .serve(cad_mcp::api::stdio_transport())
        .await?;
    service.waiting().await?;
    Ok(())
}
