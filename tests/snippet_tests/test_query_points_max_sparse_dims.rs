
#[tokio::test]
async fn test_query_points_max_sparse_dims() {
    async fn query_points_max_sparse_dims() -> Result<(), Box<dyn std::error::Error>> {
        use qdrant_client::qdrant::{QueryPointsBuilder, SearchParamsBuilder};
        use qdrant_client::Qdrant;

        let client = Qdrant::from_url("http://localhost:6334").build()?;

        // Approximate sparse search: keep only the 2 query dimensions with the largest weight
        client
            .query(
                QueryPointsBuilder::new("{collection_name}")
                    .query(vec![(1, 0.22), (42, 0.8), (7, 0.1)])
                    .using("sparse")
                    .params(SearchParamsBuilder::default().max_sparse_dims(2))
                    .limit(10),
            )
            .await?;
        Ok(())
    }
    let _ = query_points_max_sparse_dims().await;
}
