#ifndef ORDERBOOK_H
#define ORDERBOOK_H

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

/* ABI version constants */
#define ORDERBOOK_ABI_VERSION_MAJOR 1u
#define ORDERBOOK_ABI_VERSION_MINOR 0u

/* Status codes */
#define ORDERBOOK_STATUS_OK 0
#define ORDERBOOK_STATUS_NULL_POINTER 1
#define ORDERBOOK_STATUS_INVALID_ARG 2
#define ORDERBOOK_STATUS_BUFFER_TOO_SMALL 3
#define ORDERBOOK_STATUS_ORDERBOOK_ERROR 4
#define ORDERBOOK_STATUS_PANIC 5

/* Side values */
#define ORDERBOOK_SIDE_BUY 0u
#define ORDERBOOK_SIDE_SELL 1u

/* TimeInForce values */
#define ORDERBOOK_TIF_GTC 0u
#define ORDERBOOK_TIF_IOC 1u
#define ORDERBOOK_TIF_FOK 2u
#define ORDERBOOK_TIF_DAY 3u
#define ORDERBOOK_TIF_GTD 4u

/* STPMode values */
#define ORDERBOOK_STP_NONE 0u
#define ORDERBOOK_STP_CANCEL_TAKER 1u
#define ORDERBOOK_STP_CANCEL_MAKER 2u
#define ORDERBOOK_STP_CANCEL_BOTH 3u

typedef struct orderbook_t orderbook_t;

typedef struct orderbook_match_result_t {
    uint64_t executed_quantity;
    uint64_t remaining_quantity;
    uint64_t trade_count;
    uint64_t quote_notional_lo;
    uint64_t quote_notional_hi;
    uint64_t engine_seq;
    uint8_t is_complete;
    uint8_t _pad[7];
} orderbook_match_result_t;

typedef struct orderbook_market_impact_t {
    double avg_price;
    double slippage_bps;
    uint64_t worst_price;
    uint64_t slippage;
    uint64_t levels_consumed;
    uint64_t total_quantity_available;
} orderbook_market_impact_t;

uint32_t orderbook_abi_version_major(void);
uint32_t orderbook_abi_version_minor(void);

int32_t orderbook_create(const uint8_t *symbol_ptr,
                         size_t symbol_len,
                         orderbook_t **out_handle);
void orderbook_free(orderbook_t *handle);

int32_t orderbook_set_tick_size(orderbook_t *handle, uint64_t tick_size);
int32_t orderbook_set_lot_size(orderbook_t *handle, uint64_t lot_size);
int32_t orderbook_set_stp_mode(orderbook_t *handle, uint8_t stp_mode);
int32_t orderbook_set_fee_schedule(orderbook_t *handle,
                                   int32_t maker_bps,
                                   int32_t taker_bps);

int32_t orderbook_engage_kill_switch(const orderbook_t *handle);
int32_t orderbook_release_kill_switch(const orderbook_t *handle);
uint8_t orderbook_is_kill_switch_engaged(const orderbook_t *handle);

int32_t orderbook_add_limit(const orderbook_t *handle,
                            uint64_t order_id,
                            uint64_t price,
                            uint64_t quantity,
                            uint8_t side,
                            uint8_t tif,
                            uint64_t gtd_expiry_ms,
                            uint64_t *out_executed_qty);

int32_t orderbook_add_iceberg(const orderbook_t *handle,
                              uint64_t order_id,
                              uint64_t price,
                              uint64_t visible_qty,
                              uint64_t hidden_qty,
                              uint8_t side,
                              uint8_t tif,
                              uint64_t gtd_expiry_ms);

int32_t orderbook_add_post_only(const orderbook_t *handle,
                                uint64_t order_id,
                                uint64_t price,
                                uint64_t quantity,
                                uint8_t side,
                                uint8_t tif,
                                uint64_t gtd_expiry_ms);

int32_t orderbook_submit_market(const orderbook_t *handle,
                                uint64_t order_id,
                                uint64_t quantity,
                                uint8_t side,
                                orderbook_match_result_t *out_result);

int32_t orderbook_cancel_order(const orderbook_t *handle,
                               uint64_t order_id,
                               uint8_t *out_found);
int32_t orderbook_cancel_all(const orderbook_t *handle, uint64_t *out_cancelled);
int32_t orderbook_cancel_by_side(const orderbook_t *handle,
                                 uint8_t side,
                                 uint64_t *out_cancelled);

int32_t orderbook_best_bid(const orderbook_t *handle,
                           uint64_t *out_price,
                           uint8_t *out_has_value);
int32_t orderbook_best_ask(const orderbook_t *handle,
                           uint64_t *out_price,
                           uint8_t *out_has_value);
int32_t orderbook_spread(const orderbook_t *handle,
                         uint64_t *out_spread,
                         uint8_t *out_has_value);
int32_t orderbook_mid_price(const orderbook_t *handle,
                            double *out_mid,
                            uint8_t *out_has_value);
int32_t orderbook_last_trade_price(const orderbook_t *handle,
                                   uint64_t *out_price,
                                   uint8_t *out_has_value);
int32_t orderbook_active_order_count(const orderbook_t *handle,
                                     uint64_t *out_count);
int32_t orderbook_visible_qty_at_price(const orderbook_t *handle,
                                       uint64_t price,
                                       uint8_t side,
                                       uint64_t *out_qty,
                                       uint8_t *out_has_value);

int32_t orderbook_snapshot_json(const orderbook_t *handle,
                                size_t depth,
                                uint8_t *out_buf,
                                size_t cap,
                                size_t *out_len);

int32_t orderbook_market_impact(const orderbook_t *handle,
                                uint64_t quantity,
                                uint8_t side,
                                orderbook_market_impact_t *out_impact);

#ifdef __cplusplus
}
#endif

#endif /* ORDERBOOK_H */
