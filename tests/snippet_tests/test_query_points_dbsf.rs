
#[tokio::test]
async fn test_query_points_dbsf() {
    async fn query_points_dbsf() -> Result<(), Box<dyn std::error::Error>> {
        use qdrant_client::qdrant::{DbsfBuilder, PrefetchQueryBuilder, Query, QueryPointsBuilder};
        use qdrant_client::Qdrant;

        let client = Qdrant::from_url("http://localhost:6334").build()?;

        // Distribution-based score fusion, the dense prefetch weighs 3 times the sparse one
        client
            .query(
                QueryPointsBuilder::new("{collection_name}")
                    .add_prefetch(
                        PrefetchQueryBuilder::default()
                            .query(vec![(1, 0.22), (42, 0.8)])
                            .using("sparse")
                            .limit(20u64),
                    )
                    .add_prefetch(
                        PrefetchQueryBuilder::default()
                            .query(vec![0.01, 0.45, 0.67])
                            .using("dense")
                            .limit(20u64),
                    )
                    .query(Query::new_dbsf(DbsfBuilder::with_weights(vec![1.0, 3.0]))),
            )
            .await?;
        Ok(())
    }
    let _ = query_points_dbsf().await;
}
