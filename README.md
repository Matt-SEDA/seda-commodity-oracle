# SEDA Commodity Price Oracle

> FRED-powered commodity pricing on SEDA — Coffee, Eggs, and Orange Juice

A single oracle program that fetches real-time commodity prices from the Federal Reserve Economic Data (FRED) API. The data request specifies which commodity to price.

## Oracle Program ID

`b6ce050dd480b4cba473fb28872f2753fefab745186be69a927d49d9d207a4aa` ([View on Explorer](https://testnet.explorer.seda.xyz/programs/b6ce050dd480b4cba473fb28872f2753fefab745186be69a927d49d9d207a4aa))

## Supported Commodities

| Commodity | Input Key | FRED Series | Unit |
|-----------|-----------|-------------|------|
| Coffee (Arabica) | `coffee` | PCOFFOTMUSDM | US cents per lb |
| Eggs (Grade A Large) | `eggs` | APU0000708111 | USD per dozen |
| Orange Juice (Frozen Concentrate) | `oj` | APU0000713111 | USD per 16oz |

## How It Works

### Execution Phase
- Resolves commodity name to FRED series ID
- Fetches latest observation from FRED API
- Returns price with unit, date, and source attribution

### Tally Phase
- Averages price across executors
- Rejects if executor prices diverge

## Input Schema

```json
{
  "commodity": "coffee",
  "fred_api_key": "your_fred_api_key"
}
```

## Example Requests

**Coffee:**
```bash
curl -L -X POST 'https://fast-api.testnet.seda.xyz/execute?encoding=json' -H 'Authorization: Bearer YOUR_KEY' -H 'Content-Type: application/json' --data-raw '{"execProgramId":"b6ce050dd480b4cba473fb28872f2753fefab745186be69a927d49d9d207a4aa","execInputs":"{\"commodity\":\"coffee\",\"fred_api_key\":\"YOUR_FRED_KEY\"}"}'
```

**Eggs:**
```bash
curl -L -X POST 'https://fast-api.testnet.seda.xyz/execute?encoding=json' -H 'Authorization: Bearer YOUR_KEY' -H 'Content-Type: application/json' --data-raw '{"execProgramId":"b6ce050dd480b4cba473fb28872f2753fefab745186be69a927d49d9d207a4aa","execInputs":"{\"commodity\":\"eggs\",\"fred_api_key\":\"YOUR_FRED_KEY\"}"}'
```

**Orange Juice:**
```bash
curl -L -X POST 'https://fast-api.testnet.seda.xyz/execute?encoding=json' -H 'Authorization: Bearer YOUR_KEY' -H 'Content-Type: application/json' --data-raw '{"execProgramId":"b6ce050dd480b4cba473fb28872f2753fefab745186be69a927d49d9d207a4aa","execInputs":"{\"commodity\":\"oj\",\"fred_api_key\":\"YOUR_FRED_KEY\"}"}'
```

## Build

```bash
make build
```

## Deploy

```bash
bunx seda-sdk oracle-program upload ./target/wasm32-wasip1/release-wasm/oracle-program.wasm
```

## Adding New Commodities

To add a new FRED-backed commodity, add a match arm in `resolve_commodity()` in `execution_phase.rs`:

```rust
"sugar" => Some(CommodityConfig {
    series_id: "PSUGAISAUSDM",
    name: "Sugar",
    unit: "US cents per lb",
}),
```

## License

MIT
