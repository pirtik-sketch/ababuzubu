//! Faster or slower speech without changing its pitch. Short overlapping
//! pieces of the sound are laid closer together (WSOLA): each next piece is
//! taken where it fits the end of the previous one best, and cross-faded in.

/// Length of a piece, of the search for the best fit, and of the cross-fade.
const PIECE: f64 = 0.040;
const SEARCH: f64 = 0.015;
const FADE: f64 = 0.008;

pub struct Stretch {
    channels: usize,
    speed: f64,
    piece: usize,
    search: usize,
    fade: usize,
    input: Vec<f32>,
    /// The end of the last piece, not played yet: it fades into the next one.
    tail: Vec<f32>,
    /// Part of a frame the position is ahead of `input`.
    rest: f64,
}

impl Stretch {
    pub fn new(rate: u32, channels: usize, speed: f32) -> Self {
        let frames = |seconds: f64| ((f64::from(rate) * seconds) as usize).max(4);
        Self {
            channels: channels.max(1),
            speed: f64::from(speed).clamp(0.5, 3.0),
            piece: frames(PIECE),
            search: frames(SEARCH),
            fade: frames(FADE),
            input: Vec::new(),
            tail: Vec::new(),
            rest: 0.0,
        }
    }

    /// Takes interleaved samples and appends what is ready to `out`.
    pub fn process(&mut self, samples: &[f32], out: &mut Vec<f32>) {
        if self.speed == 1.0 {
            out.extend_from_slice(samples);
            return;
        }
        self.input.extend_from_slice(samples);
        let skip = (self.piece - self.fade) as f64 * self.speed;
        let need = (self.piece + self.search).max(skip as usize + 2);
        let ch = self.channels;
        let mut start = 0;
        while self.input.len() / ch - start >= need {
            let input = &self.input[start * ch..];
            if self.tail.is_empty() {
                out.extend_from_slice(&input[..self.fade * ch]);
            }
            let at = if self.tail.is_empty() { 0 } else { best_fit(&self.tail, input, ch, self.search) };
            for (i, old) in self.tail.iter().enumerate() {
                let part = (i / ch) as f32 / self.fade as f32;
                out.push(old * (1.0 - part) + input[at * ch + i] * part);
            }
            let end = at + self.piece - self.fade;
            out.extend_from_slice(&input[(at + self.fade) * ch..end * ch]);
            self.tail.clear();
            self.tail.extend_from_slice(&input[end * ch..(end + self.fade) * ch]);
            let ahead = skip + self.rest;
            self.rest = ahead.fract();
            start += ahead as usize;
        }
        self.input.drain(..start * ch);
    }

    /// The end of the sound: plays out what is still held back.
    pub fn finish(&mut self, out: &mut Vec<f32>) {
        if self.speed == 1.0 || self.input.is_empty() {
            return;
        }
        let silence = vec![0.0; (self.piece + self.search) * self.channels];
        self.process(&silence, out);
        self.input.clear();
        self.tail.clear();
        self.rest = 0.0;
    }
}

/// How many frames into `input` the sound goes on most like `tail`.
/// The first channel and every other frame are enough to tell.
fn best_fit(tail: &[f32], input: &[f32], channels: usize, search: usize) -> usize {
    let mut best = (0, f32::MIN);
    for at in (0..search).step_by(2) {
        let (mut same, mut energy) = (0.0f32, 1e-6f32);
        for i in (0..tail.len()).step_by(channels * 2) {
            let sample = input[at * channels + i];
            same += tail[i] * sample;
            energy += sample * sample;
        }
        let fit = same / energy.sqrt();
        if fit > best.1 {
            best = (at, fit);
        }
    }
    best.0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tone(seconds: usize, channels: usize) -> Vec<f32> {
        (0..48_000 * seconds)
            .flat_map(|i| {
                let v = (i as f32 * 220.0 * std::f32::consts::TAU / 48_000.0).sin() * 0.5;
                std::iter::repeat_n(v, channels)
            })
            .collect()
    }

    fn run(speed: f32, channels: usize) -> Vec<f32> {
        let mut stretch = Stretch::new(48_000, channels, speed);
        let mut out = Vec::new();
        // In chunks, as the decoder delivers them.
        for chunk in tone(4, channels).chunks(960 * channels) {
            stretch.process(chunk, &mut out);
        }
        stretch.finish(&mut out);
        out
    }

    #[test]
    fn the_length_follows_the_speed() {
        for (speed, channels) in [(1.5, 1), (2.0, 1), (2.0, 2), (0.75, 1)] {
            let seconds = run(speed, channels).len() as f32 / channels as f32 / 48_000.0;
            assert!((seconds - 4.0 / speed).abs() < 0.1, "{speed}: {seconds}");
        }
    }

    #[test]
    fn the_pitch_stays() {
        for speed in [1.5, 2.0] {
            let out = run(speed, 1);
            let middle = &out[24_000..72_000];
            let ups = middle.windows(2).filter(|w| w[0] < 0.0 && w[1] >= 0.0).count();
            assert!((214..=226).contains(&ups), "{speed}: {ups} Hz");
            // No gaps and no clicks at the joints.
            let step = middle.windows(2).map(|w| (w[1] - w[0]).abs()).fold(0.0, f32::max);
            assert!(step < 0.05, "{speed}: {step}");
        }
    }

    #[test]
    fn normal_speed_changes_nothing() {
        let input = tone(1, 2);
        let mut out = Vec::new();
        let mut stretch = Stretch::new(48_000, 2, 1.0);
        stretch.process(&input, &mut out);
        stretch.finish(&mut out);
        assert_eq!(out, input);
    }
}
