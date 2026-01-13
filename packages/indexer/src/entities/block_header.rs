use chrono::{DateTime, Utc};
use dashcore_rpc::jsonrpc::serde_json::Value;

#[derive(Clone)]
pub struct BlockHeader {
    pub hash: String,
    pub height: i32,
    pub time: DateTime<Utc>,
    pub version: i32,
    pub txs: Vec<String>,
    pub size: i32,
    pub credit_pool_balance: Option<i64>,
}

impl From<Value> for BlockHeader {
    fn from(json: Value) -> Self {
        let hash = json.get("hash").unwrap().as_str().unwrap().to_string();
        let height: i32 = json
            .get("height")
            .unwrap()
            .as_i64()
            .unwrap()
            .try_into()
            .unwrap();
        let time: i64 = json.get("time").unwrap().as_i64().unwrap();
        let version: i32 = json
            .get("version")
            .unwrap()
            .as_i64()
            .unwrap()
            .try_into()
            .unwrap();
        let size: i32 = json
            .get("size")
            .unwrap()
            .as_i64()
            .unwrap()
            .try_into()
            .unwrap();
        let txs = json
            .get("tx")
            .unwrap()
            .as_array()
            .unwrap()
            .iter()
            .map(|tx| tx.as_str().unwrap().to_string())
            .collect();
        let credit_pool_balance: Option<i64> =
            json.get("creditPoolBalance").map(|v| v.as_i64().unwrap());

        BlockHeader {
            hash,
            height,
            time: DateTime::from_timestamp_secs(time).unwrap(),
            version,
            size,
            txs,
            credit_pool_balance,
        }
    }
}
