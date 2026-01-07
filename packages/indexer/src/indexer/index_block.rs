use crate::indexer::Indexer;

impl Indexer {
    pub async fn index_block(&self, block_height: u32) -> Result<(), String> {
        let block = self.processor.fetch_block_by_height(block_height);

        println!(
            "block hash {} as height {} with {} transactions",
            block.header.block_hash().to_string(),
            block_height,
            block.txdata.len()
        );

        self.last_block_height.set(block_height);

        Ok(())
    }
}
