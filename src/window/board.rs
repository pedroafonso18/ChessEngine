use egui;
use egui_extras;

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
    egui_extras::install_image_loaders(ctx);
    egui::CentralPanel::default().show(ctx, |ui| {
      ui.heading("Hello World!");
      ui.add(
        egui::Image::new(egui::include_image!("../../resources/board.png"))
      );
    });
  }
}
