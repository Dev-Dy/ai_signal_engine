pub fn is_significant_move(prev: f64, current: f64) -> bool {
    let percent_move = ((current - prev).abs() / prev) * 100.0;
    percent_move > 0.1
}