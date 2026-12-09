use rodio::{ChannelCount, SampleRate, Source};
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use std::time::Duration;

pub struct AnalyzedSource<S> {
    source: S,
    samples: Arc<Mutex<VecDeque<f32>>>,
}

impl<S> AnalyzedSource<S> {
    pub fn new(source: S, samples: Arc<Mutex<VecDeque<f32>>>) -> Self {
        Self { source, samples }
    }
}

impl<S: Source<Item = f32>> Iterator for AnalyzedSource<S> {
    type Item = f32;

    fn next(&mut self) -> Option<Self::Item> {
        let sample = self.source.next()?;

        if let Ok(mut buffer) = self.samples.lock() {
            buffer.push_back(sample);

            while buffer.len() > 4096 {
                buffer.pop_front();
            }
        }

        Some(sample)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        self.source.size_hint()
    }
}

impl<S: Source<Item = f32>> Source for AnalyzedSource<S> {
    fn current_span_len(&self) -> Option<usize> {
        self.source.current_span_len()
    }

    fn channels(&self) -> ChannelCount {
        self.source.channels()
    }

    fn sample_rate(&self) -> SampleRate {
        self.source.sample_rate()
    }

    fn total_duration(&self) -> Option<Duration> {
        self.source.total_duration()
    }
}
