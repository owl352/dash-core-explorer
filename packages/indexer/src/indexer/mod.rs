mod process_block;
mod index_block;

use std::cell::Cell;
use std::env;
use std::time::Duration;
use dashcore_rpc::{Auth, Client};
use tokio::time;
use crate::processor::psql::PSQLProcessor;

pub struct Indexer {
    processor: PSQLProcessor,
    last_block_height: Cell<u32>,
    txs_to_skip: Vec<String>,
}

impl Indexer {
    pub async fn new() -> Indexer {
        let core_rpc_host: String = env::var("CORE_RPC_HOST")
            .expect("You've not set the CORE_RPC_HOST")
            .parse()
            .expect("Failed to parse CORE_RPC_HOST env");
        let core_rpc_port: String = env::var("CORE_RPC_PORT")
            .expect("You've not set the CORE_RPC_PORT")
            .parse()
            .expect("Failed to parse CORE_RPC_PORT env");
        let core_rpc_user: String = env::var("CORE_RPC_USER")
            .expect("You've not set the CORE_RPC_USER")
            .parse()
            .expect("Failed to parse CORE_RPC_USER env");
        let core_rpc_password: String = env::var("CORE_RPC_PASSWORD")
            .expect("You've not set the CORE_RPC_PASSWORD")
            .parse()
            .expect("Failed to parse CORE_RPC_PASSWORD env");

        let dashcore_rpc = Client::new(
            &format!("{}:{}", core_rpc_host, &core_rpc_port),
            Auth::UserPass(core_rpc_user, core_rpc_password),
        ).unwrap();

        let processor = PSQLProcessor::new(dashcore_rpc);

        let txs_to_skip_str = env::var("TXS_TO_SKIP").unwrap_or(String::from(""));

        let txs_to_skip = txs_to_skip_str
            .split(",")
            .map(|s| String::from(s).to_lowercase())
            .collect::<Vec<String>>();

        let start_height = processor.get_latest_block_height().await;

        Indexer {
            processor,
            last_block_height: Cell::new(start_height),
            txs_to_skip,
        }
    }

    pub async fn start(&self) {
        println!("Transactions for skip: [{}]", self.txs_to_skip.join(", "));
        println!("Indexer loop started");

        let mut interval = time::interval(Duration::from_millis(1000));

        loop {
            interval.tick().await;

            let last_block_height = self.processor.fetch_block_count();

            let current_block_height: u32 = self.last_block_height.get();

            self.process_block(last_block_height, current_block_height, &mut interval)
                .await;
        }
    }
}