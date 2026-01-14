use dashcore_rpc::dashcore::{Address, Network, ScriptBuf};
use tokio_postgres::Row;

#[derive(Clone, PartialEq, Debug)]
pub struct AddressInfo {
    pub address: String,
    pub creation_height: i32,
}

impl Default for AddressInfo {
    fn default() -> AddressInfo {
        AddressInfo {
            address: "".to_string(),
            creation_height: 0i32,
        }
    }
}

impl From<Row> for AddressInfo {
    fn from(row: Row) -> Self {
        let address = row.get(0);
        let creation_height = row.get(1);

        AddressInfo {
            address,
            creation_height,
        }
    }
}

impl AddressInfo {
    pub fn from_script(
        script: &ScriptBuf,
        block_height: i32,
        network: Network,
    ) -> Option<AddressInfo> {
        // TODO: Withness script support
        if script.is_p2pkh() || script.is_p2sh() {
            let address = Address::from_script(script, network);

            Some(AddressInfo {
                address: address.unwrap().to_string(),
                creation_height: block_height,
            })
        }else if script.is_p2pk() {
            Some(AddressInfo {
                address: Address::p2pkh(&script.p2pk_public_key().unwrap(), network).to_string(),
                creation_height: block_height,
            })
        } else {
            None
        }
    }
}
