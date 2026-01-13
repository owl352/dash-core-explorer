use crate::indexer::Indexer;

impl Indexer {
    pub async fn index_block(&self, block_height: u32) -> Result<(), String> {
        let block = self.processor.fetch_block_by_height(block_height)?;

        println!(
            "Processing block ({} height) with {} transactions",
            block_height,
            block.txs.len()
        );
        println!("Transactions: {}", block.txs.join(", "));

        self.processor.handle_block(block).await?;

        self.last_block_height.set(block_height);

        Ok(())
    }
}
