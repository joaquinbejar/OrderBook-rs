# `orderbook-go`

Idiomatic Go bindings for [`OrderBook-rs`](https://github.com/joaquinbejar/OrderBook-rs) over C11 ABI `1.0` (`orderbook.h` + `liborderbook.a`).

## Prerequisites

`orderbook-go` links against `liborderbook.a` via `pkg-config` (`orderbook.pc`). You can either:

1. **Download a prebuilt archive** from [GitHub Releases](https://github.com/joaquinbejar/OrderBook-rs/releases) (`orderbook-abi1.0-<version>-<target>.tar.gz`) and generate `orderbook.pc` from [`orderbook.pc.in`](orderbook.pc.in), or
2. **Build from source** in this repository:

```bash
cargo build --release --manifest-path orderbook-ffi/Cargo.toml
ROOT="$(pwd)"
sed -e "s|@PREFIX@|$ROOT|g" \
    -e "s|@INCLUDEDIR@|$ROOT/orderbook-ffi/include|g" \
    -e "s|@LIBDIR@|$ROOT/orderbook-ffi/target/release|g" \
    orderbook-go/orderbook.pc.in > orderbook-go/orderbook.pc
cd orderbook-go
PKG_CONFIG_PATH="$(pwd)" go test -v -race ./...
```

## Quickstart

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

	_, _ = book.AddLimitOrder(1, 50000, 10, orderbook.SideSell, orderbook.TIFGtc, 0)
	_, _ = book.AddLimitOrder(2, 49990, 15, orderbook.SideBuy, orderbook.TIFGtc, 0)

	mr, _ := book.SubmitMarketOrder(3, 6, orderbook.SideBuy)
	fmt.Printf("executed=%d notional=%d\n", mr.ExecutedQuantity, mr.QuoteNotionalLo)
}
```
