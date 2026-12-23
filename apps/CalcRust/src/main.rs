#![cfg_attr(
    all(target_os = "windows", not(debug_assertions)),
    windows_subsystem = "windows"
)]

mod calculator;

use std::time::Duration;

use calculator::{evaluate, format_value};
use eframe::egui::{
    self, Align, Align2, Color32, Context, FontId, Key, Layout, RichText, Sense, Stroke, Vec2,
};
use rodio::{OutputStream, OutputStreamHandle, Sink, Source};

const BACKGROUND: Color32 = Color32::from_rgb(8, 8, 15);
const PANEL: Color32 = Color32::from_rgb(19, 15, 25);
const PANEL_EDGE: Color32 = Color32::from_rgb(55, 33, 48);
const BUTTON: Color32 = Color32::from_rgb(27, 22, 32);
const BUTTON_HOVER: Color32 = Color32::from_rgb(46, 28, 40);
const BUTTON_SOFT: Color32 = Color32::from_rgb(43, 24, 37);
const ACCENT: Color32 = Color32::from_rgb(239, 42, 69);
const ACCENT_BRIGHT: Color32 = Color32::from_rgb(255, 75, 96);
const TEXT: Color32 = Color32::from_rgb(249, 242, 247);
const MUTED: Color32 = Color32::from_rgb(158, 143, 162);

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([430.0, 700.0])
            .with_min_inner_size([360.0, 560.0])
            .with_maximized(false)
            .with_fullscreen(false)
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
        let (stream, handle) = OutputStream::try_default().map_err(|error| error.to_string())?;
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
    scientific_mode: bool,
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
        let sound_enabled = audio.is_some();

        Self {
            expression: String::new(),
            error: None,
            history: Vec::new(),
            degrees: true,
            sound_enabled,
            scientific_mode: false,
            audio,
            audio_error,
            just_evaluated: false,
        }
    }

    fn play_click(&mut self) {
        if !self.sound_enabled {
            return;
        }

        let audio_result = self.audio.as_ref().map(Audio::play_click);
        if let Some(Err(error)) = audio_result {
            eprintln!("Не удалось воспроизвести звук CalcRust: {error}");
            self.audio_error = Some(error);
            self.audio = None;
            self.sound_enabled = false;
        }
    }

    fn activate(&mut self, label: &str) {
        self.error = None;
        self.play_click();

        match label {
            "AC" => {
                self.expression.clear();
                self.just_evaluated = false;
            }
            "DEL" => {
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
            "sin" | "cos" | "tan" | "asin" | "acos" | "atan" | "sqrt" | "ln" | "log" | "log2"
            | "abs" | "exp" | "floor" | "ceil" => {
                self.append(&format!("{label}("), true);
            }
            "√" => self.append("sqrt(", true),
            "π" => self.append("pi", true),
            "×" => self.append("*", false),
            "÷" => self.append("/", false),
            "−" => self.append("-", false),
            "+" | "^" | "%" | "!" | "(" | ")" | "." | "," | "0" | "1" | "2" | "3" | "4" | "5"
            | "6" | "7" | "8" | "9" | "e" => {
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
                        self.append(
                            &text,
                            text.chars().any(|character| character.is_ascii_digit()),
                        );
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
                } => self.activate("DEL"),
                egui::Event::Key {
                    key: Key::Escape,
                    pressed: true,
                    ..
                } => self.activate("AC"),
                _ => {}
            }
        }
    }

    fn draw_background(&self, context: &Context) {
        let screen = context.screen_rect();
        let painter = context.layer_painter(egui::LayerId::background());
        let time = context.input(|input| input.time) as f32;

        painter.rect_filled(screen, 0.0, BACKGROUND);

        let glow_center = egui::pos2(
            screen.right() - 70.0 + (time * 0.16).sin() * 12.0,
            screen.top() + 120.0,
        );
        for layer in (0..6).rev() {
            let radius = 70.0 + layer as f32 * 38.0;
            let alpha = (3 + (5 - layer) * 2) as u8;
            painter.circle_filled(
                glow_center,
                radius,
                Color32::from_rgba_unmultiplied(255, 25, 58, alpha),
            );
        }

        let second_glow = egui::pos2(screen.left() + 18.0, screen.bottom() - 60.0);
        for layer in (0..5).rev() {
            painter.circle_filled(
                second_glow,
                45.0 + layer as f32 * 34.0,
                Color32::from_rgba_unmultiplied(125, 31, 77, (2 + (4 - layer) * 2) as u8),
            );
        }

        for index in 0..78 {
            let x_seed = (index * 73 + 19) % 997;
            let y_seed = (index * 137 + 41) % 991;
            let drift = (time * 0.08 + index as f32 * 0.43).sin() * 2.2;
            let x = screen.left() + screen.width() * x_seed as f32 / 997.0 + drift;
            let y = screen.top() + screen.height() * y_seed as f32 / 991.0;
            let twinkle = (time * 1.15 + index as f32 * 0.91).sin().abs();
            let alpha = (28.0 + twinkle * 104.0) as u8;
            let radius = if index % 11 == 0 { 1.5 } else { 0.75 };
            painter.circle_filled(
                egui::pos2(x, y),
                radius,
                Color32::from_rgba_unmultiplied(255, 225, 235, alpha),
            );
        }
    }

    fn draw_header(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            draw_planet_logo(ui);
            ui.add_space(8.0);

            ui.vertical(|ui| {
                ui.label(RichText::new("CALCRUST").size(20.0).strong().color(TEXT));
                ui.label(
                    RichText::new("COSMIC CALCULATOR  ·  NXT STUDIOS")
                        .size(8.5)
                        .color(MUTED),
                );
            });

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if draw_chip(
                    ui,
                    if self.sound_enabled { "♪" } else { "OFF" },
                    40.0,
                    self.sound_enabled,
                    if self.sound_enabled {
                        "Выключить звук"
                    } else {
                        "Включить звук"
                    },
                ) {
                    self.play_click();
                    self.sound_enabled = !self.sound_enabled && self.audio.is_some();
                }

                if draw_chip(
                    ui,
                    "SCI",
                    42.0,
                    self.scientific_mode,
                    "Показать научные функции",
                ) {
                    self.play_click();
                    self.scientific_mode = !self.scientific_mode;
                }

                if draw_chip(
                    ui,
                    if self.degrees { "DEG" } else { "RAD" },
                    44.0,
                    true,
                    "Переключить градусы и радианы",
                ) {
                    self.play_click();
                    self.degrees = !self.degrees;
                }
            });
        });
    }

    fn draw_display(&self, ui: &mut egui::Ui) {
        egui::Frame::none()
            .fill(PANEL)
            .stroke(Stroke::new(1.0_f32, PANEL_EDGE))
            .rounding(egui::Rounding::same(18.0))
            .inner_margin(egui::Margin::same(17.0))
            .show(ui, |ui| {
                ui.set_min_height(116.0);
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("LIVE PREVIEW")
                            .size(9.0)
                            .strong()
                            .color(ACCENT_BRIGHT),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if let Some(error) = &self.audio_error {
                            ui.label(RichText::new("ЗВУК НЕДОСТУПЕН").size(8.0).color(MUTED))
                                .on_hover_text(error.as_str());
                        }
                    });
                });

                ui.add_space(7.0);
                let expression = if self.expression.is_empty() {
                    "ВВЕДИ ВЫРАЖЕНИЕ"
                } else {
                    self.expression.as_str()
                };
                ui.label(RichText::new(expression).size(13.0).color(
                    if self.expression.is_empty() {
                        MUTED
                    } else {
                        Color32::from_rgb(202, 187, 204)
                    },
                ));

                ui.add_space(3.0);
                let preview = if self.expression.is_empty() {
                    "0".to_string()
                } else {
                    evaluate(&self.expression, self.degrees)
                        .map(format_value)
                        .unwrap_or_else(|_| "—".to_string())
                };
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(RichText::new(preview).size(40.0).strong().color(
                        if self.error.is_some() {
                            ACCENT_BRIGHT
                        } else {
                            TEXT
                        },
                    ));
                });

                if let Some(error) = &self.error {
                    ui.label(RichText::new(error).size(11.0).color(ACCENT_BRIGHT));
                }
            });
    }

    fn draw_keypad(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label(RichText::new("CALCULATOR").size(9.0).strong().color(MUTED));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(
                    RichText::new(if self.scientific_mode {
                        "SCIENTIFIC MODE"
                    } else {
                        "BASIC MODE"
                    })
                    .size(8.0)
                    .color(MUTED),
                );
            });
        });
        ui.add_space(7.0);

        let mut rows: Vec<&[&str]> = vec![
            &["AC", "DEL", "(", ")", "÷"],
            &["sin", "cos", "tan", "√", "×"],
            &["7", "8", "9", "^", "−"],
            &["4", "5", "6", "%", "+"],
            &["1", "2", "3", "!", "="],
            &["±", "0", ".", "π", "e"],
        ];
        if self.scientific_mode {
            rows.extend([
                &["asin", "acos", "atan", "ln", "log"][..],
                &["abs", "exp", "floor", "ceil", "log2"][..],
            ]);
        }

        let button_width = ((ui.available_width() - 52.0) / 5.0).max(44.0);
        egui::Frame::none()
            .fill(Color32::from_rgba_unmultiplied(17, 13, 22, 205))
            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(42, 29, 42)))
            .rounding(egui::Rounding::same(17.0))
            .inner_margin(egui::Margin::same(10.0))
            .show(ui, |ui| {
                egui::Grid::new("calculator_buttons")
                    .num_columns(5)
                    .spacing(Vec2::new(8.0, 8.0))
                    .show(ui, |ui| {
                        for row in &rows {
                            for label in *row {
                                self.draw_key(ui, label, button_width);
                            }
                            ui.end_row();
                        }
                    });
            });
    }

    fn draw_key(&mut self, ui: &mut egui::Ui, label: &str, width: f32) {
        let kind = button_kind(label);
        let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 44.0), Sense::click());
        let context = ui.ctx();
        let hover = context.animate_value_with_time(
            response.id.with("hover"),
            if response.hovered() { 1.0 } else { 0.0 },
            0.16,
        );
        let pressed = context.animate_value_with_time(
            response.id.with("pressed"),
            if response.is_pointer_button_down_on() {
                1.0
            } else {
                0.0
            },
            0.08,
        );
        let (base, hover_color, stroke_color) = button_colors(kind);
        let fill = base.lerp_to_gamma(hover_color, hover);
        let button_rect = rect
            .shrink(pressed * 1.2)
            .translate(egui::vec2(0.0, pressed * 1.2));
        let rounding = egui::Rounding::same(12.0);
        let painter = ui.painter();

        if kind == ButtonKind::Accent {
            painter.rect_filled(
                button_rect.expand(2.0 + hover),
                rounding,
                Color32::from_rgba_unmultiplied(ACCENT.r(), ACCENT.g(), ACCENT.b(), 22),
            );
        }
        painter.rect_filled(button_rect, rounding, fill);
        painter.rect_stroke(
            button_rect,
            rounding,
            Stroke::new(
                if hover > 0.1 { 1.1_f32 } else { 0.8_f32 },
                if hover > 0.1 {
                    ACCENT_BRIGHT
                } else {
                    stroke_color
                },
            ),
        );
        painter.line_segment(
            [
                button_rect.left_top() + egui::vec2(12.0, 1.0),
                button_rect.right_top() - egui::vec2(12.0, 1.0),
            ],
            Stroke::new(
                0.8_f32,
                Color32::from_rgba_unmultiplied(255, 225, 238, (18.0 + hover * 34.0) as u8),
            ),
        );

        let font_size = if label.len() > 3 {
            12.0
        } else if label.len() > 1 {
            15.0
        } else {
            20.0
        };
        let text_color = if kind == ButtonKind::Accent {
            Color32::WHITE
        } else if kind == ButtonKind::Utility {
            Color32::from_rgb(247, 215, 226)
        } else {
            TEXT
        };
        painter.text(
            button_rect.center(),
            Align2::CENTER_CENTER,
            label,
            FontId::proportional(font_size),
            text_color,
        );

        if response.clicked() {
            self.activate(label);
        }
    }

    fn draw_history(&mut self, ui: &mut egui::Ui) {
        let entries: Vec<(String, String)> = self
            .history
            .iter()
            .take(3)
            .map(|entry| (entry.expression.clone(), entry.result.clone()))
            .collect();

        let selected = egui::Frame::none()
            .fill(Color32::from_rgba_unmultiplied(18, 14, 23, 205))
            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(40, 29, 42)))
            .rounding(egui::Rounding::same(15.0))
            .inner_margin(egui::Margin::same(13.0))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("RECENT").size(9.0).strong().color(MUTED));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui
                            .add(
                                egui::Button::new(
                                    RichText::new("CLEAR").size(8.0).strong().color(MUTED),
                                )
                                .fill(Color32::from_rgb(32, 23, 34))
                                .stroke(Stroke::new(0.7_f32, PANEL_EDGE))
                                .rounding(egui::Rounding::same(7.0)),
                            )
                            .clicked()
                        {
                            self.play_click();
                            self.history.clear();
                        }
                    });
                });

                ui.add_space(6.0);
                if entries.is_empty() {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("✦").size(14.0).color(ACCENT));
                        ui.vertical(|ui| {
                            ui.label(RichText::new("Пока пусто").size(11.0).color(TEXT));
                            ui.label(
                                RichText::new("Твои расчёты появятся здесь")
                                    .size(9.0)
                                    .color(MUTED),
                            );
                        });
                    });
                    None
                } else {
                    let mut selected = None;
                    for (expression, result) in &entries {
                        if draw_history_row(ui, expression, result) {
                            selected = Some(result.clone());
                        }
                    }
                    selected
                }
            })
            .inner;

        if let Some(result) = selected {
            self.play_click();
            self.expression = result;
            self.error = None;
            self.just_evaluated = true;
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ButtonKind {
    Number,
    Utility,
    Function,
    Operator,
    Accent,
}

fn button_kind(label: &str) -> ButtonKind {
    match label {
        "=" => ButtonKind::Accent,
        "AC" | "DEL" | "(" | ")" => ButtonKind::Utility,
        "sin" | "cos" | "tan" | "√" | "asin" | "acos" | "atan" | "ln" | "log" | "abs" | "exp"
        | "floor" | "ceil" | "log2" => ButtonKind::Function,
        "×" | "÷" | "−" | "+" | "^" | "%" | "!" | "±" => ButtonKind::Operator,
        _ => ButtonKind::Number,
    }
}

fn button_colors(kind: ButtonKind) -> (Color32, Color32, Color32) {
    match kind {
        ButtonKind::Accent => (ACCENT, ACCENT_BRIGHT, Color32::from_rgb(255, 104, 124)),
        ButtonKind::Utility => (
            BUTTON_SOFT,
            Color32::from_rgb(76, 30, 48),
            Color32::from_rgb(101, 48, 65),
        ),
        ButtonKind::Function => (
            Color32::from_rgb(35, 25, 39),
            Color32::from_rgb(62, 30, 48),
            Color32::from_rgb(72, 47, 65),
        ),
        ButtonKind::Operator => (
            Color32::from_rgb(43, 23, 36),
            Color32::from_rgb(75, 28, 46),
            Color32::from_rgb(100, 39, 59),
        ),
        ButtonKind::Number => (BUTTON, BUTTON_HOVER, Color32::from_rgb(53, 42, 58)),
    }
}

fn draw_planet_logo(ui: &mut egui::Ui) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(38.0), Sense::hover());
    let painter = ui.painter();
    let center = rect.center();

    painter.circle_filled(
        center,
        17.0,
        Color32::from_rgba_unmultiplied(239, 42, 69, 24),
    );
    painter.circle_stroke(
        center,
        13.0,
        Stroke::new(1.0_f32, Color32::from_rgb(132, 43, 70)),
    );

    let orbit: Vec<egui::Pos2> = (0..=48)
        .map(|step| {
            let angle = std::f32::consts::TAU * step as f32 / 48.0;
            let x = angle.cos() * 15.0;
            let y = angle.sin() * 6.0;
            egui::pos2(
                center.x + x * 0.87 - y * 0.48,
                center.y + x * 0.48 + y * 0.87,
            )
        })
        .collect();
    painter.add(egui::Shape::line(
        orbit,
        Stroke::new(1.1_f32, Color32::from_rgb(255, 105, 127)),
    ));
    painter.circle_filled(center, 6.5, Color32::from_rgb(229, 48, 76));
    painter.circle_filled(
        center + egui::vec2(-2.2, -2.0),
        2.0,
        Color32::from_rgb(255, 158, 164),
    );
    painter.circle_filled(
        center + egui::vec2(12.0, -6.0),
        1.6,
        Color32::from_rgb(255, 196, 209),
    );
}

