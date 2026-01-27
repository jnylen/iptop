use anyhow::{anyhow, Result};
use reqwest;
use serde_json;

use crate::models::IpInfo;

pub fn lookup_ip(ip: Option<&str>) -> Result<IpInfo> {
    let url = match ip {
        Some(ip) => format!("https://api.ip.sb/geoip/{}", ip),
        None => "https://api.ip.sb/geoip/".to_string(),
    };

    let response = reqwest::blocking::get(&url)?;

    if !response.status().is_success() {
        return Err(anyhow!(
            "API request failed with status: {}",
            response.status()
        ));
    }

    let text = response.text()?;
    let ip_info: IpInfo = serde_json::from_str(&text)?;

    Ok(ip_info)
}
