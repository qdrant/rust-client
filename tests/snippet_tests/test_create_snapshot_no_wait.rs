
#[tokio::test]
async fn test_create_snapshot_no_wait() {
    async fn create_snapshot_no_wait() -> Result<(), Box<dyn std::error::Error>> {
        use qdrant_client::qdrant::{
            CreateFullSnapshotRequestBuilder, CreateSnapshotRequestBuilder,
            DeleteFullSnapshotRequestBuilder, DeleteSnapshotRequestBuilder,
        };
        use qdrant_client::Qdrant;

        let client = Qdrant::from_url("http://localhost:6334").build()?;

        // Create the snapshot in the background; the response has no snapshot description
        client
            .create_snapshot(CreateSnapshotRequestBuilder::new("{collection_name}").wait(false))
            .await?;

        client
            .delete_snapshot(
                DeleteSnapshotRequestBuilder::new("{collection_name}", "{snapshot_name}")
                    .wait(false),
            )
            .await?;

        // Same for full snapshots
        client
            .create_full_snapshot_with_options(CreateFullSnapshotRequestBuilder::new().wait(false))
            .await?;

        client
            .delete_full_snapshot(DeleteFullSnapshotRequestBuilder::new("{snapshot_name}").wait(false))
            .await?;
        Ok(())
    }
    let _ = create_snapshot_no_wait().await;
}
