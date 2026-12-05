package orderbook

import (
	"encoding/json"
	"errors"
	"testing"
)

func TestABIVersion(t *testing.T) {
	major, minor := ABIVersion()
	if major != 1 || minor != 0 {
		t.Fatalf("expected ABI 1.0, got %d.%d", major, minor)
	}
}

func TestOrderBookLifecycleMatchingAndSnapshot(t *testing.T) {
	book, err := New("BTC-USD")
	if err != nil {
		t.Fatalf("New: %v", err)
	}
	defer book.Close()

	if err := book.SetTickSize(1); err != nil {
		t.Fatalf("SetTickSize: %v", err)
	}
	if err := book.SetFeeSchedule(-2, 5); err != nil {
		t.Fatalf("SetFeeSchedule: %v", err)
	}

	if _, err := book.AddLimitOrder(1, 50000, 10, SideSell, TIFGtc, 0); err != nil {
		t.Fatalf("AddLimitOrder 1: %v", err)
	}
	if _, err := book.AddLimitOrder(2, 50010, 20, SideSell, TIFGtc, 0); err != nil {
		t.Fatalf("AddLimitOrder 2: %v", err)
	}
	if _, err := book.AddLimitOrder(3, 49990, 15, SideBuy, TIFGtc, 0); err != nil {
		t.Fatalf("AddLimitOrder 3: %v", err)
	}

	bid, ok, err := book.BestBid()
	if err != nil || !ok || bid != 49990 {
		t.Fatalf("BestBid = (%d, %v, %v), want (49990, true, nil)", bid, ok, err)
	}
	ask, ok, err := book.BestAsk()
	if err != nil || !ok || ask != 50000 {
		t.Fatalf("BestAsk = (%d, %v, %v), want (50000, true, nil)", ask, ok, err)
	}
	sp, ok, err := book.Spread()
	if err != nil || !ok || sp != 10 {
		t.Fatalf("Spread = (%d, %v, %v), want (10, true, nil)", sp, ok, err)
	}

	impact, err := book.MarketImpact(15, SideBuy)
	if err != nil {
		t.Fatalf("MarketImpact: %v", err)
	}
	if impact.LevelsConsumed != 2 || impact.WorstPrice != 50010 {
		t.Fatalf("unexpected impact: %+v", impact)
	}

	mr, err := book.SubmitMarketOrder(100, 15, SideBuy)
	if err != nil {
		t.Fatalf("SubmitMarketOrder: %v", err)
	}
	if mr.ExecutedQuantity != 15 || !mr.IsComplete || mr.TradeCount != 2 {
		t.Fatalf("unexpected match result: %+v", mr)
	}
	wantNotional := uint64(10*50000 + 5*50010)
	if mr.QuoteNotionalLo != wantNotional {
		t.Fatalf("QuoteNotionalLo = %d, want %d", mr.QuoteNotionalLo, wantNotional)
	}

	raw, err := book.SnapshotJSON(5)
	if err != nil {
		t.Fatalf("SnapshotJSON: %v", err)
	}
	var parsed map[string]any
	if err := json.Unmarshal(raw, &parsed); err != nil {
		t.Fatalf("json.Unmarshal: %v", err)
	}
	if parsed["symbol"] != "BTC-USD" {
		t.Fatalf("expected symbol BTC-USD, got %v", parsed["symbol"])
	}

	found, err := book.CancelOrder(3)
	if err != nil || !found {
		t.Fatalf("CancelOrder(3) = (%v, %v), want (true, nil)", found, err)
	}

	cancelled, err := book.CancelAll()
	if err != nil || cancelled != 1 {
		t.Fatalf("CancelAll = (%d, %v), want (1, nil)", cancelled, err)
	}

	// Close idempotency + ErrClosed guard
	if err := book.Close(); err != nil {
		t.Fatalf("Close 1: %v", err)
	}
	if err := book.Close(); err != nil {
		t.Fatalf("Close 2: %v", err)
	}
	if _, _, err := book.BestBid(); !errors.Is(err, ErrClosed) {
		t.Fatalf("expected ErrClosed after Close, got %v", err)
	}
}
