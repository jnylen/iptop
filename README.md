# iptop

A fast, zero-dependency CLI tool for IP geolocation lookup. Look up any IP address or your own public IP with country flags and detailed location information.

## Features

- Lookup your public IP or specify any IP address
- Display country flag alongside IP information
- Show detailed geolocation data (ISP, ASN, timezone, coordinates)
- Generate OpenStreetMap link for the location
- Single binary with no runtime dependencies
- Blazing fast performance (written in Rust)

## Installation

### Via Homebrew

```bash
brew install jnylen/tap/iptop
```

### Install prebuilt binaries via shell script

Grab the latest url from [this page](https://github.com/jnylen/iptop/releases/latest).

### From Source

```bash
cargo build --release
cp target/release/iptop /usr/local/bin/
```

## Usage

```bash
# Lookup your own public IP
iptop

# Lookup a specific IP address
iptop -i 8.8.8.8
iptop --ip 185.222.222.222
```

## Output Example

```
      🇺🇸           IP: 8.8.8.8
                    Country: United States of America
                    Continent: NA
                    ISP: Google LLC
                    ASN: 15169
                    Timezone: America/New_York
                    Latitude: 37.751
                    Longitude: -97.822
                    https://osm.org/search?query=37.751%2C-97.822
```

## Building

```bash
# Debug build
cargo build

# Release build (recommended)
cargo build --release

# Cross-compilation example
cargo build --release --target x86_64-unknown-linux-gnu
```

## Dependencies

- **Rust**: 1.70.0 or later
- **Cargo**: Comes with Rust

No external runtime dependencies required. All country flags are embedded in the binary at compile time.

## How It Works

1. Connects to [ip.sb](https://ip.sb) API for geolocation data
2. Looks up the country name using the ISO 3166 standard
3. Retrieves the country flag from embedded data
4. Formats and displays all information with OpenStreetMap link

## Credits

- Original Python implementation: [nickravesh/iptop](https://github.com/nickravesh/iptop)
- Flag data sourced from the original project
- Geolocation data provided by [ip.sb](https://ip.sb)

## License

GPL-3.0 License - see [LICENSE](LICENSE) for details.
