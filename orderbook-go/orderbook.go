// Package orderbook provides idiomatic Go bindings for OrderBook-rs over C11 ABI 1.0.
package orderbook

/*
#cgo pkg-config: orderbook
#include <stdlib.h>
#include "orderbook.h"
*/
import "C"

import (
	"errors"
	"fmt"
	"unsafe"
)

// Sentinel errors returned by OrderBook.
var (
	ErrABIMismatch = errors.New("orderbook: incompatible C ABI major version")
	ErrClosed      = errors.New("orderbook: handle is closed")
)

// StatusError represents a non-OK status code returned by liborderbook.
type StatusError struct {
	Op     string
	Status int32
}

func (e *StatusError) Error() string {
	return fmt.Sprintf("orderbook: %s failed with status=%d", e.Op, e.Status)
}

func checkStatus(op string, st C.int32_t) error {
	if st == C.ORDERBOOK_STATUS_OK {
		return nil
	}
	return &StatusError{Op: op, Status: int32(st)}
}

// ABIVersion returns the (major, minor) version of the linked liborderbook library.
func ABIVersion() (major, minor uint32) {
	return uint32(C.orderbook_abi_version_major()), uint32(C.orderbook_abi_version_minor())
}

// Side is the order side.
type Side uint8

const (
	SideBuy  Side = 0
	SideSell Side = 1
)

// TimeInForce is the order time-in-force policy.
type TimeInForce uint8

const (
	TIFGtc TimeInForce = 0
	TIFIoc TimeInForce = 1
	TIFFok TimeInForce = 2
	TIFDay TimeInForce = 3
	TIFGtd TimeInForce = 4
)

// STPMode is the self-trade prevention mode.
type STPMode uint8

const (
	STPNone        STPMode = 0
	STPCancelTaker STPMode = 1
	STPCancelMaker STPMode = 2
	STPCancelBoth  STPMode = 3
)

// MatchResult summarizes the outcome of a market order match.
type MatchResult struct {
	ExecutedQuantity  uint64
	RemainingQuantity uint64
	TradeCount        uint64
	QuoteNotionalLo   uint64
	QuoteNotionalHi   uint64
	EngineSeq         uint64
	IsComplete        bool
}

// MarketImpact describes the pre-trade market impact of a hypothetical order.
type MarketImpact struct {
	AvgPrice               float64
	SlippageBps            float64
	WorstPrice             uint64
	Slippage               uint64
	LevelsConsumed         uint64
	TotalQuantityAvailable uint64
}

// OrderBook wraps a thread-safe native OrderBook-rs handle.
// Always call Close when finished to release native memory.
type OrderBook struct {
	handle *C.orderbook_t
}

// New creates a new OrderBook for symbol after verifying ABI 1.x compatibility.
func New(symbol string) (*OrderBook, error) {
	major, _ := ABIVersion()
	if major != 1 {
		return nil, fmt.Errorf("%w: expected major 1, got %d", ErrABIMismatch, major)
	}
	if len(symbol) == 0 {
		return nil, &StatusError{Op: "orderbook_create", Status: int32(C.ORDERBOOK_STATUS_INVALID_ARG)}
	}
	cs := C.CBytes([]byte(symbol))
	defer C.free(cs)

	var handle *C.orderbook_t
	if err := checkStatus("orderbook_create", C.orderbook_create((*C.uint8_t)(cs), C.size_t(len(symbol)), &handle)); err != nil {
		return nil, err
	}
	return &OrderBook{handle: handle}, nil
}

// Close frees the underlying native handle. Calling Close multiple times is safe.
func (b *OrderBook) Close() error {
	if b.handle != nil {
		C.orderbook_free(b.handle)
		b.handle = nil
	}
	return nil
}

// SetTickSize configures the price tick size.
func (b *OrderBook) SetTickSize(tickSize uint64) error {
	if b.handle == nil {
		return ErrClosed
	}
	return checkStatus("orderbook_set_tick_size", C.orderbook_set_tick_size(b.handle, C.uint64_t(tickSize)))
}

// SetLotSize configures the quantity lot size.
func (b *OrderBook) SetLotSize(lotSize uint64) error {
	if b.handle == nil {
		return ErrClosed
	}
	return checkStatus("orderbook_set_lot_size", C.orderbook_set_lot_size(b.handle, C.uint64_t(lotSize)))
}

// SetSTPMode configures the self-trade prevention mode.
func (b *OrderBook) SetSTPMode(mode STPMode) error {
	if b.handle == nil {
		return ErrClosed
	}
	return checkStatus("orderbook_set_stp_mode", C.orderbook_set_stp_mode(b.handle, C.uint8_t(mode)))
}

// SetFeeSchedule configures maker and taker fees in basis points (negative = rebate).
func (b *OrderBook) SetFeeSchedule(makerBps, takerBps int32) error {
	if b.handle == nil {
		return ErrClosed
	}
	return checkStatus("orderbook_set_fee_schedule", C.orderbook_set_fee_schedule(b.handle, C.int32_t(makerBps), C.int32_t(takerBps)))
}

