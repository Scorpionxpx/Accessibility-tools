use eframe::egui::{self, pos2, vec2, Align2, Color32, FontId, Rect, Rounding, Sense, Stroke, Vec2};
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
    #[serde(default)]
    icon: Option<String>,
    action: Action,
}

fn default_color() -> [u8; 3] { [50, 100, 180] }

#[derive(Deserialize)]
struct Config {
    #[serde(default)]
    wallpaper: Option<String>,
    button: Vec<Btn>,
}

struct App {
    buttons: Vec<Btn>,
    wall: Option<egui::TextureHandle>,
}

fn builtin(name: &str) -> Option<&'static [u8]> {
    Some(match name {
        "web" => &include_bytes!("../icons/web.svg")[..],
        "notepad" => &include_bytes!("../icons/notepad.svg")[..],
        "photo" => &include_bytes!("../icons/photo.svg")[..],
        "power" => &include_bytes!("../icons/power.svg")[..],
        "restart" => &include_bytes!("../icons/restart.svg")[..],
        "home" => &include_bytes!("../icons/home.svg")[..],
        "folder" => &include_bytes!("../icons/folder.svg")[..],
        _ => return None,
    })
}

fn load_wallpaper(ctx: &egui::Context, custom: Option<String>) -> Option<egui::TextureHandle> {
    let path = match custom {
        Some(p) => p,
        None => format!("{}\\Microsoft\\Windows\\Themes\\TranscodedWallpaper", std::env::var("APPDATA").ok()?),
    };
    let bytes = std::fs::read(path).ok()?;
    let img = image::load_from_memory(&bytes).ok()?.thumbnail(1920, 1080).to_rgba8();
    let size = [img.width() as usize, img.height() as usize];
    let ci = egui::ColorImage::from_rgba_unmultiplied(size, img.as_raw());
    Some(ctx.load_texture("wallpaper", ci, Default::default()))
}

fn run(a: &Action, ctx: &egui::Context) {
    match a {
        Action::Launch { path, args } => { let _ = Command::new(path).args(args).spawn(); }
        Action::Url { url } => { let _ = Command::new("cmd").args(["/c", "start", "", url]).spawn(); }
        Action::Shutdown => { let _ = Command::new("shutdown").args(["/s", "/t", "0"]).spawn(); }
        Action::Restart => { let _ = Command::new("shutdown").args(["/r", "/t", "0"]).spawn(); }
        Action::Exit => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        let mut todo: Option<Action> = None;
        egui::CentralPanel::default().frame(egui::Frame::none()).show(ctx, |ui| {
            let screen = ui.max_rect();
            if let Some(t) = &self.wall {
                let ts = t.size_vec2();
                let sc = (screen.width() / ts.x).max(screen.height() / ts.y);
                let uv = Rect::from_center_size(
                    pos2(0.5, 0.5),
                    vec2(screen.width() / (ts.x * sc), screen.height() / (ts.y * sc)),
                );
                ui.painter().image(t.id(), screen, uv, Color32::WHITE);
            } else {
                ui.painter().rect_filled(screen, 0.0, Color32::from_rgb(20, 40, 80));
            }
            ui.painter().rect_filled(screen, 0.0, Color32::from_black_alpha(80));

            let n = self.buttons.len();
            if n == 0 { return; }
            let cols = if n <= 4 { 2 } else { 3 };
            let rows = (n + cols - 1) / cols;
            let (margin, gap) = (80.0, 32.0);
            let cw = (screen.width() - 2.0 * margin - gap * (cols as f32 - 1.0)) / cols as f32;
            let ch = ((screen.height() - 2.0 * margin - gap * (rows as f32 - 1.0)) / rows as f32).min(320.0);
            let total_h = rows as f32 * ch + gap * (rows as f32 - 1.0);
            let top = screen.center().y - total_h / 2.0;

            for (i, b) in self.buttons.iter().enumerate() {
                let (row, col) = (i / cols, i % cols);
                let in_row = cols.min(n - row * cols);
                let row_w = in_row as f32 * cw + gap * (in_row as f32 - 1.0);
                let left = screen.center().x - row_w / 2.0;
                let x = left + col as f32 * (cw + gap);
                let y = top + row as f32 * (ch + gap);
                let rect = Rect::from_min_size(pos2(x, y), vec2(cw, ch));

                let resp = ui.interact(rect, ui.id().with(i), Sense::click());
                let hover = resp.hovered();
                let pressed = resp.is_pointer_button_down_on();
                let r = if pressed { rect.shrink(6.0) } else { rect };
                let boost = if hover { 30 } else { 0 };
                let c = b.color;
                let fill = Color32::from_rgba_unmultiplied(
                    c[0].saturating_add(boost),
                    c[1].saturating_add(boost),
                    c[2].saturating_add(boost),
                    220,
                );
                let round = Rounding::same(36.0);
                ui.painter().rect_filled(r.translate(vec2(0.0, 6.0)), round, Color32::from_black_alpha(60));
                ui.painter().rect_filled(r, round, fill);
                ui.painter().rect_stroke(r, round, Stroke::new(2.0, Color32::from_white_alpha(70)));

                let isz = (r.height() * 0.42).min(r.width() * 0.42);
                let irect = Rect::from_center_size(pos2(r.center().x, r.top() + r.height() * 0.38), Vec2::splat(isz));
                if let Some(name) = &b.icon {
                    if let Some(bytes) = builtin(name) {
                        egui::Image::from_bytes(format!("bytes://{name}.svg"), bytes).paint_at(ui, irect);
                    } else {
                        egui::Image::new(format!("file://{name}")).paint_at(ui, irect);
                    }
                }
                ui.painter().text(
                    pos2(r.center().x, r.bottom() - r.height() * 0.17),
                    Align2::CENTER_CENTER,
                    &b.label,
                    FontId::proportional((ch * 0.14).clamp(28.0, 48.0)),
                    Color32::WHITE,
                );
                if hover { ctx.set_cursor_icon(egui::CursorIcon::PointingHand); }
                if resp.clicked() { todo = Some(b.action.clone()); }
            }
        });
        if let Some(a) = todo { run(&a, ctx); }
    }
}

fn main() -> eframe::Result<()> {
    let txt = std::fs::read_to_string("config.toml").expect("config.toml introuvable");
    let cfg: Config = toml::from_str(&txt).expect("config.toml invalide");
    let opts = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_fullscreen(true).with_decorations(false),
        ..Default::default()
    };
    eframe::run_native(
        "Accessibility Tools",
        opts,
        Box::new(move |cc| {
            egui_extras::install_image_loaders(&cc.egui_ctx);
            let wall = load_wallpaper(&cc.egui_ctx, cfg.wallpaper.clone());
            Ok(Box::new(App { buttons: cfg.button, wall }))
        }),
    )
}
