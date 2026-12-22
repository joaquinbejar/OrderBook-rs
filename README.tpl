[![Dual License](https://img.shields.io/badge/license-MIT-blue)](./LICENSE)
[![Crates.io](https://img.shields.io/crates/v/orderbook-rs.svg)](https://crates.io/crates/orderbook-rs)
[![PyPI](https://img.shields.io/pypi/v/orderbook-py.svg)](https://pypi.org/project/orderbook-py/)
[![Go Reference](https://pkg.go.dev/badge/github.com/joaquinbejar/OrderBook-rs/orderbook-go.svg)](https://pkg.go.dev/github.com/joaquinbejar/OrderBook-rs/orderbook-go)
[![Downloads](https://img.shields.io/crates/d/orderbook-rs.svg)](https://crates.io/crates/orderbook-rs)
[![Stars](https://img.shields.io/github/stars/joaquinbejar/OrderBook-rs.svg)](https://github.com/joaquinbejar/OrderBook-rs/stargazers)
[![Issues](https://img.shields.io/github/issues/joaquinbejar/OrderBook-rs.svg)](https://github.com/joaquinbejar/OrderBook-rs/issues)
[![PRs](https://img.shields.io/github/issues-pr/joaquinbejar/OrderBook-rs.svg)](https://github.com/joaquinbejar/OrderBook-rs/pulls)

[![Build Status](https://img.shields.io/github/actions/workflow/status/joaquinbejar/OrderBook-rs/build.yml)](https://github.com/joaquinbejar/OrderBook-rs/actions)
[![Coverage](https://img.shields.io/codecov/c/github/joaquinbejar/OrderBook-rs)](https://codecov.io/gh/joaquinbejar/OrderBook-rs)
[![Dependencies](https://img.shields.io/librariesio/github/joaquinbejar/OrderBook-rs)](https://libraries.io/github/joaquinbejar/OrderBook-rs)
[![Documentation](https://img.shields.io/badge/docs-latest-blue.svg)](https://docs.rs/orderbook-rs)



{{readme}}


## 🌐 Language Bindings (Python, Go & C11)

`OrderBook-rs` ships native bindings built directly over the synchronous core (`default-features = false`):

### Python (`orderbook-py`)

Install prebuilt `abi3` wheels from PyPI (Python 3.9+, no Rust compiler required):

```bash
pip install orderbook-py
```

```python
from orderbook_py import OrderBook

book = OrderBook("BTC-USD", tick_size=1, maker_fee_bps=-2, taker_fee_bps=5)
book.add_limit_order(1, price=50_000, quantity=10, side="sell")
book.add_limit_order(2, price=50_010, quantity=20, side="sell")
book.add_limit_order(3, price=49_990, quantity=15, side="buy")

assert book.best_bid() == 49_990
assert book.best_ask() == 50_000
assert book.spread() == 10

# Sweep liquidity with a market buy order
res = book.submit_market_order(100, quantity=15, side="buy")
assert res["executed_quantity"] == 15
assert res["quote_notional"] == 10 * 50_000 + 5 * 50_010

# Pre-trade market impact & JSON snapshot
impact = book.market_impact(10, side="buy")
snapshot_json = book.create_snapshot_json(depth=5)
```

See [`orderbook-py/README.md`](orderbook-py/README.md) for the full API and local build instructions.

### Go (`orderbook-go`)

Install the Go module (links against `liborderbook.a` ABI `1.0` via `pkg-config`; prebuilt archives are attached to [GitHub Releases](https://github.com/joaquinbejar/OrderBook-rs/releases)):

```bash
go get github.com/joaquinbejar/OrderBook-rs/orderbook-go@v0.16.1
```

```go
package main

import (
	"fmt"
	orderbook "github.com/joaquinbejar/OrderBook-rs/orderbook-go"
)

func main() {
	book, err := orderbook.New("BTC-USD")
	if err != nil {
		panic(err)
	}
	defer book.Close()

	_ = book.SetTickSize(1)
	_ = book.SetFeeSchedule(-2, 5)
	_, _ = book.AddLimitOrder(1, 50000, 10, orderbook.SideSell, orderbook.TIFGtc, 0)
	_, _ = book.AddLimitOrder(2, 49990, 15, orderbook.SideBuy, orderbook.TIFGtc, 0)

	mr, err := book.SubmitMarketOrder(3, 6, orderbook.SideBuy)
	if err != nil {
		panic(err)
	}
	fmt.Printf("executed=%d notional=%d\n", mr.ExecutedQuantity, mr.QuoteNotionalLo)
}
```

See [`orderbook-go/README.md`](orderbook-go/README.md) for `orderbook.pc` setup and full examples.

### C11 (`orderbook-ffi`)

Panic-safe `cdylib` + `staticlib` (`liborderbook`) with [`orderbook-ffi/include/orderbook.h`](orderbook-ffi/include/orderbook.h) and prebuilt native archives (`linux-x86_64`, `linux-aarch64`, `macos-arm64`, `windows-x86_64`, `SHA256SUMS.txt`) attached to GitHub Releases.


## 🛠 Makefile Commands

This project includes a `Makefile` with common tasks to simplify development. Here's a list of useful commands:

### 🔧 Build & Run

```sh
make build         # Compile the project
make release       # Build in release mode
make run           # Run the main binary
```

### 🧪 Test & Quality

```sh
make test          # Run all tests
make fmt           # Format code
make fmt-check     # Check formatting without applying
make lint          # Run clippy with warnings as errors
make lint-fix      # Auto-fix lint issues
make fix           # Auto-fix Rust compiler suggestions
make check         # Run fmt-check + lint + test
```

### 📦 Packaging & Docs

```sh
make doc           # Check for missing docs via clippy
make doc-open      # Build and open Rust documentation
make create-doc    # Generate internal docs
make readme        # Regenerate README using cargo-readme
make publish       # Prepare and publish crate to crates.io
```

### 📈 Coverage & Benchmarks

```sh
make coverage            # Generate code coverage report (XML)
make coverage-html       # Generate HTML coverage report
make open-coverage       # Open HTML report
make bench               # Run benchmarks using Criterion
make bench-show          # Open benchmark report
make bench-save          # Save benchmark history snapshot
make bench-compare       # Compare benchmark runs
make bench-json          # Output benchmarks in JSON
make bench-clean         # Remove benchmark data
```

### 🧪 Git & Workflow Helpers

```sh
make git-log             # Show commits on current branch vs main
make check-spanish       # Check for Spanish words in code
make zip                 # Create zip without target/ and temp files
make tree                # Visualize project tree (excludes common clutter)
```

### 🤖 GitHub Actions (via act)

```sh
make workflow-build      # Simulate build workflow
make workflow-lint       # Simulate lint workflow
make workflow-test       # Simulate test workflow
make workflow-coverage   # Simulate coverage workflow
make workflow            # Run all workflows
```

ℹ️ Requires act for local workflow simulation and cargo-tarpaulin for coverage.

## QuantStratum

OrderBook-rs is maintained by [QuantStratum](https://quantstratum.com/en), which builds exchange and trading software. See its [open source projects](https://quantstratum.com/en/open-source).

- [Xynthex](https://xynthex.quantstratum.com): a deterministic exchange simulator that uses this crate in its matching core. Its API is described in the [Xynthex documentation](https://xynthex-docs.quantstratum.com).

## Contribution and Contact

We welcome contributions to this project! If you would like to contribute, please follow these steps:

1. Fork the repository.
2. Create a new branch for your feature or bug fix.
3. Make your changes and ensure that the project still builds and all tests pass.
4. Commit your changes and push your branch to your forked repository.
5. Submit a pull request to the main repository.

If you have any questions, issues, or would like to provide feedback, please feel free to contact the project
maintainer:

### **Contact Information**
- **Author**: Joaquín Béjar García
- **Email**: jb@taunais.com
- **Telegram**: [@joaquin_bejar](https://t.me/joaquin_bejar)
- **Repository**: <https://github.com/joaquinbejar/OrderBook-rs>
- **Documentation**: <https://docs.rs/orderbook-rs>


We appreciate your interest and look forward to your contributions!

**License**: MIT

<!-- related-projects:start -->
## Related projects

Repositories by the same author that this project depends on, and repositories that depend on it.

### Depends on

| Repository | Description |
|------------|-------------|
| [PriceLevel](https://github.com/joaquinbejar/PriceLevel) | Lock-free price level that stores and matches the orders resting at each price of the book. |

### Used by

| Repository | Description |
|------------|-------------|
| [Option-Chain-OrderBook](https://github.com/joaquinbejar/Option-Chain-OrderBook) | Option chain order book system; uses this crate as the per-contract limit order book. |
| [Option-Chain-OrderBook-Backend](https://github.com/joaquinbejar/Option-Chain-OrderBook-Backend) | REST and WebSocket backend for option-chain-orderbook; uses this crate's order and depth types in its API. |
| [hydra-amm](https://github.com/joaquinbejar/hydra-amm) | Universal AMM engine; uses this crate to model order-book style liquidity alongside its AMM pools. |
| [market-maker-rs](https://github.com/joaquinbejar/market-maker-rs) | Quantitative market making library; uses this crate as the order book its strategies quote into and backtest against. |

<!-- related-projects:end -->