// EngageKillSwitch halts new order admission.
func (b *OrderBook) EngageKillSwitch() error {
	if b.handle == nil {
		return ErrClosed
	}
	return checkStatus("orderbook_engage_kill_switch", C.orderbook_engage_kill_switch(b.handle))
}

// ReleaseKillSwitch re-enables new order admission.
func (b *OrderBook) ReleaseKillSwitch() error {
	if b.handle == nil {
		return ErrClosed
	}
	return checkStatus("orderbook_release_kill_switch", C.orderbook_release_kill_switch(b.handle))
}

// IsKillSwitchEngaged returns true if the kill switch is active.
func (b *OrderBook) IsKillSwitchEngaged() bool {
	if b.handle == nil {
		return false
	}
	return C.orderbook_is_kill_switch_engaged(b.handle) != 0
}

// AddLimitOrder adds a limit order and returns any immediately executed quantity.
func (b *OrderBook) AddLimitOrder(orderID, price, quantity uint64, side Side, tif TimeInForce, gtdExpiryMs uint64) (uint64, error) {
	if b.handle == nil {
		return 0, ErrClosed
	}
	var execQty C.uint64_t
	st := C.orderbook_add_limit(
		b.handle,
		C.uint64_t(orderID),
		C.uint64_t(price),
		C.uint64_t(quantity),
		C.uint8_t(side),
		C.uint8_t(tif),
		C.uint64_t(gtdExpiryMs),
		&execQty,
	)
	if err := checkStatus("orderbook_add_limit", st); err != nil {
		return 0, err
	}
	return uint64(execQty), nil
}

// AddIcebergOrder adds an iceberg order with visible and hidden tranches.
func (b *OrderBook) AddIcebergOrder(orderID, price, visibleQty, hiddenQty uint64, side Side, tif TimeInForce, gtdExpiryMs uint64) error {
	if b.handle == nil {
		return ErrClosed
	}
	return checkStatus("orderbook_add_iceberg", C.orderbook_add_iceberg(
		b.handle,
		C.uint64_t(orderID),
		C.uint64_t(price),
		C.uint64_t(visibleQty),
		C.uint64_t(hiddenQty),
		C.uint8_t(side),
		C.uint8_t(tif),
		C.uint64_t(gtdExpiryMs),
	))
}

// AddPostOnlyOrder adds a post-only limit order.
func (b *OrderBook) AddPostOnlyOrder(orderID, price, quantity uint64, side Side, tif TimeInForce, gtdExpiryMs uint64) error {
	if b.handle == nil {
		return ErrClosed
	}
	return checkStatus("orderbook_add_post_only", C.orderbook_add_post_only(
		b.handle,
		C.uint64_t(orderID),
		C.uint64_t(price),
		C.uint64_t(quantity),
		C.uint8_t(side),
		C.uint8_t(tif),
		C.uint64_t(gtdExpiryMs),
	))
}

// SubmitMarketOrder submits a market order and returns the match result.
func (b *OrderBook) SubmitMarketOrder(orderID, quantity uint64, side Side) (MatchResult, error) {
	if b.handle == nil {
		return MatchResult{}, ErrClosed
	}
	var cmr C.orderbook_match_result_t
	st := C.orderbook_submit_market(b.handle, C.uint64_t(orderID), C.uint64_t(quantity), C.uint8_t(side), &cmr)
	if err := checkStatus("orderbook_submit_market", st); err != nil {
		return MatchResult{}, err
	}
	return MatchResult{
		ExecutedQuantity:  uint64(cmr.executed_quantity),
		RemainingQuantity: uint64(cmr.remaining_quantity),
		TradeCount:        uint64(cmr.trade_count),
		QuoteNotionalLo:   uint64(cmr.quote_notional_lo),
		QuoteNotionalHi:   uint64(cmr.quote_notional_hi),
		EngineSeq:         uint64(cmr.engine_seq),
		IsComplete:        cmr.is_complete != 0,
	}, nil
}

// CancelOrder cancels an order by ID and returns whether it existed.
func (b *OrderBook) CancelOrder(orderID uint64) (bool, error) {
	if b.handle == nil {
		return false, ErrClosed
	}
	var found C.uint8_t
	if err := checkStatus("orderbook_cancel_order", C.orderbook_cancel_order(b.handle, C.uint64_t(orderID), &found)); err != nil {
		return false, err
	}
	return found != 0, nil
}

// CancelAll cancels all resting orders and returns the number cancelled.
func (b *OrderBook) CancelAll() (uint64, error) {
	if b.handle == nil {
		return 0, ErrClosed
	}
	var n C.uint64_t
	if err := checkStatus("orderbook_cancel_all", C.orderbook_cancel_all(b.handle, &n)); err != nil {
		return 0, err
	}
	return uint64(n), nil
}

