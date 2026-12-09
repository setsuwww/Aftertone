mod audio;
mod lyrics;
mod visualizer;

use audio::AnalyzedSource;
use lyrics::{LyricLine, parse_lrc};
use visualizer::{VisualShape, Visualizer};

use eframe::egui;
use rfd::FileDialog;
use rodio::{Decoder, DeviceSinkBuilder, MixerDeviceSink, Player};
use std::collections::VecDeque;
use std::fs::File;
use std::io::BufReader;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

struct MusicApp {
    stream: Option<MixerDeviceSink>,
    player: Option<Player>,
    selected_song: Option<PathBuf>,
    error: Option<String>,

    lyrics: Vec<LyricLine>,
    selected_lyrics: Option<PathBuf>,
    shape: VisualShape,

    samples: Arc<Mutex<VecDeque<f32>>>,
    visualizer: Visualizer,
}

impl Default for MusicApp {
    fn default() -> Self {
        Self {
            stream: DeviceSinkBuilder::open_default_sink().ok(),
            player: None,
            selected_song: None,
            error: None,

            lyrics: Vec::new(),
            selected_lyrics: None,
            shape: VisualShape::Star,

            samples: Arc::new(Mutex::new(VecDeque::new())),
            visualizer: Visualizer::new(),
        }
    }
}

impl MusicApp {
    fn choose_song(&mut self) {
        if let Some(path) = FileDialog::new()
            .add_filter("Audio", &["mp3", "wav", "flac"])
            .pick_file()
        {
            self.selected_song = Some(path);
            self.player = None;
            self.error = None;

            if let Ok(mut samples) = self.samples.lock() {
                samples.clear();
            }

            self.visualizer.bands.fill(0.0);
        }
    }

    fn choose_lyrics(&mut self) {
        if let Some(path) = FileDialog::new().add_filter("Lyrics", &["lrc"]).pick_file() {
            match std::fs::read_to_string(&path) {
                Ok(content) => {
                    self.lyrics = parse_lrc(&content);
                    self.selected_lyrics = Some(path);
                    self.error = None;
                }
                Err(err) => {
                    self.error = Some(err.to_string());
                }
            }
        }
    }

    fn play_song(&mut self) {
        let Some(path) = &self.selected_song else {
            self.error = Some("Choose a song first.".into());
            return;
        };

        let Some(stream) = &self.stream else {
            self.error = Some("Audio output unavailable.".into());
            return;
        };

        let file = match File::open(path) {
            Ok(file) => file,
            Err(err) => {
                self.error = Some(err.to_string());
                return;
            }
        };

        let source = match Decoder::try_from(BufReader::new(file)) {
            Ok(source) => source,
            Err(err) => {
                self.error = Some(err.to_string());
                return;
            }
        };

        if let Ok(mut samples) = self.samples.lock() {
            samples.clear();
        }

        let analyzed = AnalyzedSource::new(source, Arc::clone(&self.samples));

        let player = Player::connect_new(stream.mixer());

        player.append(analyzed);
        player.play();

        self.player = Some(player);
        self.error = None;
    }

    fn update_visualizer(&mut self) {
        let samples = match self.samples.lock() {
            Ok(buffer) => buffer.iter().copied().collect::<Vec<_>>(),
            Err(_) => return,
        };

        self.visualizer.analyze(&samples);
    }

    fn draw_ascii(&self, ui: &mut egui::Ui) {
        const ROWS: usize = 21;
        const COLS: usize = 49;
        const CHARS: &[u8] = b".,:;!+*#%@";

        for row in 0..ROWS {
            let mut line = String::new();

            for col in 0..COLS {
                let x = (col as f32 / (COLS - 1) as f32) * 2.0 - 1.0;
                let y = 1.0 - (row as f32 / (ROWS - 1) as f32) * 2.0;

                let band_index =
                    (col * self.visualizer.bands.len() / COLS).min(self.visualizer.bands.len() - 1);

                let intensity = self.visualizer.bands[band_index];

                if self.shape.contains(x, y) {
                    let intensity = intensity.clamp(0.0, 1.0);

                    let index = (intensity * (CHARS.len() - 1) as f32) as usize;

                    line.push(CHARS[index] as char);
                } else {
                    line.push(' ');
                }
            }

            ui.monospace(
                egui::RichText::new(line)
                    .size(15.0)
                    .color(egui::Color32::from_rgb(220, 220, 220)),
            );
        }
    }
}

