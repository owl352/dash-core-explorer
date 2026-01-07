use deadpool_postgres::PoolError;
use tokio_postgres::Row;
use crate::processor::psql::dao::PostgresDAO;

impl PostgresDAO {
    pub async fn get_latest_block_height(&self) -> Result<u32, PoolError> {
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