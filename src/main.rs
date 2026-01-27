use anyhow::Result;
use clap::Parser;
use iso3166::Country;
use std::collections::HashMap;

mod api;
mod flags_data;
mod models;

use models::IpInfo;

#[derive(Parser, Debug)]
#[command(name = "iptop")]
#[command(author = "nickravesh")]
#[command(version = "1.0")]
#[command(about = "Your go-to CLI tool for hassle-free IP exploration", long_about = None)]
struct CliArgs {
    #[arg(short, long)]
    ip: Option<String>,
}

fn build_flags_map() -> HashMap<&'static str, &'static str> {
    let mut map = HashMap::new();
    for (code, content) in flags_data::FLAGS_DATA {
        map.insert(*code, *content);
    }
    map
}

fn get_country_name(country_code: &str) -> String {
    match Country::from_alpha2(country_code) {
        Some(country) => country.name.to_string(),
        None => country_code.to_string(),
    }
}

fn print_ip_info(ip_info: &IpInfo, flags: &HashMap<&str, &str>) {
    let country_code = ip_info.country_code.as_deref().unwrap_or("unknown");
    let flag = flags.get(country_code).map(|s| s.trim()).unwrap_or("");
    let flag_lines: Vec<&str> = flag.lines().collect();
    let flag_height = flag_lines.len();

    let country_name = get_country_name(country_code);
    let continent = ip_info.continent_code.as_deref().unwrap_or("unknown");
    let isp = ip_info
        .isp
        .as_ref()
        .or(ip_info.organization.as_ref())
        .map(|s| s.as_str())
        .unwrap_or("unknown");
    let timezone = ip_info.timezone.as_deref().unwrap_or("unknown");
    let lat = ip_info
        .latitude
        .map(|l| l.to_string())
        .unwrap_or_else(|| "unknown".to_string());
    let lon = ip_info
        .longitude
        .map(|l| l.to_string())
        .unwrap_or_else(|| "unknown".to_string());
    let asn = ip_info
        .asn
        .map(|a| a.to_string())
        .unwrap_or_else(|| "unknown".to_string());

    let info_lines: Vec<String> = vec![
        format!("IP: {}", ip_info.ip),
        format!("Country: {}", country_name),
        format!("Continent: {}", continent),
        format!("ISP: {}", isp),
        format!("ASN: {}", asn),
        format!("Timezone: {}", timezone),
        format!("Latitude: {}", lat),
        format!("Longitude: {}", lon),
    ];

    let link = if lat != "unknown" && lon != "unknown" {
        format!("https://osm.org/search?query={}%2C{}", lat, lon)
    } else {
        String::new()
    };

    let total_lines = std::cmp::max(
        flag_height,
        info_lines.len() + if link.is_empty() { 0 } else { 1 },
    );

    print!("\n");
    for i in 0..total_lines {
        let left_content = if i < flag_height { flag_lines[i] } else { "" };

        print!("      {}", left_content);

        if i < info_lines.len() {
            print!("    {}", info_lines[i]);
        } else if i == info_lines.len() && !link.is_empty() {
            print!("    {}", link);
        }
        print!("\n");
    }
    print!("\n");
}

fn main() -> Result<()> {
    let args = CliArgs::parse();
    let flags = build_flags_map();

    let ip_info = api::lookup_ip(args.ip.as_deref())?;
    print_ip_info(&ip_info, &flags);

    Ok(())
}
