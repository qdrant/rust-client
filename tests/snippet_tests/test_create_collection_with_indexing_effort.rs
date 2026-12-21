
#[tokio::test]
async fn test_create_collection_with_indexing_effort() {
    async fn create_collection_with_indexing_effort() -> Result<(), Box<dyn std::error::Error>> {
        use qdrant_client::qdrant::{
            CreateCollectionBuilder, Distance, HnswConfigDiffBuilder, IndexingAlgorithm,
            IndexingEffort, VectorParamsBuilder,
        };
        use qdrant_client::Qdrant;

        let client = Qdrant::from_url("http://localhost:6334").build()?;

        client
            .create_collection(
                CreateCollectionBuilder::new("{collection_name}")
                    .vectors_config(VectorParamsBuilder::new(768, Distance::Cosine))
                    .hnsw_config(
                        HnswConfigDiffBuilder::default()
                            // `Auto` (default) or `Hnsw`
                            .indexing_algorithm(IndexingAlgorithm::Hnsw)
                            // Spend more time on graph quality; `ef_construct` is derived from it
                            .indexing_effort(IndexingEffort::High),
                    ),
            )
            .await?;
        Ok(())
    }
    let _ = create_collection_with_indexing_effort().await;
}
