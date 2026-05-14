use eframe::egui;

#[derive(Default)]
pub struct ChessBoard {}

impl ChessBoard {
  pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
    let _ = cc;
    Self::default()
  } 
}

impl eframe::App for ChessBoard {
  fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
    let _ = frame;
    egui::CentralPanel::default().show(ctx, |ui| {
      ui.heading("Hello World!");
    });
  }
}