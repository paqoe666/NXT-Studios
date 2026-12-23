#![cfg_attr(
    all(target_os = "windows", not(debug_assertions)),
    windows_subsystem = "windows"
)]

mod calculator;

use std::time::Duration;

use calculator::{evaluate, format_value};
use eframe::egui::{
    self, Align, Color32, Context, FontId, Key, Layout, RichText, Stroke, Vec2,
};
use rodio::{OutputStream, OutputStreamHandle, Sink, Source};

const BACKGROUND: Color32 = Color32::from_rgb(10, 8, 18);
const PANEL: Color32 = Color32::from_rgb(22, 16, 29);
const BUTTON: Color32 = Color32::from_rgb(35, 25, 39);
const ACCENT: Color32 = Color32::from_rgb(255, 54, 75);
const TEXT: Color32 = Color32::from_rgb(246, 238, 245);
const MUTED: Color32 = Color32::from_rgb(157, 139, 158);

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([430.0, 760.0])
            .with_min_inner_size([360.0, 600.0])
            .with_title("CalcRust — Cosmic Calculator"),
        ..Default::default()
    };

    eframe::run_native(
        "CalcRust",
        options,
        Box::new(|creation_context| Ok(Box::new(CalcRustApp::new(creation_context)))),
    )
}

struct Audio {
    _stream: OutputStream,
    handle: OutputStreamHandle,
}

impl Audio {
    fn new() -> Result<Self, String> {
        let (stream, handle) =
            OutputStream::try_default().map_err(|error| error.to_string())?;
        Ok(Self {
            _stream: stream,
            handle,
        })
    }

    fn play_click(&self) -> Result<(), String> {
        let sink = Sink::try_new(&self.handle).map_err(|error| error.to_string())?;
        sink.append(
            rodio::source::SineWave::new(660.0)
                .take_duration(Duration::from_millis(45))
                .amplify(0.035),
        );
        sink.detach();
        Ok(())
    }
}

struct HistoryEntry {
    expression: String,
    result: String,
}

struct CalcRustApp {
    expression: String,
    error: Option<String>,
    history: Vec<HistoryEntry>,
    degrees: bool,
    sound_enabled: bool,
    audio: Option<Audio>,
    audio_error: Option<String>,
    just_evaluated: bool,
}

impl CalcRustApp {
    fn new(_creation_context: &eframe::CreationContext<'_>) -> Self {
        let (audio, audio_error) = match Audio::new() {
            Ok(audio) => (Some(audio), None),
            Err(error) => {
                eprintln!("Не удалось включить звук CalcRust: {error}");
                (None, Some(error))
            }
        };

        Self {
            expression: String::new(),
            error: None,
            history: Vec::new(),
            degrees: true,
            sound_enabled: true,
            audio,
            audio_error,
            just_evaluated: false,
        }
    }

    fn activate(&mut self, label: &str) {
        self.error = None;
        if self.sound_enabled {
            let audio_result = self.audio.as_ref().map(Audio::play_click);
            if let Some(Err(error)) = audio_result {
                eprintln!("Не удалось воспроизвести звук CalcRust: {error}");
                self.audio_error = Some(error);
                self.audio = None;
            }
        }

        match label {
            "AC" => {
                self.expression.clear();
                self.just_evaluated = false;
            }
            "⌫" => {
                self.expression.pop();
                self.just_evaluated = false;
            }
            "=" => self.calculate(),
            "±" => {
                if !self.expression.is_empty() {
                    self.expression = format!("-({})", self.expression);
                    self.just_evaluated = false;
                }
            }
            "sin" | "cos" | "tan" | "asin" | "acos" | "atan" | "sqrt" | "ln"
            | "log" | "log2" | "abs" | "exp" | "floor" | "ceil" => {
                self.append(&format!("{label}("), true);
            }
            "√" => self.append("sqrt(", true),
            "π" => self.append("pi", true),
            "×" => self.append("*", false),
            "÷" => self.append("/", false),
            "−" => self.append("-", false),
            "+" | "^" | "%" | "!" | "(" | ")" | "." | "," | "0" | "1" | "2"
            | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "e" => {
                self.append(label, matches!(label, "e" | "("));
            }
            _ => {}
        }
    }

    fn append(&mut self, text: &str, starts_new: bool) {
        if self.just_evaluated {
            if starts_new {
                self.expression.clear();
            }
            self.just_evaluated = false;
        }
        self.expression.push_str(text);
    }

