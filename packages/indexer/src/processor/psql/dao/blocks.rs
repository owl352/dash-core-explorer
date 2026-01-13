use crate::entities::block_header::BlockHeader;
use crate::processor::psql::dao::PostgresDAO;
use deadpool_postgres::{PoolError, Transaction};
use std::time::SystemTime;
use tokio_postgres::Row;

impl PostgresDAO {
    pub async fn insert_block(&self, block: BlockHeader, sql_transaction: &Transaction<'_>) {
        let stmt = sql_transaction
            .prepare_cached(
                "INSERT INTO blocks (height, hash, version, timestamp, \
            block_size, txs_count, fee, credit_pool_balance)\
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8) RETURNING hash;",
            )
            .await
            .unwrap();

        let txs_count = block.txs.len() as i32;

        sql_transaction
            .execute(
                &stmt,
                &[
                    &block.height,
                    &block.hash,
                    &block.version,
                    &SystemTime::from(block.time),
                    &block.size,
                    &txs_count,
                    &0i64,
                    &block.credit_pool_balance,
                ],
            )
            .await
            .unwrap();
    }

    pub async fn get_latest_block_height(&self) -> Result<i32, PoolError> {
        let client = self.connection_pool.get().await?;

        let stmt = client
            .prepare_cached("SELECT height FROM blocks order by height desc limit 1")
            .await
            .unwrap();

        let rows: Vec<Row> = client.query(&stmt, &[]).await.unwrap();

        let height = rows.first();

        match height {
            Some(row) => Ok(row.get(0)),
            None => Ok(0),
        }
    }
}
