//! Panic-safe C11 FFI bindings for `orderbook-rs`.

use orderbook_rs::{DefaultOrderBook, FeeSchedule, STPMode};
use pricelevel::{Id, Side, TimeInForce};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::slice;

pub const ORDERBOOK_ABI_VERSION_MAJOR: u32 = 1;
pub const ORDERBOOK_ABI_VERSION_MINOR: u32 = 0;

pub const ORDERBOOK_STATUS_OK: i32 = 0;
pub const ORDERBOOK_STATUS_NULL_POINTER: i32 = 1;
pub const ORDERBOOK_STATUS_INVALID_ARG: i32 = 2;
pub const ORDERBOOK_STATUS_BUFFER_TOO_SMALL: i32 = 3;
pub const ORDERBOOK_STATUS_ORDERBOOK_ERROR: i32 = 4;
pub const ORDERBOOK_STATUS_PANIC: i32 = 5;

/// Opaque C handle owning a `DefaultOrderBook`.
pub struct OrderBookHandle {
    book: DefaultOrderBook,
}

#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct OrderBookMatchResult {
    pub executed_quantity: u64,
    pub remaining_quantity: u64,
    pub trade_count: u64,
    pub quote_notional_lo: u64,
    pub quote_notional_hi: u64,
    pub engine_seq: u64,
    pub is_complete: u8,
    pub _pad: [u8; 7],
}

#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct OrderBookMarketImpact {
    pub avg_price: f64,
    pub slippage_bps: f64,
    pub worst_price: u64,
    pub slippage: u64,
    pub levels_consumed: u64,
    pub total_quantity_available: u64,
}

fn guard<F: FnOnce() -> i32>(f: F) -> i32 {
    catch_unwind(AssertUnwindSafe(f)).unwrap_or(ORDERBOOK_STATUS_PANIC)
}

fn parse_side(v: u8) -> Option<Side> {
    match v {
        0 => Some(Side::Buy),
        1 => Some(Side::Sell),
        _ => None,
    }
}

fn parse_tif(v: u8, gtd_expiry_ms: u64) -> Option<TimeInForce> {
    match v {
        0 => Some(TimeInForce::Gtc),
        1 => Some(TimeInForce::Ioc),
        2 => Some(TimeInForce::Fok),
        3 => Some(TimeInForce::Day),
        4 => Some(TimeInForce::Gtd(gtd_expiry_ms)),
        _ => None,
    }
}

