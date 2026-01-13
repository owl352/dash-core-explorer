use crate::entities::block_header::BlockHeader;
use crate::processor::psql::PSQLProcessor;

impl PSQLProcessor {
    pub async fn handle_block(&self, block: BlockHeader) -> Result<(), String> {
        let mut client = self.dao.connection_pool.get().await.unwrap();
        let sql_transaction = client.transaction().await.unwrap();

        self.dao.insert_block(block.clone(), &sql_transaction).await;

        self.handle_transactions(block.txs, block.hash, &sql_transaction)
            .await?;

        sql_transaction
            .commit()
            .await
            .map_err(|e| format!("Failed to commit transaction: {:?}", e))
    }
}
