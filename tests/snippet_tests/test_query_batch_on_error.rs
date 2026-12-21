
#[tokio::test]
async fn test_query_batch_on_error() {
    async fn query_batch_on_error() -> Result<(), Box<dyn std::error::Error>> {
        use qdrant_client::qdrant::{
            BatchErrorMode, PointId, Query, QueryBatchPointsBuilder, QueryPointsBuilder,
            RecommendInputBuilder,
        };
        use qdrant_client::Qdrant;

        let client = Qdrant::from_url("http://localhost:6334").build()?;

        let searches = vec![
            QueryPointsBuilder::new("{collection_name}")
                .query(vec![0.01, 0.45, 0.67])
                .using("dense")
                .build(),
            QueryPointsBuilder::new("{collection_name}")
                .query(Query::new_recommend(
                    RecommendInputBuilder::default().add_positive(PointId::from(404)),
                ))
                .using("dense")
                .build(),
        ];

        // A failing query (e.g. a missing example point) no longer fails the whole batch
        let response = client
            .query_batch(
                QueryBatchPointsBuilder::new("{collection_name}", searches)
                    .on_error(BatchErrorMode::FailQuery),
            )
            .await?;

        for batch_result in response.result {
            match batch_result.error {
                Some(error) => println!("{:?}: {}", error.code(), error.message),
                None => println!("{} points", batch_result.result.len()),
            }
        }
        Ok(())
    }
    let _ = query_batch_on_error().await;
}