fn parse_stp(v: u8) -> Option<STPMode> {
    match v {
        0 => Some(STPMode::None),
        1 => Some(STPMode::CancelTaker),
        2 => Some(STPMode::CancelMaker),
        3 => Some(STPMode::CancelBoth),
        _ => None,
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn orderbook_abi_version_major() -> u32 {
    ORDERBOOK_ABI_VERSION_MAJOR
}

#[unsafe(no_mangle)]
pub extern "C" fn orderbook_abi_version_minor() -> u32 {
    ORDERBOOK_ABI_VERSION_MINOR
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn orderbook_create(
    symbol_ptr: *const u8,
    symbol_len: usize,
    out_handle: *mut *mut OrderBookHandle,
) -> i32 {
    guard(|| {
        if symbol_ptr.is_null() || out_handle.is_null() || symbol_len == 0 {
            return ORDERBOOK_STATUS_NULL_POINTER;
        }
        let bytes = unsafe { slice::from_raw_parts(symbol_ptr, symbol_len) };
        let Ok(symbol) = core::str::from_utf8(bytes) else {
            return ORDERBOOK_STATUS_INVALID_ARG;
        };
        let handle = Box::new(OrderBookHandle {
            book: DefaultOrderBook::new(symbol),
        });
        unsafe { *out_handle = Box::into_raw(handle) };
        ORDERBOOK_STATUS_OK
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn orderbook_free(handle: *mut OrderBookHandle) {
    if !handle.is_null() {
        let _ = catch_unwind(AssertUnwindSafe(|| unsafe {
            drop(Box::from_raw(handle));
        }));
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn orderbook_set_tick_size(
    handle: *mut OrderBookHandle,
    tick_size: u64,
) -> i32 {
    guard(|| {
        let Some(h) = (unsafe { handle.as_mut() }) else {
            return ORDERBOOK_STATUS_NULL_POINTER;
        };
        h.book.set_tick_size(u128::from(tick_size));
        ORDERBOOK_STATUS_OK
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn orderbook_set_lot_size(
    handle: *mut OrderBookHandle,
    lot_size: u64,
) -> i32 {
    guard(|| {
        let Some(h) = (unsafe { handle.as_mut() }) else {
            return ORDERBOOK_STATUS_NULL_POINTER;
        };
        h.book.set_lot_size(lot_size);
        ORDERBOOK_STATUS_OK
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn orderbook_set_stp_mode(handle: *mut OrderBookHandle, stp_mode: u8) -> i32 {
    guard(|| {
        let Some(h) = (unsafe { handle.as_mut() }) else {
            return ORDERBOOK_STATUS_NULL_POINTER;
        };
        let Some(mode) = parse_stp(stp_mode) else {
            return ORDERBOOK_STATUS_INVALID_ARG;
        };
        h.book.set_stp_mode(mode);
        ORDERBOOK_STATUS_OK
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn orderbook_set_fee_schedule(
    handle: *mut OrderBookHandle,
    maker_bps: i32,
    taker_bps: i32,
) -> i32 {
    guard(|| {
        let Some(h) = (unsafe { handle.as_mut() }) else {
            return ORDERBOOK_STATUS_NULL_POINTER;
        };
        h.book
            .set_fee_schedule(Some(FeeSchedule::new(maker_bps, taker_bps)));
        ORDERBOOK_STATUS_OK
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn orderbook_engage_kill_switch(handle: *const OrderBookHandle) -> i32 {
    guard(|| {
        let Some(h) = (unsafe { handle.as_ref() }) else {
            return ORDERBOOK_STATUS_NULL_POINTER;
        };
        h.book.engage_kill_switch();
        ORDERBOOK_STATUS_OK
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn orderbook_release_kill_switch(handle: *const OrderBookHandle) -> i32 {
    guard(|| {
        let Some(h) = (unsafe { handle.as_ref() }) else {
            return ORDERBOOK_STATUS_NULL_POINTER;
        };
        h.book.release_kill_switch();
        ORDERBOOK_STATUS_OK
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn orderbook_is_kill_switch_engaged(handle: *const OrderBookHandle) -> u8 {
    catch_unwind(AssertUnwindSafe(|| {
        let Some(h) = (unsafe { handle.as_ref() }) else {
            return 0;
        };
        u8::from(h.book.is_kill_switch_engaged())
    }))
    .unwrap_or(0)
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn orderbook_add_limit(
    handle: *const OrderBookHandle,
    order_id: u64,
    price: u64,
    quantity: u64,
    side: u8,
    tif: u8,
    gtd_expiry_ms: u64,
    out_executed_qty: *mut u64,
) -> i32 {
    guard(|| {
        let Some(h) = (unsafe { handle.as_ref() }) else {
            return ORDERBOOK_STATUS_NULL_POINTER;
        };
        let (Some(s), Some(t)) = (parse_side(side), parse_tif(tif, gtd_expiry_ms)) else {
            return ORDERBOOK_STATUS_INVALID_ARG;
        };
        match h.book.add_limit_order_with_result(
            Id::from_u64(order_id),
            u128::from(price),
            quantity,
            s,
            t,
            None,
        ) {
            Ok((_ord, trade_opt)) => {
                if !out_executed_qty.is_null() {
                    let exec = trade_opt
                        .and_then(|tr| tr.match_result.executed_quantity().ok())
                        .map_or(0, |q| q.as_u64());
                    unsafe { *out_executed_qty = exec };
                }
                ORDERBOOK_STATUS_OK
            }
            Err(_) => ORDERBOOK_STATUS_ORDERBOOK_ERROR,
        }
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn orderbook_add_iceberg(
    handle: *const OrderBookHandle,
    order_id: u64,
    price: u64,
    visible_qty: u64,
    hidden_qty: u64,
    side: u8,
    tif: u8,
    gtd_expiry_ms: u64,
) -> i32 {
    guard(|| {
        let Some(h) = (unsafe { handle.as_ref() }) else {
            return ORDERBOOK_STATUS_NULL_POINTER;
        };
        let (Some(s), Some(t)) = (parse_side(side), parse_tif(tif, gtd_expiry_ms)) else {
            return ORDERBOOK_STATUS_INVALID_ARG;
        };
        match h.book.add_iceberg_order(
            Id::from_u64(order_id),
            u128::from(price),
            visible_qty,
            hidden_qty,
            s,
            t,
            None,
        ) {
            Ok(_) => ORDERBOOK_STATUS_OK,
            Err(_) => ORDERBOOK_STATUS_ORDERBOOK_ERROR,
        }
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn orderbook_add_post_only(
    handle: *const OrderBookHandle,
    order_id: u64,
    price: u64,
    quantity: u64,
    side: u8,
    tif: u8,
    gtd_expiry_ms: u64,
) -> i32 {
    guard(|| {
        let Some(h) = (unsafe { handle.as_ref() }) else {
            return ORDERBOOK_STATUS_NULL_POINTER;
        };
        let (Some(s), Some(t)) = (parse_side(side), parse_tif(tif, gtd_expiry_ms)) else {
            return ORDERBOOK_STATUS_INVALID_ARG;
        };
        match h.book.add_post_only_order(
            Id::from_u64(order_id),
            u128::from(price),
            quantity,
            s,
            t,
            None,
        ) {
            Ok(_) => ORDERBOOK_STATUS_OK,
            Err(_) => ORDERBOOK_STATUS_ORDERBOOK_ERROR,
        }
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn orderbook_submit_market(
    handle: *const OrderBookHandle,
    order_id: u64,
    quantity: u64,
    side: u8,
    out_result: *mut OrderBookMatchResult,
) -> i32 {
    guard(|| {
        let Some(h) = (unsafe { handle.as_ref() }) else {
            return ORDERBOOK_STATUS_NULL_POINTER;
        };
        if out_result.is_null() {
            return ORDERBOOK_STATUS_NULL_POINTER;
        }
        let Some(s) = parse_side(side) else {
            return ORDERBOOK_STATUS_INVALID_ARG;
        };
        let Ok(mr) = h
            .book
            .submit_market_order(Id::from_u64(order_id), quantity, s)
        else {
            return ORDERBOOK_STATUS_ORDERBOOK_ERROR;
        };
        let Ok(exec_qty) = mr.executed_quantity() else {
            return ORDERBOOK_STATUS_ORDERBOOK_ERROR;
        };
        let mut notional: u128 = 0;
        for t in mr.trades().as_vec() {
            let Some(prod) = t
                .price()
                .as_u128()
                .checked_mul(u128::from(t.quantity().as_u64()))
            else {
                return ORDERBOOK_STATUS_ORDERBOOK_ERROR;
            };
            let Some(sum) = notional.checked_add(prod) else {
                return ORDERBOOK_STATUS_ORDERBOOK_ERROR;
            };
            notional = sum;
        }
        unsafe {
            *out_result = OrderBookMatchResult {
                executed_quantity: exec_qty.as_u64(),
                remaining_quantity: mr.remaining_quantity().as_u64(),
                trade_count: mr.trades().as_vec().len() as u64,
                quote_notional_lo: notional as u64,
                quote_notional_hi: (notional >> 64) as u64,
                engine_seq: h.book.engine_seq(),
                is_complete: u8::from(mr.is_complete()),
                _pad: [0; 7],
            };
        }
        ORDERBOOK_STATUS_OK
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn orderbook_cancel_order(
    handle: *const OrderBookHandle,
    order_id: u64,
    out_found: *mut u8,
) -> i32 {
    guard(|| {
        let Some(h) = (unsafe { handle.as_ref() }) else {
            return ORDERBOOK_STATUS_NULL_POINTER;
        };
        match h.book.cancel_order(Id::from_u64(order_id)) {
            Ok(opt) => {
                if !out_found.is_null() {
                    unsafe { *out_found = u8::from(opt.is_some()) };
                }
                ORDERBOOK_STATUS_OK
            }
            Err(_) => ORDERBOOK_STATUS_ORDERBOOK_ERROR,
        }
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn orderbook_cancel_all(
    handle: *const OrderBookHandle,
    out_cancelled: *mut u64,
) -> i32 {
    guard(|| {
        let Some(h) = (unsafe { handle.as_ref() }) else {
            return ORDERBOOK_STATUS_NULL_POINTER;
        };
        let n = h.book.cancel_all_orders().cancelled_count() as u64;
        if !out_cancelled.is_null() {
            unsafe { *out_cancelled = n };
        }
        ORDERBOOK_STATUS_OK
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn orderbook_cancel_by_side(
    handle: *const OrderBookHandle,
    side: u8,
    out_cancelled: *mut u64,
) -> i32 {
    guard(|| {
        let Some(h) = (unsafe { handle.as_ref() }) else {
            return ORDERBOOK_STATUS_NULL_POINTER;
        };
        let Some(s) = parse_side(side) else {
            return ORDERBOOK_STATUS_INVALID_ARG;
        };
        let n = h.book.cancel_orders_by_side(s).cancelled_count() as u64;
        if !out_cancelled.is_null() {
            unsafe { *out_cancelled = n };
        }
        ORDERBOOK_STATUS_OK
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn orderbook_best_bid(
    handle: *const OrderBookHandle,
    out_price: *mut u64,
    out_has_value: *mut u8,
) -> i32 {
    guard(|| {
        let Some(h) = (unsafe { handle.as_ref() }) else {
            return ORDERBOOK_STATUS_NULL_POINTER;
        };
        if out_price.is_null() || out_has_value.is_null() {
            return ORDERBOOK_STATUS_NULL_POINTER;
        }
        match h.book.best_bid() {
            Some(p) => {
                let Ok(v) = u64::try_from(p) else {
                    return ORDERBOOK_STATUS_ORDERBOOK_ERROR;
                };
                unsafe {
                    *out_price = v;
                    *out_has_value = 1;
                }
            }
            None => unsafe {
                *out_price = 0;
                *out_has_value = 0;
            },
        }
        ORDERBOOK_STATUS_OK
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn orderbook_best_ask(
    handle: *const OrderBookHandle,
    out_price: *mut u64,
    out_has_value: *mut u8,
) -> i32 {
    guard(|| {
        let Some(h) = (unsafe { handle.as_ref() }) else {
            return ORDERBOOK_STATUS_NULL_POINTER;
        };
        if out_price.is_null() || out_has_value.is_null() {
            return ORDERBOOK_STATUS_NULL_POINTER;
        }
        match h.book.best_ask() {
            Some(p) => {
                let Ok(v) = u64::try_from(p) else {
                    return ORDERBOOK_STATUS_ORDERBOOK_ERROR;
                };
                unsafe {
                    *out_price = v;
                    *out_has_value = 1;
                }
            }
            None => unsafe {
                *out_price = 0;
                *out_has_value = 0;
            },
        }
        ORDERBOOK_STATUS_OK
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn orderbook_spread(
    handle: *const OrderBookHandle,
    out_spread: *mut u64,
    out_has_value: *mut u8,
) -> i32 {
    guard(|| {
        let Some(h) = (unsafe { handle.as_ref() }) else {
            return ORDERBOOK_STATUS_NULL_POINTER;
        };
        if out_spread.is_null() || out_has_value.is_null() {
            return ORDERBOOK_STATUS_NULL_POINTER;
        }
        match h.book.spread() {
            Some(s) => {
                let Ok(v) = u64::try_from(s) else {
                    return ORDERBOOK_STATUS_ORDERBOOK_ERROR;
                };
                unsafe {
                    *out_spread = v;
                    *out_has_value = 1;
                }
            }
            None => unsafe {
                *out_spread = 0;
                *out_has_value = 0;
            },
        }
        ORDERBOOK_STATUS_OK
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn orderbook_mid_price(
    handle: *const OrderBookHandle,
    out_mid: *mut f64,
    out_has_value: *mut u8,
) -> i32 {
    guard(|| {
        let Some(h) = (unsafe { handle.as_ref() }) else {
            return ORDERBOOK_STATUS_NULL_POINTER;
        };
        if out_mid.is_null() || out_has_value.is_null() {
            return ORDERBOOK_STATUS_NULL_POINTER;
        }
        match h.book.mid_price() {
            Some(m) => unsafe {
                *out_mid = m;
                *out_has_value = 1;
            },
            None => unsafe {
                *out_mid = 0.0;
                *out_has_value = 0;
            },
        }
        ORDERBOOK_STATUS_OK
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn orderbook_last_trade_price(
    handle: *const OrderBookHandle,
    out_price: *mut u64,
    out_has_value: *mut u8,
) -> i32 {
    guard(|| {
        let Some(h) = (unsafe { handle.as_ref() }) else {
            return ORDERBOOK_STATUS_NULL_POINTER;
        };
        if out_price.is_null() || out_has_value.is_null() {
            return ORDERBOOK_STATUS_NULL_POINTER;
        }
        match h.book.last_trade_price() {
            Some(p) => {
                let Ok(v) = u64::try_from(p) else {
                    return ORDERBOOK_STATUS_ORDERBOOK_ERROR;
                };
                unsafe {
                    *out_price = v;
                    *out_has_value = 1;
                }
            }
            None => unsafe {
                *out_price = 0;
                *out_has_value = 0;
            },
        }
        ORDERBOOK_STATUS_OK
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn orderbook_active_order_count(
    handle: *const OrderBookHandle,
    out_count: *mut u64,
) -> i32 {
    guard(|| {
        let Some(h) = (unsafe { handle.as_ref() }) else {
            return ORDERBOOK_STATUS_NULL_POINTER;
        };
        if out_count.is_null() {
            return ORDERBOOK_STATUS_NULL_POINTER;
        }
        unsafe { *out_count = h.book.active_order_count() as u64 };
        ORDERBOOK_STATUS_OK
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn orderbook_visible_qty_at_price(
    handle: *const OrderBookHandle,
    price: u64,
    side: u8,
    out_qty: *mut u64,
    out_has_value: *mut u8,
) -> i32 {
    guard(|| {
        let Some(h) = (unsafe { handle.as_ref() }) else {
            return ORDERBOOK_STATUS_NULL_POINTER;
        };
        if out_qty.is_null() || out_has_value.is_null() {
            return ORDERBOOK_STATUS_NULL_POINTER;
        }
        let Some(s) = parse_side(side) else {
            return ORDERBOOK_STATUS_INVALID_ARG;
        };
        match h.book.visible_quantity_at_price(u128::from(price), s) {
            Some(q) => unsafe {
                *out_qty = q;
                *out_has_value = 1;
            },
            None => unsafe {
                *out_qty = 0;
                *out_has_value = 0;
            },
        }
        ORDERBOOK_STATUS_OK
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn orderbook_snapshot_json(
    handle: *const OrderBookHandle,
    depth: usize,
    out_buf: *mut u8,
    cap: usize,
    out_len: *mut usize,
) -> i32 {
    guard(|| {
        let Some(h) = (unsafe { handle.as_ref() }) else {
            return ORDERBOOK_STATUS_NULL_POINTER;
        };
        if out_len.is_null() {
            return ORDERBOOK_STATUS_NULL_POINTER;
        }
        let Ok(snap) = h.book.create_snapshot(depth) else {
            return ORDERBOOK_STATUS_ORDERBOOK_ERROR;
        };
        let Ok(json) = serde_json::to_vec(&snap) else {
            return ORDERBOOK_STATUS_ORDERBOOK_ERROR;
        };
        unsafe { *out_len = json.len() };
        if out_buf.is_null() || cap < json.len() {
            return ORDERBOOK_STATUS_BUFFER_TOO_SMALL;
        }
        unsafe {
            core::ptr::copy_nonoverlapping(json.as_ptr(), out_buf, json.len());
        }
        ORDERBOOK_STATUS_OK
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn orderbook_market_impact(
    handle: *const OrderBookHandle,
    quantity: u64,
    side: u8,
    out_impact: *mut OrderBookMarketImpact,
) -> i32 {
    guard(|| {
        let Some(h) = (unsafe { handle.as_ref() }) else {
            return ORDERBOOK_STATUS_NULL_POINTER;
        };
        if out_impact.is_null() {
            return ORDERBOOK_STATUS_NULL_POINTER;
        }
        let Some(s) = parse_side(side) else {
            return ORDERBOOK_STATUS_INVALID_ARG;
        };
        let Ok(mi) = h.book.market_impact(quantity, s) else {
            return ORDERBOOK_STATUS_ORDERBOOK_ERROR;
        };
        let (Ok(worst), Ok(slip)) = (u64::try_from(mi.worst_price), u64::try_from(mi.slippage))
        else {
            return ORDERBOOK_STATUS_ORDERBOOK_ERROR;
        };
        unsafe {
            *out_impact = OrderBookMarketImpact {
                avg_price: mi.avg_price,
                slippage_bps: mi.slippage_bps,
                worst_price: worst,
                slippage: slip,
                levels_consumed: mi.levels_consumed as u64,
                total_quantity_available: mi.total_quantity_available,
            };
        }
        ORDERBOOK_STATUS_OK
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ffi_lifecycle_and_matching() {
        assert_eq!(orderbook_abi_version_major(), 1);
        assert_eq!(orderbook_abi_version_minor(), 0);

        let sym = b"BTC-USD";
        let mut handle: *mut OrderBookHandle = core::ptr::null_mut();
        unsafe {
            assert_eq!(
                orderbook_create(sym.as_ptr(), sym.len(), &mut handle),
                ORDERBOOK_STATUS_OK
            );
            assert!(!handle.is_null());

            let mut exec = 0u64;
            assert_eq!(
                orderbook_add_limit(handle, 1, 50_000, 10, 1, 0, 0, &mut exec),
                ORDERBOOK_STATUS_OK
            );
            assert_eq!(exec, 0);

            assert_eq!(
                orderbook_add_limit(handle, 2, 49_990, 15, 0, 0, 0, &mut exec),
                ORDERBOOK_STATUS_OK
            );

            let mut bid = 0u64;
            let mut has = 0u8;
            assert_eq!(
                orderbook_best_bid(handle, &mut bid, &mut has),
                ORDERBOOK_STATUS_OK
            );
            assert_eq!((has, bid), (1, 49_990));

            let mut mr = OrderBookMatchResult::default();
            assert_eq!(
                orderbook_submit_market(handle, 3, 6, 0, &mut mr),
                ORDERBOOK_STATUS_OK
            );
            assert_eq!(mr.executed_quantity, 6);
            assert_eq!(mr.remaining_quantity, 0);
            assert_eq!(mr.quote_notional_lo, 300_000);
            assert_eq!(mr.is_complete, 1);

            orderbook_free(handle);
        }
    }
}
