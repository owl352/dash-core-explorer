mod entities;
mod enums;
mod indexer;
mod processor;

use crate::indexer::Indexer;
use crate::processor::psql::dao::PostgresDAO;
use dotenv::dotenv;
use std::env;
use std::ops::DerefMut;

#[tokio::main]
async fn main() -> Result<(), String> {
    dotenv().ok();

    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        let indexer = Indexer::new().await;

        indexer.start().await;
    } else {
        let arg = args.get(1).unwrap();

        match arg.as_str() {
            "migrate" => {
                let dao = PostgresDAO::new();

                let migrations =
                    refinery::load_sql_migrations("migrations").map_err(|err| err.to_string())?;
                let mut conn = dao.connection_pool.get().await.unwrap();
                let client = conn.deref_mut().deref_mut();
                let runner = refinery::Runner::new(&migrations);

                let report = runner
                    .run_async(client)
                    .await
                    .map_err(|err| err.to_string())?;

                println!("{:?}", report)
            }
            _ => panic!("Invalid argument"),
        }
    }

    Ok(())
}
