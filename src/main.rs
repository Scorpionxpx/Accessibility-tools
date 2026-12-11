use eframe::egui::{self, pos2, vec2, Align2, Color32, FontId, Rect, Rounding, Sense, Stroke, Vec2};
use serde::{Deserialize, Serialize};
use std::process::Command;
use std::time::{Duration, Instant};

const CONFIG: &str = "config.toml";
const ICONS: [&str; 7] = ["web", "notepad", "photo", "power", "restart", "home", "folder"];
const KINDS: [&str; 5] = [
    "Ouvrir un programme / dossier",
    "Ouvrir un site web",
    "Éteindre l'ordinateur",
    "Redémarrer l'ordinateur",
    "Retour au bureau Windows",
];

#[derive(Deserialize, Serialize, Clone)]
#[serde(tag = "type", rename_all = "lowercase")]
enum Action {
    Launch { path: String, #[serde(default)] args: String },
    Url { url: String },
    Shutdown,
    Restart,
    Exit,
}

#[derive(Deserialize, Serialize, Clone)]
struct Btn {
    label: String,
    #[serde(default = "default_color")]
    color: [u8; 3],
    #[serde(default, skip_serializing_if = "Option::is_none")]
    icon: Option<String>,
    action: Action,
}

fn default_color() -> [u8; 3] { [50, 100, 180] }

#[derive(Deserialize, Serialize, Clone)]
struct Config {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    wallpaper: Option<String>,
    button: Vec<Btn>,
}

fn new_btn() -> Btn {
    Btn {
        label: "Nouveau".into(),
        color: default_color(),
        icon: None,
        action: Action::Launch { path: String::new(), args: String::new() },
    }
}

fn default_config() -> Config {
    let mk = |label: &str, icon: &str, color: [u8; 3], action: Action| Btn {
        label: label.into(),
        color,
        icon: Some(icon.into()),
        action,
    };
    Config {
        wallpaper: None,
        button: vec![
            mk("Internet", "web", [30, 110, 200], Action::Url { url: "https://www.google.fr".into() }),
            mk("Bloc-notes", "notepad", [60, 150, 90], Action::Launch { path: "notepad.exe".into(), args: String::new() }),
            mk("Eteindre", "power", [190, 50, 50], Action::Shutdown),
            mk("Bureau Windows", "home", [90, 90, 90], Action::Exit),
        ],
    }
}

fn load_config() -> Result<Config, String> {
    let t = std::fs::read_to_string(CONFIG).map_err(|e| e.to_string())?;
    toml::from_str(&t).map_err(|e| e.to_string())
}

fn save_config(c: &Config) -> Result<(), String> {
    let t = toml::to_string_pretty(c).map_err(|e| e.to_string())?;
    std::fs::write(CONFIG, t).map_err(|e| e.to_string())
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

fn spawn(c: &mut Command) -> Result<(), String> {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x0800_0000);
    }
    c.spawn().map(|_| ()).map_err(|e| e.to_string())
}

fn run(a: &Action, ctx: &egui::Context) -> Result<(), String> {
    match a {
        Action::Launch { path, args } => {
            if path.trim().is_empty() {
                return Err("Aucun programme défini pour ce bouton".into());
            }
            if (path.contains('\\') || path.contains('/')) && !std::path::Path::new(path).exists() {
                return Err(format!("Introuvable : {path}"));
            }
            let mut c = Command::new("cmd");
            c.args(["/c", "start", "", path]).args(args.split_whitespace());
            spawn(&mut c)
        }
        Action::Url { url } => {
            if url.trim().is_empty() {
                return Err("Aucune adresse définie pour ce bouton".into());
            }
            spawn(Command::new("cmd").args(["/c", "start", "", url]))
        }
        Action::Shutdown => spawn(Command::new("shutdown").args(["/s", "/t", "0"])),
        Action::Restart => spawn(Command::new("shutdown").args(["/r", "/t", "0"])),
        Action::Exit => {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            Ok(())
        }
    }
}

struct App {
    cfg: Config,
    wall: Option<egui::TextureHandle>,
    settings: bool,
    msg: Option<(String, Instant)>,
}

