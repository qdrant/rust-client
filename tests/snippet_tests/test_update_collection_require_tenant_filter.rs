
#[tokio::test]
async fn test_update_collection_require_tenant_filter() {
    async fn update_collection_require_tenant_filter() -> Result<(), Box<dyn std::error::Error>> {
        use qdrant_client::qdrant::{StrictModeConfigBuilder, UpdateCollectionBuilder};
        use qdrant_client::Qdrant;

        let client = Qdrant::from_url("http://localhost:6334").build()?;

        // Reads must then filter on a tenant key (payload index with `is_tenant: true`)
        client
            .update_collection(
                UpdateCollectionBuilder::new("{collection_name}").strict_mode_config(
                    StrictModeConfigBuilder::default()
                        .enabled(true)
                        .require_tenant_filter(true),
                ),
            )
            .await?;
        Ok(())
    }
    let _ = update_collection_require_tenant_filter().await;
}
