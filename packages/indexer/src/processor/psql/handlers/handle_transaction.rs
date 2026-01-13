use crate::entities::address::AddressInfo;
use crate::entities::transaction_details::TransactionDetails;
use crate::processor::psql::PSQLProcessor;
use deadpool_postgres::Transaction;

impl PSQLProcessor {
    pub async fn handle_transactions(
        &self,
        transaction_hashes: Vec<String>,
        block_hash: String,
        sql_transaction: &Transaction<'_>,
    ) -> Result<(), String> {
        let txs: Vec<(TransactionDetails, Vec<AddressInfo>)> = transaction_hashes
            .iter()
            .map(|hash| self.fetch_transaction_info_by_hash(hash.clone(), Some(block_hash.clone())))
            .collect::<Result<Vec<(TransactionDetails, Vec<AddressInfo>)>, String>>()?;

        for (tx, addresses) in txs {
            self.handle_addresses(addresses, &sql_transaction).await;
            self.dao.insert_transaction(tx, &sql_transaction).await;
        }

        Ok(())
    }
}
