
#[tokio::test]
async fn test_query_hardware_usage() {
    async fn query_hardware_usage() -> Result<(), Box<dyn std::error::Error>> {
        use qdrant_client::qdrant::QueryPointsBuilder;
        use qdrant_client::Qdrant;

        let client = Qdrant::from_url("http://localhost:6334").build()?;

        let response = client
            .query(
                QueryPointsBuilder::new("{collection_name}")
                    .query(vec![0.01, 0.45, 0.67])
                    .using("dense"),
            )
            .await?;

        // Reported when hardware reporting is enabled on the server.
        // All counters are optional; unset means "not reported".
        if let Some(hardware) = response.usage.and_then(|usage| usage.hardware) {
            println!("cpu: {}", hardware.cpu.unwrap_or_default());
            println!("vector io read: {}", hardware.vector_io_read.unwrap_or_default());
            println!("remote cached read: {:?}", hardware.remote_io_cached_read);
            println!("remote non-cached read: {:?}", hardware.remote_io_non_cached_read);
        }
        Ok(())
    }
    let _ = query_hardware_usage().await;
}
