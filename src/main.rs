use eframe::egui;
use serde::Deserialize;
use std::process::Command;

#[derive(Deserialize, Clone)]
#[serde(tag = "type", rename_all = "lowercase")]
enum Action {
    Launch { path: String, #[serde(default)] args: Vec<String> },
    Url { url: String },
    Shutdown,
    Restart,
    Exit,
}

#[derive(Deserialize, Clone)]
struct Btn {
    label: String,
    #[serde(default = "default_color")]
    color: [u8; 3],
    action: Action,
}

fn default_color() -> [u8; 3] { [50, 100, 180] }

#[derive(Deserialize)]
struct Config { button: Vec<Btn> }

struct App { buttons: Vec<Btn> }

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            let cols = 2usize;
            let avail = ui.available_size();
            let w = avail.x / cols as f32 - 20.0;
            let rows = (self.buttons.len() + cols - 1) / cols;
            let h = (avail.y / rows.max(1) as f32 - 20.0).max(80.0);
            let mut todo: Option<Action> = None;
            egui::Grid::new("g").spacing([16.0, 16.0]).show(ui, |ui| {
                for (i, b) in self.buttons.iter().enumerate() {
                    let c = b.color;
                    let btn = egui::Button::new(
                        egui::RichText::new(&b.label).size(48.0).color(egui::Color32::WHITE),
                    )
                    .fill(egui::Color32::from_rgb(c[0], c[1], c[2]));
                    if ui.add_sized([w, h], btn).clicked() {
                        todo = Some(b.action.clone());
                    }
                    if (i + 1) % cols == 0 { ui.end_row(); }
                }
            });
            if let Some(a) = todo {
                match a {
                    Action::Launch { path, args } => { let _ = Command::new(path).args(args).spawn(); }
                    Action::Url { url } => { let _ = Command::new("cmd").args(["/c", "start", "", &url]).spawn(); }
                    Action::Shutdown => { let _ = Command::new("shutdown").args(["/s", "/t", "0"]).spawn(); }
                    Action::Restart => { let _ = Command::new("shutdown").args(["/r", "/t", "0"]).spawn(); }
                    Action::Exit => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
                }
            }
        });
    }
}

fn main() -> eframe::Result<()> {
    let txt = std::fs::read_to_string("config.toml").expect("config.toml introuvable");
    let cfg: Config = toml::from_str(&txt).expect("config.toml invalide");
    let opts = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_fullscreen(true).with_decorations(false),
        ..Default::default()
    };
    eframe::run_native("Accessibility Tools", opts, Box::new(|_| Ok(Box::new(App { buttons: cfg.button }))))
}