    fn calculate(&mut self) {
        if self.expression.trim().is_empty() {
            return;
        }
        match evaluate(&self.expression, self.degrees) {
            Ok(value) => {
                let result = format_value(value);
                self.history.insert(
                    0,
                    HistoryEntry {
                        expression: self.expression.clone(),
                        result: result.clone(),
                    },
                );
                self.history.truncate(8);
                self.expression = result;
                self.just_evaluated = true;
            }
            Err(error) => self.error = Some(error),
        }
    }

    fn handle_keyboard(&mut self, context: &Context) {
        let events = context.input(|input| input.events.clone());
        for event in events {
            match event {
                egui::Event::Text(text) => {
                    if text.chars().all(|character| {
                        character.is_ascii_digit()
                            || matches!(
                                character,
                                '.' | '+' | '-' | '*' | '/' | '^' | '%' | '!' | '(' | ')' | ','
                            )
                    }) {
                        self.append(&text, text.chars().any(|character| character.is_ascii_digit()));
                    }
                }
                egui::Event::Key {
                    key: Key::Enter,
                    pressed: true,
                    ..
                } => self.activate("="),
                egui::Event::Key {
                    key: Key::Backspace,
                    pressed: true,
                    ..
                } => self.activate("⌫"),
                egui::Event::Key {
                    key: Key::Escape,
                    pressed: true,
                    ..
                } => self.activate("AC"),
                _ => {}
            }
        }
    }

    fn draw_stars(&self, context: &Context) {
        let screen = context.screen_rect();
        let painter = context.layer_painter(egui::LayerId::background());
        painter.rect_filled(screen, 0.0, BACKGROUND);

        for index in 0..90 {
            let x_seed = (index * 73 + 19) % 997;
            let y_seed = (index * 137 + 41) % 991;
            let x = screen.left() + screen.width() * x_seed as f32 / 997.0;
            let y = screen.top() + screen.height() * y_seed as f32 / 991.0;
            let radius = if index % 9 == 0 { 1.5 } else { 0.8 };
            let alpha = if index % 4 == 0 { 150 } else { 75 };
            painter.circle_filled(
                egui::pos2(x, y),
                radius,
                Color32::from_rgba_unmultiplied(255, 220, 233, alpha),
            );
        }
    }

    fn draw_button(
        &mut self,
        ui: &mut egui::Ui,
        label: &str,
        kind: ButtonKind,
        width: f32,
    ) {
        let button = egui::Button::new(
            RichText::new(label)
                .font(FontId::proportional(if label.len() > 2 { 15.0 } else { 21.0 }))
                .color(if kind == ButtonKind::Accent {
                    TEXT
                } else {
                    Color32::from_rgb(225, 213, 227)
                }),
        )
        .fill(match kind {
            ButtonKind::Accent => ACCENT,
            ButtonKind::Soft => Color32::from_rgb(57, 34, 48),
            ButtonKind::Normal => BUTTON,
        })
        .stroke(Stroke::new(
            1.0,
            if kind == ButtonKind::Accent {
                Color32::from_rgb(255, 104, 119)
            } else {
                Color32::from_rgb(66, 49, 70)
            },
        ))
        .min_size(Vec2::new(width, 48.0));

        if ui.add(button).clicked() {
            self.activate(label);
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ButtonKind {
    Normal,
    Soft,
    Accent,
}

impl eframe::App for CalcRustApp {
    fn update(&mut self, context: &Context, _frame: &mut eframe::Frame) {
        self.handle_keyboard(context);
        self.draw_stars(context);

        egui::CentralPanel::default()
            .frame(egui::Frame::none().inner_margin(egui::Margin::same(20.0)))
            .show(context, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new("✦")
                                .size(24.0)
                                .color(ACCENT)
                                .strong(),
                        );
                        ui.vertical(|ui| {
                            ui.label(
                                RichText::new("CALCRUST")
                                    .size(18.0)
                                    .strong()
                                    .color(TEXT),
                            );
                            ui.label(
                                RichText::new("COSMIC CALCULATOR")
                                    .size(9.0)
                                    .color(MUTED),
                            );
                        });
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            let sound_label = if self.sound_enabled { "♪" } else { "♪×" };
                            if ui
                                .button(RichText::new(sound_label).size(18.0).color(TEXT))
                                .clicked()
                            {
                                self.sound_enabled = !self.sound_enabled;
                            }
                            let angle_label = if self.degrees { "DEG" } else { "RAD" };
                            if ui
                                .button(RichText::new(angle_label).size(12.0).color(TEXT))
                                .clicked()
                            {
                                self.degrees = !self.degrees;
                            }
                        });
                    });

