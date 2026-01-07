use tokio::time::Interval;
use crate::indexer::Indexer;

impl Indexer {
    pub async fn process_block(
        &self,
        last_block_height: u32,
        current_block_height: u32,
        interval: &mut Interval,
    ) {
        if last_block_height > current_block_height {
            for block_height in current_block_height + 1..last_block_height + 1 {
                loop {
                    let result = self.index_block(block_height.clone()).await;

                    match result {
                        Ok(_) => {
                            break;
                        }
                        Err(err) => println!("{:?}", err),
                    }

                    interval.tick().await;
                }
            }
        }
    }
}
