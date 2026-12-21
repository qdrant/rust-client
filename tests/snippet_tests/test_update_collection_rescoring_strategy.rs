
#[tokio::test]
async fn test_update_collection_rescoring_strategy() {
    async fn update_collection_rescoring_strategy() -> Result<(), Box<dyn std::error::Error>> {
        use qdrant_client::qdrant::{RescoringStrategy, UpdateCollectionBuilder};
        use qdrant_client::Qdrant;

        let client = Qdrant::from_url("http://localhost:6334").build()?;

        // Rescore `oversampling` times each segment's own result count (pre-1.21 behavior)
        client
            .update_collection(
                UpdateCollectionBuilder::new("{collection_name}")
                    .rescoring_strategy(RescoringStrategy::RescoringBySegment),
            )
            .await?;

        // Also available on `CreateCollectionBuilder::rescoring_strategy`
        let info = client.collection_info("{collection_name}").await?;
        let _strategy = info.result.and_then(|r| r.config).map(|c| c.rescoring_strategy());
        Ok(())
    }
    let _ = update_collection_rescoring_strategy().await;
}