                    ui.add_space(16.0);
                    egui::Frame::none()
                        .fill(PANEL)
                        .stroke(Stroke::new(1.0, Color32::from_rgb(65, 36, 57)))
                        .rounding(egui::Rounding::same(14.0))
                        .inner_margin(egui::Margin::same(16.0))
                        .show(ui, |ui| {
                            ui.set_min_height(112.0);
                            ui.with_layout(
                                Layout::right_to_left(Align::Min).with_main_align(Align::Max),
                                |ui| {
                                    ui.vertical(|ui| {
                                        ui.label(
                                            RichText::new(if self.expression.is_empty() {
                                                "0"
                                            } else {
                                                &self.expression
                                            })
                                            .size(30.0)
                                            .color(TEXT)
                                            .strong(),
                                        );
                                        if let Some(error) = &self.error {
                                            ui.label(
                                                RichText::new(error)
                                                    .size(12.0)
                                                    .color(ACCENT),
                                            );
                                        } else if !self.expression.is_empty() {
                                            if let Ok(value) = evaluate(&self.expression, self.degrees)
                                            {
                                                ui.label(
                                                    RichText::new(format!(
                                                        "= {}",
                                                        format_value(value)
                                                    ))
                                                    .size(14.0)
                                                    .color(MUTED),
                                                );
                                            }
                                        }
                                    });
                                },
                            );
                        });

                    ui.add_space(14.0);
                        let button_width = ((ui.available_width() - 28.0) / 5.0).max(44.0);
                    egui::Grid::new("calculator_buttons")
                        .num_columns(5)
                        .spacing(Vec2::new(7.0, 7.0))
                        .show(ui, |ui| {
                            let rows: [(&[&str], ButtonKind); 8] = [
                                (&["AC", "⌫", "(", ")", "÷"], ButtonKind::Soft),
                                (&["sin", "cos", "tan", "√", "×"], ButtonKind::Soft),
                                (&["7", "8", "9", "^", "−"], ButtonKind::Normal),
                                (&["4", "5", "6", "%", "+"], ButtonKind::Normal),
                                (&["1", "2", "3", "!", "="], ButtonKind::Normal),
                                (&["±", "0", ".", "π", "e"], ButtonKind::Normal),
                                (&["asin", "acos", "atan", "ln", "log"], ButtonKind::Soft),
                                (&["abs", "exp", "floor", "ceil", "log2"], ButtonKind::Soft),
                            ];

                            for (row, kind) in rows.iter() {
                                for label in *row {
                                    let button_kind = if *label == "=" {
                                        ButtonKind::Accent
                                    } else {
                                        match kind {
                                            ButtonKind::Normal => ButtonKind::Normal,
                                            ButtonKind::Soft => ButtonKind::Soft,
                                            ButtonKind::Accent => ButtonKind::Accent,
                                        }
                                    };
                                    self.draw_button(ui, label, button_kind, button_width);
                                }
                                ui.end_row();
                            }
                        });

                    ui.add_space(12.0);
                    if let Some(error) = &self.audio_error {
                        ui.label(
                            RichText::new(format!("Звук недоступен: {error}"))
                                .size(10.0)
                                .color(MUTED),
                        );
                    }
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new("ИСТОРИЯ")
                                .size(10.0)
                                .strong()
                                .color(MUTED),
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui
                                .small_button(RichText::new("⌫ очистить").color(MUTED))
                                .clicked()
                            {
                                self.history.clear();
                            }
                        });
                    });
                    ui.add_space(4.0);
                    if self.history.is_empty() {
                        ui.label(
                            RichText::new("Результаты появятся здесь")
                                .size(11.0)
                                .color(MUTED),
                        );
                    } else {
                        for item in self.history.iter().take(3) {
                            let history_text = format!("{}  =  {}", item.expression, item.result);
                            if ui
                                .selectable_label(
                                    false,
                                    RichText::new(history_text).size(12.0).color(TEXT),
                                )
                                .clicked()
                            {
                                self.expression = item.result.clone();
                                self.error = None;
                                self.just_evaluated = true;
                            }
                        }
                    }

                    if !self.sound_enabled {
                        ui.add_space(4.0);
                        ui.label(
                            RichText::new("Звуки выключены")
                                .size(10.0)
                                .color(MUTED),
                        );
                    }
                });
            });
    }
}
