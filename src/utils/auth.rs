use crate::PROJECT_DIRS;
use crate::error::Error;
use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize)]
pub struct OfflineAccount {
    pub username: String,
    pub uuid: String,
}

#[derive(Deserialize, Serialize)]
pub struct OfflineAccounts(pub Vec<OfflineAccount>);

impl OfflineAccounts {
    pub fn get() -> Result<Self, Error> {
        let offline_account_file =
            std::fs::read_to_string(PROJECT_DIRS.data_dir().join("offline_accounts.json"))?;
        let offline_accounts = serde_json::from_str(&offline_account_file)?;
        Ok(OfflineAccounts(offline_accounts))
    }
    pub fn store(&self) -> Result<(), Error> {
        let offline_accounts_ser = serde_json::to_string(&self.0)?;
        std::fs::write(
            PROJECT_DIRS.data_dir().join("offline_accounts.json"),
            offline_accounts_ser,
        )?;
        Ok(())
    }
}
