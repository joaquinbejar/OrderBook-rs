import json
import pytest

from orderbook_py import OrderBook, __version__, new_order_id


def test_version_and_order_id():
    assert __version__ == "0.16.0"
    oid = new_order_id()
    assert isinstance(oid, str) and len(oid) > 0


def test_limit_market_matching_and_fees():
    book = OrderBook("BTC-USD", tick_size=1, maker_fee_bps=-2, taker_fee_bps=5)
    assert book.symbol == "BTC-USD"
    assert book.best_bid() is None
    assert book.best_ask() is None

    r1 = book.add_limit_order(1, price=50_000, quantity=10, side="sell")
    assert r1["trade_result"] is None
    r2 = book.add_limit_order(2, price=50_010, quantity=20, side="sell")
    assert r2["trade_result"] is None
    book.add_limit_order(3, price=49_990, quantity=15, side="buy")

    assert book.best_bid() == 49_990
    assert book.best_ask() == 50_000
    assert book.spread() == 10
    assert book.mid_price() == 49_995.0

    # Market buy sweeps 10 @ 50_000 + 5 @ 50_010
    tr = book.submit_market_order(100, quantity=15, side="buy")
    assert tr["executed_quantity"] == 15
    assert tr["remaining_quantity"] == 0
    assert tr["is_complete"] is True
    assert tr["quote_notional"] == 10 * 50_000 + 5 * 50_010
    assert tr["total_maker_fees"] < 0  # maker rebate
    assert tr["total_taker_fees"] > 0
    assert len(tr["trades"]) == 2
    assert book.best_ask() == 50_010
    assert book.visible_quantity_at_price(50_010, "sell") == 15


def test_cancel_mass_cancel_snapshot_and_impact():
    book = OrderBook("ETH-USD")
    book.add_limit_order(10, price=3_000, quantity=5, side="sell")
    book.add_limit_order(11, price=3_010, quantity=10, side="sell")
    book.add_limit_order(12, price=2_990, quantity=8, side="buy")

    impact = book.market_impact(10, "buy")
    assert impact["levels_consumed"] == 2
    assert impact["worst_price"] == 3_010
    assert impact["total_quantity_available"] == 15

    sim = book.simulate_market_order(10, "buy")
    assert sim["total_filled"] == 10
    assert sim["remaining_quantity"] == 0
    assert sim["fills"] == [(3_000, 5), (3_010, 5)]

    snap = json.loads(book.create_snapshot_json(depth=5))
    assert snap["symbol"] == "ETH-USD"
    assert len(snap["asks"]) == 2
    assert len(snap["bids"]) == 1

    assert book.cancel_order(10) is True
    assert book.cancel_order(10) is False
    assert book.best_ask() == 3_010

    assert book.cancel_all_orders() == 2
    assert book.best_bid() is None
    assert book.best_ask() is None


def test_kill_switch_and_stp():
    book = OrderBook("SOL-USD", stp_mode="cancel_taker")
    book.add_limit_order(1, price=100, quantity=10, side="sell", user_id=b"alice")
    # Same user aggressive buy triggers STP CancelTaker
    with pytest.raises(ValueError, match="self-trade prevented"):
        book.add_limit_order(2, price=100, quantity=5, side="buy", user_id=b"alice")
    assert book.visible_quantity_at_price(100, "sell") == 10

    book.engage_kill_switch()
    assert book.is_kill_switch_engaged() is True
    with pytest.raises(ValueError):
        book.add_limit_order(3, price=99, quantity=5, side="buy", user_id=b"bob")
    book.release_kill_switch()
    assert book.is_kill_switch_engaged() is False
