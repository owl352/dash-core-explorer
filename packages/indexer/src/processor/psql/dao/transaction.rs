use crate::entities::transaction_details::TransactionDetails;
use crate::processor::psql::dao::PostgresDAO;
use deadpool_postgres::{GenericClient, Transaction};

impl PostgresDAO {
    pub async fn insert_transaction(
        &self,
        transaction_details: TransactionDetails,
        sql_transaction: &Transaction<'_>,
    ) {
        let stmt = sql_transaction
            .prepare_cached(
                "INSERT INTO transactions (hash, type, block_height, amount) \
        VALUES ($1, $2, $3, $4)",
            )
            .await
            .unwrap();

        sql_transaction
            .execute(
                &stmt,
                &[
                    &transaction_details.hash,
                    &(transaction_details.transaction_type as i32),
                    &transaction_details.block_height,
                    &transaction_details.amount,
                ],
            )
            .await
            .unwrap();
    }
}
