//! Python bindings for `orderbook-rs` built with PyO3 + maturin (`abi3-py39`).

use orderbook_rs::{DefaultOrderBook, FeeSchedule, STPMode, TradeResult};
use pricelevel::{Hash32, Id, Side, TimeInForce};
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::{PyDict, PyList};
use std::str::FromStr;

fn to_py_err<E: core::fmt::Display>(err: E) -> PyErr {
    PyValueError::new_err(err.to_string())
}

fn parse_side(s: &str) -> PyResult<Side> {
    match s.to_ascii_lowercase().as_str() {
        "buy" | "bid" | "b" => Ok(Side::Buy),
        "sell" | "ask" | "s" => Ok(Side::Sell),
        _ => Err(PyValueError::new_err(format!("invalid side: {s}"))),
    }
}

fn parse_tif(s: &str, gtd_expiry_ms: Option<u64>) -> PyResult<TimeInForce> {
    match s.to_ascii_lowercase().as_str() {
        "gtc" => Ok(TimeInForce::Gtc),
        "ioc" => Ok(TimeInForce::Ioc),
        "fok" => Ok(TimeInForce::Fok),
        "day" => Ok(TimeInForce::Day),
        "gtd" => {
            let expiry = gtd_expiry_ms
                .ok_or_else(|| PyValueError::new_err("gtd_expiry_ms is required when tif='gtd'"))?;
            Ok(TimeInForce::Gtd(expiry))
        }
        _ => Err(PyValueError::new_err(format!("invalid tif: {s}"))),
    }
}

fn parse_stp_mode(s: &str) -> PyResult<STPMode> {
    match s.to_ascii_lowercase().as_str() {
        "none" => Ok(STPMode::None),
        "cancel_taker" => Ok(STPMode::CancelTaker),
        "cancel_maker" => Ok(STPMode::CancelMaker),
        "cancel_both" => Ok(STPMode::CancelBoth),
        _ => Err(PyValueError::new_err(format!("invalid stp_mode: {s}"))),
    }
}

fn parse_order_id(obj: &Bound<'_, PyAny>) -> PyResult<Id> {
    if let Ok(n) = obj.extract::<u64>() {
        return Ok(Id::from_u64(n));
    }
    if let Ok(s) = obj.extract::<String>() {
        return Id::from_str(&s).map_err(to_py_err);
    }
    Err(PyValueError::new_err(
        "order_id must be an int (u64) or a valid UUID/ULID string",
    ))
}

fn parse_user_id(user_id: Option<&[u8]>) -> PyResult<Hash32> {
    match user_id {
        None => Ok(Hash32::zero()),
        Some(bytes) => {
            if bytes.len() > 32 {
                return Err(PyValueError::new_err("user_id must be <= 32 bytes"));
            }
            let mut arr = [0u8; 32];
            arr[..bytes.len()].copy_from_slice(bytes);
            Ok(Hash32::new(arr))
        }
    }
}

fn match_result_to_dict<'py>(
    py: Python<'py>,
    symbol: &str,
    mr: &pricelevel::MatchResult,
    total_maker_fees: i128,
    total_taker_fees: i128,
    quote_notional: u128,
    engine_seq: u64,
) -> PyResult<Bound<'py, PyDict>> {
    let d = PyDict::new(py);
    d.set_item("symbol", symbol)?;
    d.set_item(
        "executed_quantity",
        mr.executed_quantity().map_err(to_py_err)?.as_u64(),
    )?;
    d.set_item("remaining_quantity", mr.remaining_quantity().as_u64())?;
    d.set_item("is_complete", mr.is_complete())?;
    d.set_item("total_maker_fees", total_maker_fees)?;
    d.set_item("total_taker_fees", total_taker_fees)?;
    d.set_item("quote_notional", quote_notional)?;
    d.set_item("engine_seq", engine_seq)?;

    let trades = PyList::empty(py);
    for t in mr.trades().as_vec() {
        let td = PyDict::new(py);
        td.set_item("trade_id", t.trade_id().to_string())?;
        td.set_item("taker_order_id", t.taker_order_id().to_string())?;
        td.set_item("maker_order_id", t.maker_order_id().to_string())?;
        td.set_item("price", t.price().as_u128())?;
        td.set_item("quantity", t.quantity().as_u64())?;
        trades.append(td)?;
    }
    d.set_item("trades", trades)?;
    Ok(d)
}

fn trade_result_to_dict<'py>(py: Python<'py>, tr: &TradeResult) -> PyResult<Bound<'py, PyDict>> {
    match_result_to_dict(
        py,
        &tr.symbol,
        &tr.match_result,
        tr.total_maker_fees,
        tr.total_taker_fees,
        tr.quote_notional,
        tr.engine_seq,
    )
}

/// Generates a fresh UUID order identifier string.
#[pyfunction]
fn new_order_id() -> String {
    Id::from_uuid(uuid::Uuid::new_v4()).to_string()
}

/// High-performance, thread-safe limit order book wrapping `OrderBook<()>`.
#[pyclass(module = "orderbook_py")]
pub struct OrderBook {
    inner: DefaultOrderBook,
}

