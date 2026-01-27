use serde::Deserialize;

#[derive(Deserialize, Debug)]
pub struct IpInfo {
    pub ip: String,
    #[serde(rename = "country_code")]
    pub country_code: Option<String>,
    #[serde(rename = "continent_code")]
    pub continent_code: Option<String>,
    pub isp: Option<String>,
    pub organization: Option<String>,
    pub timezone: Option<String>,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub asn: Option<u64>,
}
