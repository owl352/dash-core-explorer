use crate::entities::address::AddressInfo;
use crate::processor::psql::dao::PostgresDAO;
use deadpool_postgres::Transaction;
use itertools::Itertools;

impl PostgresDAO {
    pub async fn insert_address_info(
        &self,
        address_info: AddressInfo,
        sql_transaction: &Transaction<'_>,
    ) {
        let stmt = sql_transaction
            .prepare_cached(
                "INSERT INTO addresses (address, creation_height) \
        VALUES ($1, $2)",
            )
            .await
            .unwrap();

        sql_transaction
            .execute(
                &stmt,
                &[&address_info.address, &address_info.creation_height],
            )
            .await
            .unwrap();
    }

    pub async fn get_exist_addresses(
        &self,
        address_infos: Vec<AddressInfo>,
        sql_transaction: &Transaction<'_>,
    ) -> Vec<AddressInfo> {
        let stmt = sql_transaction
            .prepare_cached(
                "SELECT address, creation_height \
        FROM addresses WHERE address = ANY($1)",
            )
            .await
            .unwrap();

        let addresses: Vec<String> = address_infos
            .iter()
            .map(|a| a.address.clone())
            .unique()
            .collect();

        let rows = sql_transaction.query(&stmt, &[&addresses]).await.unwrap();

        rows.iter().map(|row| row.clone().into()).collect()
    }
}