impl App {
    fn home_ui(&mut self, ctx: &egui::Context) {
        let mut todo: Option<Action> = None;
        let mut open = false;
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

            let n = self.cfg.button.len();
            if n > 0 {
                let cols = if n <= 4 { 2 } else { 3 };
                let rows = (n + cols - 1) / cols;
                let (margin, gap) = (100.0, 32.0);
                let cw = (screen.width() - 2.0 * margin - gap * (cols as f32 - 1.0)) / cols as f32;
                let ch = ((screen.height() - 2.0 * margin - gap * (rows as f32 - 1.0)) / rows as f32).min(320.0);
                let total_h = rows as f32 * ch + gap * (rows as f32 - 1.0);
                let top = screen.center().y - total_h / 2.0;

                for (i, b) in self.cfg.button.iter().enumerate() {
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
            }

            let g = Rect::from_min_size(pos2(screen.right() - 250.0, screen.top() + 24.0), vec2(220.0, 64.0));
            let gr = ui.interact(g, ui.id().with("gear"), Sense::click());
            let a = if gr.hovered() { 150 } else { 100 };
            ui.painter().rect_filled(g, Rounding::same(32.0), Color32::from_black_alpha(a));
            ui.painter().text(g.center(), Align2::CENTER_CENTER, "Réglages", FontId::proportional(28.0), Color32::WHITE);
            if gr.clicked() { open = true; }

            if let Some((m, t)) = &self.msg {
                if t.elapsed() < Duration::from_secs(6) {
                    let r = Rect::from_center_size(pos2(screen.center().x, screen.bottom() - 50.0), vec2(screen.width() * 0.7, 60.0));
                    ui.painter().rect_filled(r, Rounding::same(20.0), Color32::from_rgb(170, 40, 40));
                    ui.painter().text(r.center(), Align2::CENTER_CENTER, m, FontId::proportional(24.0), Color32::WHITE);
                    ctx.request_repaint_after(Duration::from_millis(200));
                }
            }
        });
        if open { self.settings = true; }
        if let Some(a) = todo {
            if let Err(e) = run(&a, ctx) {
                self.msg = Some((e, Instant::now()));
            }
        }
    }

    fn settings_ui(&mut self, ctx: &egui::Context) {
        let mut save = false;
        let mut cancel = false;
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Réglages des boutons");
            ui.horizontal(|ui| {
                if ui.button("Enregistrer et retour").clicked() { save = true; }
                if ui.button("Annuler").clicked() { cancel = true; }
                if ui.button("+ Ajouter un bouton").clicked() { self.cfg.button.push(new_btn()); }
            });
            ui.separator();
            let mut remove: Option<usize> = None;
            let mut swap: Option<(usize, usize)> = None;
            let n = self.cfg.button.len();
            egui::ScrollArea::vertical().show(ui, |ui| {
                for (i, b) in self.cfg.button.iter_mut().enumerate() {
                    egui::CollapsingHeader::new(format!("{}. {}", i + 1, b.label)).id_source(i).show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label("Texte :");
                            ui.text_edit_singleline(&mut b.label);
                        });
                        ui.horizontal(|ui| {
                            ui.label("Icône :");
                            let cur = b.icon.clone().unwrap_or_else(|| "(aucune)".into());
                            egui::ComboBox::from_id_source(("icon", i)).selected_text(cur).show_ui(ui, |ui| {
                                if ui.selectable_label(b.icon.is_none(), "(aucune)").clicked() { b.icon = None; }
                                for name in ICONS {
                                    if ui.selectable_label(b.icon.as_deref() == Some(name), name).clicked() {
                                        b.icon = Some(name.to_string());
                                    }
                                }
                            });
                            if ui.button("Image…").clicked() {
                                if let Some(p) = rfd::FileDialog::new().add_filter("Image", &["png", "svg", "jpg"]).pick_file() {
                                    b.icon = Some(p.to_string_lossy().replace('\\', "/"));
                                }
                            }
                        });
                        ui.horizontal(|ui| {
                            ui.label("Couleur :");
                            ui.color_edit_button_srgb(&mut b.color);
                        });
                        let kind = match &b.action {
                            Action::Launch { .. } => 0,
                            Action::Url { .. } => 1,
                            Action::Shutdown => 2,
                            Action::Restart => 3,
                            Action::Exit => 4,
                        };
                        let mut sel = kind;
                        ui.horizontal(|ui| {
                            ui.label("Action :");
                            egui::ComboBox::from_id_source(("act", i)).selected_text(KINDS[kind]).show_ui(ui, |ui| {
                                for (k, nm) in KINDS.iter().enumerate() {
                                    ui.selectable_value(&mut sel, k, *nm);
                                }
                            });
                        });
                        if sel != kind {
                            b.action = match sel {
                                0 => Action::Launch { path: String::new(), args: String::new() },
                                1 => Action::Url { url: "https://".into() },
                                2 => Action::Shutdown,
                                3 => Action::Restart,
                                _ => Action::Exit,
                            };
                        }
                        match &mut b.action {
                            Action::Launch { path, args } => {
                                ui.horizontal(|ui| {
                                    ui.label("Programme :");
                                    ui.text_edit_singleline(path);
                                    if ui.button("Parcourir…").clicked() {
                                        if let Some(p) = rfd::FileDialog::new().pick_file() {
                                            *path = p.to_string_lossy().to_string();
                                        }
                                    }
                                });
                                ui.horizontal(|ui| {
                                    ui.label("Arguments :");
                                    ui.text_edit_singleline(args);
                                });
                            }
                            Action::Url { url } => {
                                ui.horizontal(|ui| {
                                    ui.label("Adresse :");
                                    ui.text_edit_singleline(url);
                                });
                            }
                            _ => {}
                        }
                        ui.horizontal(|ui| {
                            if i > 0 && ui.button("Monter").clicked() { swap = Some((i, i - 1)); }
                            if i + 1 < n && ui.button("Descendre").clicked() { swap = Some((i, i + 1)); }
                            if ui.button("Supprimer").clicked() { remove = Some(i); }
                        });
                    });
                }
            });
            if let Some((a, b)) = swap { self.cfg.button.swap(a, b); }
            if let Some(i) = remove { self.cfg.button.remove(i); }
        });
        if save {
            match save_config(&self.cfg) {
                Ok(()) => self.settings = false,
                Err(e) => self.msg = Some((format!("Enregistrement impossible : {e}"), Instant::now())),
            }
        }
        if cancel {
            if let Ok(c) = load_config() { self.cfg = c; }
            self.settings = false;
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        if self.settings {
            self.settings_ui(ctx);
        } else {
            self.home_ui(ctx);
        }
    }
}

fn main() -> eframe::Result<()> {
    let (cfg, msg) = match load_config() {
        Ok(c) => (c, None),
        Err(e) => (default_config(), Some((format!("config.toml : {e}"), Instant::now()))),
    };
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
            Ok(Box::new(App { cfg, wall, settings: false, msg }))
        }),
    )
}