#[pymethods]
impl OrderBook {
    #[new]
    #[pyo3(signature = (
        symbol,
        tick_size = None,
        lot_size = None,
        stp_mode = "none",
        maker_fee_bps = None,
        taker_fee_bps = None,
    ))]
    fn new(
        symbol: &str,
        tick_size: Option<u128>,
        lot_size: Option<u64>,
        stp_mode: &str,
        maker_fee_bps: Option<i32>,
        taker_fee_bps: Option<i32>,
    ) -> PyResult<Self> {
        let mut book = DefaultOrderBook::new(symbol);
        if let Some(ts) = tick_size {
            book.set_tick_size(ts);
        }
        if let Some(ls) = lot_size {
            book.set_lot_size(ls);
        }
        book.set_stp_mode(parse_stp_mode(stp_mode)?);
        if maker_fee_bps.is_some() || taker_fee_bps.is_some() {
            book.set_fee_schedule(Some(FeeSchedule::new(
                maker_fee_bps.unwrap_or(0),
                taker_fee_bps.unwrap_or(0),
            )));
        }
        Ok(Self { inner: book })
    }

    #[getter]
    fn symbol(&self) -> &str {
        self.inner.symbol()
    }

    fn best_bid(&self) -> Option<u128> {
        self.inner.best_bid()
    }

    fn best_ask(&self) -> Option<u128> {
        self.inner.best_ask()
    }

    fn mid_price(&self) -> Option<f64> {
        self.inner.mid_price()
    }

    fn spread(&self) -> Option<u128> {
        self.inner.spread()
    }

    #[pyo3(signature = (bps_multiplier = None))]
    fn spread_bps(&self, bps_multiplier: Option<f64>) -> Option<f64> {
        self.inner.spread_bps(bps_multiplier)
    }

    fn last_trade_price(&self) -> Option<u128> {
        self.inner.last_trade_price()
    }

    fn vwap(&self, quantity: u64, side: &str) -> PyResult<Option<f64>> {
        self.inner
            .vwap(quantity, parse_side(side)?)
            .map_err(to_py_err)
    }

    fn micro_price(&self) -> PyResult<Option<f64>> {
        self.inner.micro_price().map_err(to_py_err)
    }

    fn order_book_imbalance(&self, levels: usize) -> PyResult<f64> {
        self.inner.order_book_imbalance(levels).map_err(to_py_err)
    }

    fn active_order_count(&self) -> usize {
        self.inner.active_order_count()
    }

    fn engine_seq(&self) -> u64 {
        self.inner.engine_seq()
    }

    fn visible_quantity_at_price(&self, price: u128, side: &str) -> PyResult<Option<u64>> {
        Ok(self
            .inner
            .visible_quantity_at_price(price, parse_side(side)?))
    }

    fn order_count_at_price(&self, price: u128, side: &str) -> PyResult<Option<usize>> {
        Ok(self.inner.order_count_at_price(price, parse_side(side)?))
    }

    fn engage_kill_switch(&self) {
        self.inner.engage_kill_switch();
    }

    fn release_kill_switch(&self) {
        self.inner.release_kill_switch();
    }

    fn is_kill_switch_engaged(&self) -> bool {
        self.inner.is_kill_switch_engaged()
    }

    #[pyo3(signature = (
        order_id,
        price,
        quantity,
        side,
        tif = "gtc",
        gtd_expiry_ms = None,
        user_id = None,
    ))]
    #[allow(clippy::too_many_arguments)]
    fn add_limit_order<'py>(
        &self,
        py: Python<'py>,
        order_id: &Bound<'py, PyAny>,
        price: u128,
        quantity: u64,
        side: &str,
        tif: &str,
        gtd_expiry_ms: Option<u64>,
        user_id: Option<&[u8]>,
    ) -> PyResult<Bound<'py, PyDict>> {
        let id = parse_order_id(order_id)?;
        let s = parse_side(side)?;
        let t = parse_tif(tif, gtd_expiry_ms)?;
        let uid = parse_user_id(user_id)?;
        let (order, trade_opt) = self
            .inner
            .add_limit_order_with_user_and_result(id, price, quantity, s, t, uid, None)
            .map_err(to_py_err)?;
        let d = PyDict::new(py);
        d.set_item("order_id", order.id().to_string())?;
        if let Some(tr) = trade_opt {
            d.set_item("trade_result", trade_result_to_dict(py, &tr)?)?;
        } else {
            d.set_item("trade_result", py.None())?;
        }
        Ok(d)
    }

    #[pyo3(signature = (
        order_id,
        price,
        visible_quantity,
        hidden_quantity,
        side,
        tif = "gtc",
        gtd_expiry_ms = None,
    ))]
    #[allow(clippy::too_many_arguments)]
    fn add_iceberg_order(
        &self,
        order_id: &Bound<'_, PyAny>,
        price: u128,
        visible_quantity: u64,
        hidden_quantity: u64,
        side: &str,
        tif: &str,
        gtd_expiry_ms: Option<u64>,
    ) -> PyResult<String> {
        let id = parse_order_id(order_id)?;
        let order = self
            .inner
            .add_iceberg_order(
                id,
                price,
                visible_quantity,
                hidden_quantity,
                parse_side(side)?,
                parse_tif(tif, gtd_expiry_ms)?,
                None,
            )
            .map_err(to_py_err)?;
        Ok(order.id().to_string())
    }

    #[pyo3(signature = (
        order_id,
        price,
        quantity,
        side,
        tif = "gtc",
        gtd_expiry_ms = None,
    ))]
    #[allow(clippy::too_many_arguments)]
    fn add_post_only_order(
        &self,
        order_id: &Bound<'_, PyAny>,
        price: u128,
        quantity: u64,
        side: &str,
        tif: &str,
        gtd_expiry_ms: Option<u64>,
    ) -> PyResult<String> {
        let id = parse_order_id(order_id)?;
        let order = self
            .inner
            .add_post_only_order(
                id,
                price,
                quantity,
                parse_side(side)?,
                parse_tif(tif, gtd_expiry_ms)?,
                None,
            )
            .map_err(to_py_err)?;
        Ok(order.id().to_string())
    }

    #[pyo3(signature = (order_id, quantity, side, user_id = None))]
    fn submit_market_order<'py>(
        &self,
        py: Python<'py>,
        order_id: &Bound<'py, PyAny>,
        quantity: u64,
        side: &str,
        user_id: Option<&[u8]>,
    ) -> PyResult<Bound<'py, PyDict>> {
        let id = parse_order_id(order_id)?;
        let s = parse_side(side)?;
        let uid = parse_user_id(user_id)?;
        let mr = self
            .inner
            .submit_market_order_with_user(id, quantity, s, uid)
            .map_err(to_py_err)?;
        let quote_notional: u128 = mr
            .trades()
            .as_vec()
            .iter()
            .try_fold(0u128, |acc, t| {
                let n = t
                    .price()
                    .as_u128()
                    .checked_mul(u128::from(t.quantity().as_u64()))?;
                acc.checked_add(n)
            })
            .ok_or_else(|| PyValueError::new_err("notional overflow"))?;
        let (maker_fees, taker_fees) = if let Some(fs) = self.inner.fee_schedule() {
            let mf = fs.calculate_fee(quote_notional, true).map_err(to_py_err)?;
            let tf = fs.calculate_fee(quote_notional, false).map_err(to_py_err)?;
            (mf, tf)
        } else {
            (0, 0)
        };
        match_result_to_dict(
            py,
            self.inner.symbol(),
            &mr,
            maker_fees,
            taker_fees,
            quote_notional,
            self.inner.engine_seq(),
        )
    }

    fn cancel_order(&self, order_id: &Bound<'_, PyAny>) -> PyResult<bool> {
        let id = parse_order_id(order_id)?;
        let removed = self.inner.cancel_order(id).map_err(to_py_err)?;
        Ok(removed.is_some())
    }

    fn cancel_all_orders(&self) -> usize {
        self.inner.cancel_all_orders().cancelled_count()
    }

    fn cancel_orders_by_side(&self, side: &str) -> PyResult<usize> {
        Ok(self
            .inner
            .cancel_orders_by_side(parse_side(side)?)
            .cancelled_count())
    }

    #[pyo3(signature = (depth = 10))]
    fn create_snapshot_json(&self, depth: usize) -> PyResult<String> {
        let snap = self.inner.create_snapshot(depth).map_err(to_py_err)?;
        serde_json::to_string(&snap).map_err(to_py_err)
    }

    fn market_impact<'py>(
        &self,
        py: Python<'py>,
        quantity: u64,
        side: &str,
    ) -> PyResult<Bound<'py, PyDict>> {
        let mi = self
            .inner
            .market_impact(quantity, parse_side(side)?)
            .map_err(to_py_err)?;
        let d = PyDict::new(py);
        d.set_item("avg_price", mi.avg_price)?;
        d.set_item("worst_price", mi.worst_price)?;
        d.set_item("slippage", mi.slippage)?;
        d.set_item("slippage_bps", mi.slippage_bps)?;
        d.set_item("levels_consumed", mi.levels_consumed)?;
        d.set_item("total_quantity_available", mi.total_quantity_available)?;
        Ok(d)
    }

    fn simulate_market_order<'py>(
        &self,
        py: Python<'py>,
        quantity: u64,
        side: &str,
    ) -> PyResult<Bound<'py, PyDict>> {
        let sim = self
            .inner
            .simulate_market_order(quantity, parse_side(side)?)
            .map_err(to_py_err)?;
        let d = PyDict::new(py);
        d.set_item("fills", sim.fills)?;
        d.set_item("avg_price", sim.avg_price)?;
        d.set_item("total_filled", sim.total_filled)?;
        d.set_item("remaining_quantity", sim.remaining_quantity)?;
        Ok(d)
    }
}

/// Native Python extension module for `orderbook-py`.
#[pymodule]
fn _orderbook(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add("__version__", env!("CARGO_PKG_VERSION"))?;
    m.add_function(wrap_pyfunction!(new_order_id, m)?)?;
    m.add_class::<OrderBook>()?;
    Ok(())
}
