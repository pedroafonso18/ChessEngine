mod board;
use crate::board::board::ChessBoard;

fn main() {
  let native_options = eframe::NativeOptions::default();
  let _ = eframe::run_native(
    "StockCat",
    native_options,
    Box::new(|cc| Ok(Box::new(ChessBoard::new(cc)))),
  );
}
