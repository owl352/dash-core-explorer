use crate::entities::address::AddressInfo;
use crate::processor::psql::PSQLProcessor;
use deadpool_postgres::Transaction;
use itertools::Itertools;

impl PSQLProcessor {
    pub async fn handle_addresses(
        &self,
        addresses: Vec<AddressInfo>,
        sql_transaction: &Transaction<'_>,
    ) {
        let existing: Vec<String> = self
            .dao
            .get_exist_addresses(addresses.clone(), sql_transaction)
            .await
            .iter()
            .map(|address| address.address.clone())
            .collect();

        let difference: Vec<AddressInfo> = addresses
            .clone()
            .into_iter()
            .filter(|address| !existing.contains(&address.address))
            .unique_by(|addr| addr.address.clone())
            .collect();

        for address in difference {
            self.dao
                .insert_address_info(address, &sql_transaction)
                .await;
        }
    }
}