impl eframe::App for MusicApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.update_visualizer();

        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                egui::Frame::new()
                    .fill(egui::Color32::from_rgb(10, 10, 10))
                    .inner_margin(egui::Margin::same(30))
                    .show(ui, |ui| {
                        ui.vertical_centered(|ui| {
                            ui.add_space(35.0);

                            ui.heading(
                                egui::RichText::new("AFTERTONE")
                                    .size(38.0)
                                    .color(egui::Color32::WHITE),
                            );

                            ui.label(
                                egui::RichText::new("A MUSIC VISUAL EXPERIENCE")
                                    .size(11.0)
                                    .color(egui::Color32::GRAY),
                            );

                            ui.add_space(45.0);

                            ui.label(
                                egui::RichText::new("LIVE FREQUENCY")
                                    .size(11.0)
                                    .color(egui::Color32::GRAY),
                            );

                            ui.add_space(15.0);

                            self.draw_ascii(ui);

                            ui.add_space(15.0);

                            ui.horizontal(|ui| {
                                if ui
                                    .selectable_label(self.shape == VisualShape::Star, "★ Star")
                                    .clicked()
                                {
                                    self.shape = VisualShape::Star;
                                }

                                if ui
                                    .selectable_label(self.shape == VisualShape::Heart, "♥ Heart")
                                    .clicked()
                                {
                                    self.shape = VisualShape::Heart;
                                }

                                if ui
                                    .selectable_label(self.shape == VisualShape::Circle, "● Circle")
                                    .clicked()
                                {
                                    self.shape = VisualShape::Circle;
                                }

                                if ui
                                    .selectable_label(self.shape == VisualShape::Spiral, "◎ Spiral")
                                    .clicked()
                                {
                                    self.shape = VisualShape::Spiral;
                                }
                            });

                            if ui.button("＋ Load Lyrics (.lrc)").clicked() {
                                self.choose_lyrics();
                            }

                            ui.add_space(35.0);

                            let song_name = self
                                .selected_song
                                .as_ref()
                                .and_then(|p| p.file_name())
                                .and_then(|n| n.to_str())
                                .unwrap_or("No song selected");

                            ui.label(egui::RichText::new(song_name).color(egui::Color32::WHITE));

                            ui.add_space(15.0);

                            let position = self
                                .player
                                .as_ref()
                                .map(|player| player.get_pos())
                                .unwrap_or_default();

                            let current_lyric = self
                                .lyrics
                                .iter()
                                .take_while(|line| line.time <= position)
                                .last()
                                .map(|line| line.text.as_str())
                                .unwrap_or("Waiting for lyrics...");

                            ui.add_space(35.0);

                            ui.label(
                                egui::RichText::new(current_lyric)
                                    .size(20.0)
                                    .color(egui::Color32::WHITE),
                            );

                            if ui.button("＋ Choose Music").clicked() {
                                self.choose_song();
                            }

                            ui.horizontal(|ui| {
                                if ui.button("▶ Play").clicked() {
                                    self.play_song();
                                }

                                if ui.button("Ⅱ Pause").clicked() {
                                    if let Some(player) = &self.player {
                                        player.pause();
                                    }
                                }

                                if ui.button("▶ Resume").clicked() {
                                    if let Some(player) = &self.player {
                                        player.play();
                                    }
                                }

                                if ui.button("■ Stop").clicked() {
                                    if let Some(player) = &self.player {
                                        player.stop();
                                    }

                                    self.player = None;
                                    self.visualizer.bands.fill(0.0);
                                }
                            });

                            if let Some(error) = &self.error {
                                ui.colored_label(egui::Color32::RED, error);
                            }

                            ui.add_space(30.0);

                            ui.label(
                                egui::RichText::new("WALAU PUN PERIH, KU COBA MENGERTI.")
                                    .size(16.0)
                                    .color(egui::Color32::LIGHT_GRAY),
                            );
                        });
                    });
            });

        ui.ctx().request_repaint_after(Duration::from_millis(16));
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1100.0, 850.0])
            .with_min_inner_size([750.0, 650.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Aftertone",
        options,
        Box::new(|_cc| Ok(Box::new(MusicApp::default()))),
    )
}