// CancelBySide cancels all resting orders on one side and returns the number cancelled.
func (b *OrderBook) CancelBySide(side Side) (uint64, error) {
	if b.handle == nil {
		return 0, ErrClosed
	}
	var n C.uint64_t
	if err := checkStatus("orderbook_cancel_by_side", C.orderbook_cancel_by_side(b.handle, C.uint8_t(side), &n)); err != nil {
		return 0, err
	}
	return uint64(n), nil
}

// BestBid returns the best bid price and whether any bid exists.
func (b *OrderBook) BestBid() (uint64, bool, error) {
	if b.handle == nil {
		return 0, false, ErrClosed
	}
	var px C.uint64_t
	var has C.uint8_t
	if err := checkStatus("orderbook_best_bid", C.orderbook_best_bid(b.handle, &px, &has)); err != nil {
		return 0, false, err
	}
	return uint64(px), has != 0, nil
}

// BestAsk returns the best ask price and whether any ask exists.
func (b *OrderBook) BestAsk() (uint64, bool, error) {
	if b.handle == nil {
		return 0, false, ErrClosed
	}
	var px C.uint64_t
	var has C.uint8_t
	if err := checkStatus("orderbook_best_ask", C.orderbook_best_ask(b.handle, &px, &has)); err != nil {
		return 0, false, err
	}
	return uint64(px), has != 0, nil
}

// Spread returns the best-ask minus best-bid spread and whether both sides exist.
func (b *OrderBook) Spread() (uint64, bool, error) {
	if b.handle == nil {
		return 0, false, ErrClosed
	}
	var sp C.uint64_t
	var has C.uint8_t
	if err := checkStatus("orderbook_spread", C.orderbook_spread(b.handle, &sp, &has)); err != nil {
		return 0, false, err
	}
	return uint64(sp), has != 0, nil
}

// MidPrice returns the mid price and whether both sides exist.
func (b *OrderBook) MidPrice() (float64, bool, error) {
	if b.handle == nil {
		return 0, false, ErrClosed
	}
	var mid C.double
	var has C.uint8_t
	if err := checkStatus("orderbook_mid_price", C.orderbook_mid_price(b.handle, &mid, &has)); err != nil {
		return 0, false, err
	}
	return float64(mid), has != 0, nil
}

// VisibleQtyAtPrice returns the visible quantity resting at a price level.
func (b *OrderBook) VisibleQtyAtPrice(price uint64, side Side) (uint64, bool, error) {
	if b.handle == nil {
		return 0, false, ErrClosed
	}
	var qty C.uint64_t
	var has C.uint8_t
	if err := checkStatus("orderbook_visible_qty_at_price", C.orderbook_visible_qty_at_price(b.handle, C.uint64_t(price), C.uint8_t(side), &qty, &has)); err != nil {
		return 0, false, err
	}
	return uint64(qty), has != 0, nil
}

// SnapshotJSON returns a JSON-encoded order book snapshot up to depth levels per side.
func (b *OrderBook) SnapshotJSON(depth int) ([]byte, error) {
	if b.handle == nil {
		return nil, ErrClosed
	}
	var needed C.size_t
	st := C.orderbook_snapshot_json(b.handle, C.size_t(depth), nil, 0, &needed)
	if st != C.ORDERBOOK_STATUS_BUFFER_TOO_SMALL && st != C.ORDERBOOK_STATUS_OK {
		return nil, checkStatus("orderbook_snapshot_json", st)
	}
	if needed == 0 {
		return nil, nil
	}
	buf := make([]byte, int(needed))
	st = C.orderbook_snapshot_json(b.handle, C.size_t(depth), (*C.uint8_t)(unsafe.Pointer(&buf[0])), needed, &needed)
	if err := checkStatus("orderbook_snapshot_json", st); err != nil {
		return nil, err
	}
	return buf[:int(needed)], nil
}

// MarketImpact estimates the pre-trade market impact for quantity on side.
func (b *OrderBook) MarketImpact(quantity uint64, side Side) (MarketImpact, error) {
	if b.handle == nil {
		return MarketImpact{}, ErrClosed
	}
	var cmi C.orderbook_market_impact_t
	if err := checkStatus("orderbook_market_impact", C.orderbook_market_impact(b.handle, C.uint64_t(quantity), C.uint8_t(side), &cmi)); err != nil {
		return MarketImpact{}, err
	}
	return MarketImpact{
		AvgPrice:               float64(cmi.avg_price),
		SlippageBps:            float64(cmi.slippage_bps),
		WorstPrice:             uint64(cmi.worst_price),
		Slippage:               uint64(cmi.slippage),
		LevelsConsumed:         uint64(cmi.levels_consumed),
		TotalQuantityAvailable: uint64(cmi.total_quantity_available),
	}, nil
}
