pub mod dao;
mod handlers;

use crate::entities::address::AddressInfo;
use crate::entities::block_header::BlockHeader;
use crate::entities::transaction_details::TransactionDetails;
use crate::processor::psql::dao::PostgresDAO;
use dashcore_rpc::dashcore::{BlockHash, Network, Txid};
use dashcore_rpc::{Client, RpcApi};
use std::str::FromStr;

pub struct PSQLProcessor {
    dashcore_rpc: Client,
    dao: PostgresDAO,
    network: Network,
}

impl PSQLProcessor {
    pub fn new(dashcore_rpc: Client, network: Network) -> Self {
        PSQLProcessor {
            dashcore_rpc,
            dao: PostgresDAO::new(),
            network,
        }
    }

    pub async fn get_latest_block_height(&self) -> u32 {
        self.dao.get_latest_block_height().await.unwrap() as u32
    }

    pub fn fetch_block_count(&self) -> u32 {
        self.dashcore_rpc
            .get_block_count()
            .expect("cannot fetch block count")
    }

    pub fn fetch_block_hash_by_height(&self, block_height: u32) -> Result<String, String> {
        self.dashcore_rpc
            .get_block_hash(block_height)
            .map(|hash| hash.to_string())
            .map_err(|err| err.to_string())
    }

    pub fn fetch_block_header_by_hash(&self, block_hash: String) -> Result<BlockHeader, String> {
        self.dashcore_rpc
            .get_block_json(&BlockHash::from_str(block_hash.as_str()).unwrap())
            .map(|block| block.into())
            .map_err(|err| err.to_string())
    }

    pub fn fetch_block_by_height(&self, height: u32) -> Result<BlockHeader, String> {
        let hash = self.fetch_block_hash_by_height(height)?;
        self.fetch_block_header_by_hash(hash)
    }

    pub fn fetch_transaction_info_by_hash(
        &self,
        tx_hash: String,
        block_hash: Option<String>,
    ) -> Result<(TransactionDetails, Vec<AddressInfo>), String> {
        let block_hash = block_hash.map(|hash| BlockHash::from_str(&hash).unwrap());
        let tx = self
            .dashcore_rpc
            .get_raw_transaction_info(&Txid::from_str(&tx_hash).unwrap(), block_hash.as_ref())
            .map_err(|_| "cannot fetch transaction by hash")?;

        let transaction_details: TransactionDetails = tx.clone().into();

        let recipients: Vec<AddressInfo> = tx
            .clone()
            .vout
            .iter()
            .filter_map(|vout| {
                let script = vout.script_pub_key.script().unwrap();

                AddressInfo::from_script(&script, transaction_details.block_height, self.network)
            })
            .collect();

        Ok((transaction_details, recipients))
    }
}