fn draw_chip(ui: &mut egui::Ui, label: &str, width: f32, active: bool, tooltip: &str) -> bool {
    ui.add_sized(
        Vec2::new(width, 30.0),
        egui::Button::new(
            RichText::new(label)
                .size(if label == "♪" { 16.0 } else { 9.0 })
                .strong()
                .color(if active { TEXT } else { MUTED }),
        )
        .fill(if active {
            Color32::from_rgb(83, 28, 47)
        } else {
            Color32::from_rgb(29, 23, 34)
        })
        .stroke(Stroke::new(
            0.8_f32,
            if active {
                Color32::from_rgb(137, 48, 69)
            } else {
                Color32::from_rgb(57, 44, 61)
            },
        ))
        .rounding(egui::Rounding::same(9.0)),
    )
    .on_hover_text(tooltip)
    .clicked()
}

fn draw_history_row(ui: &mut egui::Ui, expression: &str, result: &str) -> bool {
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 31.0), Sense::click());
    let hover = ui.ctx().animate_value_with_time(
        response.id.with("history-hover"),
        if response.hovered() { 1.0 } else { 0.0 },
        0.16,
    );
    let fill = Color32::from_rgba_unmultiplied(66, 29, 47, (hover * 160.0) as u8);
    ui.painter()
        .rect_filled(rect, egui::Rounding::same(8.0), fill);
    ui.painter().text(
        rect.left_center() + egui::vec2(10.0, 0.0),
        Align2::LEFT_CENTER,
        expression,
        FontId::proportional(11.0),
        MUTED,
    );
    ui.painter().text(
        rect.right_center() - egui::vec2(10.0, 0.0),
        Align2::RIGHT_CENTER,
        result,
        FontId::proportional(12.0),
        TEXT,
    );
    response.clicked()
}

impl eframe::App for CalcRustApp {
    fn update(&mut self, context: &Context, _frame: &mut eframe::Frame) {
        self.handle_keyboard(context);
        self.draw_background(context);
        context.request_repaint_after(Duration::from_millis(50));

        egui::CentralPanel::default()
            .frame(egui::Frame::none().inner_margin(egui::Margin::same(18.0)))
            .show(context, |ui| {
                egui::ScrollArea::vertical()
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        self.draw_header(ui);
                        ui.add_space(15.0);
                        self.draw_display(ui);
                        ui.add_space(15.0);
                        self.draw_keypad(ui);
                        ui.add_space(13.0);
                        self.draw_history(ui);
                    });
            });
    }
}
