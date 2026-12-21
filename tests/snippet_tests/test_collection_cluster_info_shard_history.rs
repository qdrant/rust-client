
#[tokio::test]
async fn test_collection_cluster_info_shard_history() {
    async fn collection_cluster_info_shard_history() -> Result<(), Box<dyn std::error::Error>> {
        use qdrant_client::Qdrant;

        let client = Qdrant::from_url("http://localhost:6334").build()?;

        let cluster_info = client.collection_cluster_info("{collection_name}").await?;
        for shard in cluster_info.local_shards {
            if let Some(history) = shard.history {
                println!("shard {} at version {}", shard.shard_id, history.version);
                for generation in history.generations {
                    println!("  generation {} starts at {}", generation.id, generation.start);
                }
            }
        }
        Ok(())
    }
    let _ = collection_cluster_info_shard_history().await;
}
