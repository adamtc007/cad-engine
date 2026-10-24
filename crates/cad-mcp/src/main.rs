//! `cad-mcp`: the MCP server, speaking JSON-RPC over stdio; and `cad-mcp demo
//! <name>|all`, a demo run headless from a release (cad-core-006 ruling 9).

use rmcp::ServiceExt;

mod demo;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Some((first, rest)) = args.split_first()
        && first == "demo"
    {
        // the build runs here, before any server: blocking is the point
        std::process::exit(demo::run(rest));
    }
    let service = cad_mcp::api::CadServer::new()
        .serve(rmcp::transport::stdio())
        .await?;
    service.waiting().await?;
    Ok(())
}
