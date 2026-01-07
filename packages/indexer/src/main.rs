mod indexer;
mod processor;

use dotenv::dotenv;
use crate::indexer::Indexer;

#[tokio::main]
async fn main() {
    dotenv().ok();

    let indexer = Indexer::new().await;

    indexer.start().await;
}