use rustfft::{Fft, FftPlanner, num_complex::Complex};
use std::sync::Arc;

const FFT_SIZE: usize = 1024;
const BAR_COUNT: usize = 32;

pub struct Visualizer {
    fft: Arc<dyn Fft<f32>>,
    pub bands: Vec<f32>,
}

impl Visualizer {
    pub fn new() -> Self {
        let mut planner = FftPlanner::<f32>::new();
        let fft = planner.plan_fft_forward(FFT_SIZE);

        Self {
            fft,
            bands: vec![0.0; BAR_COUNT],
        }
    }

    pub fn analyze(&mut self, samples: &[f32]) {
        if samples.len() < FFT_SIZE {
            return;
        }

        let mut buffer: Vec<Complex<f32>> = samples
            .iter()
            .rev()
            .take(FFT_SIZE)
            .rev()
            .enumerate()
            .map(|(i, sample)| {
                let window = 0.5
                    * (1.0 - (2.0 * std::f32::consts::PI * i as f32 / (FFT_SIZE - 1) as f32).cos());

                Complex::new(sample * window, 0.0)
            })
            .collect();

        self.fft.process(&mut buffer);

        let magnitudes: Vec<f32> = buffer[1..FFT_SIZE / 2]
            .iter()
            .map(|value| value.norm())
            .collect();

        let max_value = magnitudes
            .iter()
            .copied()
            .fold(0.0_f32, f32::max)
            .max(0.001);

        for band in 0..BAR_COUNT {
            let start = band * magnitudes.len() / BAR_COUNT;
            let end = ((band + 1) * magnitudes.len() / BAR_COUNT).max(start + 1);

            let average = magnitudes[start..end].iter().sum::<f32>() / (end - start) as f32;

            let intensity = (average / max_value).sqrt();

            self.bands[band] = intensity;
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum VisualShape {
    Star,
    Heart,
    Circle,
    Spiral,
}

impl VisualShape {
    pub fn contains(&self, x: f32, y: f32) -> bool {
        match self {
            Self::Star => {
                let angle = y.atan2(x);
                let radius = (x * x + y * y).sqrt();
                let boundary = 0.48 * (0.62 + 0.38 * (5.0 * angle).cos());

                radius < boundary
            }

            Self::Heart => {
                let x2 = x * x;
                let y2 = y * y;

                (x2 + y2 - 1.0).powi(3) - x2 * y2 * y <= 0.0
            }

            Self::Circle => x * x + y * y < 0.55,

            Self::Spiral => {
                let angle = y.atan2(x);
                let radius = (x * x + y * y).sqrt();

                let target = 0.10 + 0.075 * (angle + std::f32::consts::PI);

                (radius - target).abs() < 0.055
            }
        }
    }
}
