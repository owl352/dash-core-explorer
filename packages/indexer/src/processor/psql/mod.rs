mod dao;

use crate::processor::psql::dao::PostgresDAO;
use dashcore_rpc::dashcore::{Block, BlockHash};
use dashcore_rpc::{Client, RpcApi};
use std::str::FromStr;

pub struct PSQLProcessor {
    dashcore_rpc: Client,
    dao: PostgresDAO,
}

impl PSQLProcessor {
    pub fn new(dashcore_rpc: Client) -> Self {
        PSQLProcessor {
            dashcore_rpc,
            dao: PostgresDAO::new(),
        }
    }

    pub async fn get_latest_block_height(&self) -> u32 {
        self.dao.get_latest_block_height().await.unwrap()
    }

    pub fn fetch_block_count(&self) -> u32 {
        self.dashcore_rpc
            .get_block_count()
            .expect("cannot fetch block count")
    }

    pub fn fetch_block_hash_by_height(&self, block_height: u32) -> String {
        self.dashcore_rpc
            .get_block_hash(block_height)
            .expect("cannot fetch block hash by height")
            .to_string()
    }

    pub fn fetch_block_header_by_hash(&self, block_hash: String) -> Block {
        self.dashcore_rpc
            .get_block(&BlockHash::from_str(block_hash.as_str()).unwrap())
            .expect("cannot fetch block by hash")
    }

    pub fn fetch_block_by_height(&self, height: u32) -> Block {
        let hash = self.fetch_block_hash_by_height(height);
        self.fetch_block_header_by_hash(hash)
    }
}
