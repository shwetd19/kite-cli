use super::test_support::*;
use crate::tui::app::App;
use kiteconnect::ticker::TickerEvent;

fn holding(quantity: i64, last: f64) -> crate::tui::data::Holding {
    let mut row = crate::tui::data::test_models::holding();
    row.tradingsymbol = "INFY".into();
    row.exchange = "NSE".into();
    row.instrument_token = 1;
    row.quantity = quantity;
    row.t1_quantity = 0;
    row.collateral_quantity = 0;
    row.mtf = None;
    row.discrepancy = false;
    row.average_price = 100.0;
    row.last_price = last;
    row.close_price = 100.0;
    row
}

/// The INFY rows of the Overview and Portfolio workspaces.
fn holding_lines(app: &mut App) -> Vec<String> {
    ['1', '3']
        .into_iter()
        .map(|workspace| {
            app.on_key(char_key(workspace));
            let screen = screen(app, 200, 50);
            let line = screen.lines().find(|line| line.contains("INFY"));
            line.expect("a holding row").to_string()
        })
        .collect()
}

#[tokio::test]
async fn a_dropped_ticker_leaves_the_polled_price_on_holdings() {
    let mut app = listed_app();
    app.holdings = Some(vec![holding(10, 120.0)]);
    app.on_ws(TickerEvent::Ticks(vec![ltp_tick(1, 120.0)]));
    app.on_ws(TickerEvent::Reconnecting {
        reason: "drop".into(),
        attempt: 1,
        delay: std::time::Duration::from_secs(1),
    });
    app.holdings = Some(vec![holding(10, 80.0)]);

    for line in holding_lines(&mut app) {
        assert!(line.contains("-200.00"), "{line}");
    }

    // The tick from before the drop stays out until a new one arrives.
    app.on_ws(TickerEvent::Connected);
    assert_eq!(app.current_ltp(1), None);
    app.on_ws(TickerEvent::Ticks(vec![ltp_tick(1, 90.0)]));
    assert_eq!(app.current_ltp(1), Some(90.0));
}
