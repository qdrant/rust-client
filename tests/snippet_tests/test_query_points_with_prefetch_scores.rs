
#[tokio::test]
async fn test_query_points_with_prefetch_scores() {
    async fn query_points_with_prefetch_scores() -> Result<(), Box<dyn std::error::Error>> {
        use qdrant_client::qdrant::prefetch_result::Kind;
        use qdrant_client::qdrant::{Fusion, PrefetchQueryBuilder, QueryPointsBuilder};
        use qdrant_client::Qdrant;

        let client = Qdrant::from_url("http://localhost:6334").build()?;

        let response = client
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
                    .query(Fusion::Rrf)
                    .with_prefetch_scores(true),
            )
            .await?;

        for point in response.result {
            // Element `i` belongs to prefetch `i` of the request
            for (i, prefetch) in point.prefetch.iter().enumerate() {
                match prefetch.kind {
                    Some(Kind::Score(score)) => println!("prefetch {i}: score {score}"),
                    Some(Kind::Unscored(_)) => println!("prefetch {i}: found, no score"),
                    None => println!("prefetch {i}: not found"),
                }
            }
        }
        Ok(())
    }
    let _ = query_points_with_prefetch_scores().await;
}
