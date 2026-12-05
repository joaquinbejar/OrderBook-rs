"""High-performance, lock-free limit order book for Python (backed by OrderBook-rs)."""

from orderbook_py._orderbook import (
    OrderBook,
    __version__,
    new_order_id,
)

__all__ = [
    "OrderBook",
    "__version__",
    "new_order_id",
]
