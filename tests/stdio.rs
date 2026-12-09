use rmcp::{
    model::CallToolRequestParams,
    transport::{ConfigureCommandExt, TokioChildProcess},
    ServiceExt,
};

#[tokio::test]
async fn serves_eight_tools_over_stdio() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    let transport = TokioChildProcess::new(
        tokio::process::Command::new(env!("CARGO_BIN_EXE_cister-mcp")).configure(|c| {
            c.current_dir(dir.path());
        }),
    )?;
    let client = ().serve(transport).await?;

    let names: Vec<_> = client
        .list_all_tools()
        .await?
        .into_iter()
        .map(|t| t.name.to_string())
        .collect();
    assert_eq!(names.len(), 8);
    assert!(names.contains(&"cister_verify".to_string()));

    // no cister project in the tempdir yet
    let r = client
        .call_tool(CallToolRequestParams::new("cister_list"))
        .await?;
    assert_eq!(r.is_error, Some(true));

    let r = client
        .call_tool(CallToolRequestParams::new("cister_init"))
        .await?;
    assert_eq!(r.is_error, Some(false));

    client.cancel().await?;
    Ok(())
}
