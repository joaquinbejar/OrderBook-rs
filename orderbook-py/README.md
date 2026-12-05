# `orderbook-py`

Python bindings for [`OrderBook-rs`](https://github.com/joaquinbejar/OrderBook-rs) built with PyO3 and `maturin` (`abi3`, Python 3.9+).

## Install

```bash
pip install orderbook-py
```

## Quickstart

```python
from orderbook_py import OrderBook

book = OrderBook("BTC-USD", tick_size=1, maker_fee_bps=-1, taker_fee_bps=5)
book.add_limit_order(1, price=50_000, quantity=10, side="sell")
book.add_limit_order(2, price=49_990, quantity=15, side="buy")

assert book.best_bid() == 49_990
assert book.best_ask() == 50_000
assert book.spread() == 10

res = book.submit_market_order(3, quantity=6, side="buy")
assert res["executed_quantity"] == 6
assert res["quote_notional"] == 300_000
```

## Local Build & Test

```bash
cd orderbook-py
uv venv .venv
uv pip install --python .venv/bin/python maturin pytest
.venv/bin/maturin develop --release
.venv/bin/pytest -v
```
