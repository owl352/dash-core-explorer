use crate::enums::transaction_type::TransactionType;
use dashcore_rpc::json::GetRawTransactionResult;
use tokio_postgres::Row;

#[derive(Debug, Clone)]
pub struct TransactionDetails {
    pub hash: String,
    pub block_height: i32,
    pub amount: i64,
    pub transaction_type: TransactionType,
}

impl From<GetRawTransactionResult> for TransactionDetails {
    fn from(val: GetRawTransactionResult) -> Self {
        let hash = val.txid.to_string();
        let block_height = val.height.unwrap();
        let amount: u64 = val.vout.iter().map(|vout| vout.value.to_sat()).sum();

        let transaction_type = match val.tx_type {
            1 => TransactionType::ProRegTx,
            2 => TransactionType::ProUpServTx,
            3 => TransactionType::ProUpRegTx,
            4 => TransactionType::ProUpRevTx,
            5 => TransactionType::CbTx,
            6 => TransactionType::QcTx,
            7 => TransactionType::MnHfTx,
            8 => TransactionType::AssetLockTx,
            9 => TransactionType::AssetUnlockTx,
            _ => TransactionType::Normal,
        };

        TransactionDetails {
            hash,
            block_height,
            transaction_type,
            amount: amount.try_into().unwrap(),
        }
    }
}

impl From<Row> for TransactionDetails {
    fn from(value: Row) -> Self {
        let hash: String = value.get(0);
        let transaction_type = match value.get(1) {
            1 => TransactionType::ProRegTx,
            2 => TransactionType::ProUpServTx,
            3 => TransactionType::ProUpRegTx,
            4 => TransactionType::ProUpRevTx,
            5 => TransactionType::CbTx,
            6 => TransactionType::QcTx,
            7 => TransactionType::MnHfTx,
            8 => TransactionType::AssetLockTx,
            9 => TransactionType::AssetUnlockTx,
            _ => TransactionType::Normal,
        };
        let block_height: i32 = value.get(2);
        let amount: i64 = value.get(3);

        TransactionDetails {
            hash,
            block_height,
            amount,
            transaction_type,
        }
    }
}
