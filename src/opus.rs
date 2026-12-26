//! Ogg Opus playback. rodio's Symphonia backend demuxes the container but has no Opus decoder.

use std::fs::File;
use std::io::BufReader;
use std::path::{Path, PathBuf};
use std::time::Duration;

use anyhow::{bail, Context, Result};
use ogg::reading::PacketReader;
use rodio::source::SeekError;
use rodio::Source;

const RATE: u32 = 48_000;

/// `.opus`, and `.ogg` / `.oga` files whose first packet is Opus rather than Vorbis.
pub fn is_ogg_opus(path: &Path) -> bool {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    if !matches!(ext.as_str(), "opus" | "ogg" | "oga") {
        return false;
    }
    let Ok(file) = File::open(path) else {
        return ext == "opus";
    };
    let mut reader = PacketReader::new(BufReader::new(file));
    match reader.read_packet() {
        Ok(Some(packet)) => packet.data.starts_with(b"OpusHead"),
        _ => ext == "opus",
    }
}
const MAX_FRAME: usize = 5760;

pub struct OpusSource {
    path: PathBuf,
    reader: PacketReader<BufReader<File>>,
    decoder: opus::Decoder,
    channels: u16,
    pre_skip: u16,
    samples: Vec<f32>,
    index: usize,
    skip: usize,
}

impl OpusSource {
    pub fn open(path: &Path) -> Result<Self> {
        let mut source = Self::open_raw(path)?;
        source.skip = source.pre_skip as usize * source.channels as usize;
        source.fill()?;
        Ok(source)
    }

    fn open_raw(path: &Path) -> Result<Self> {
        let file = File::open(path).with_context(|| format!("open {}", path.display()))?;
        let mut reader = PacketReader::new(BufReader::new(file));
        let head = reader
            .read_packet()
            .context("read OpusHead")?
            .context("missing OpusHead")?;
        let (channels, pre_skip) = parse_head(&head.data)?;
        let tags = reader
            .read_packet()
            .context("read OpusTags")?
            .context("missing OpusTags")?;
        if !tags.data.starts_with(b"OpusTags") {
            bail!("not an Opus stream");
        }
        let ch = if channels == 1 {
            opus::Channels::Mono
        } else {
            opus::Channels::Stereo
        };
        let decoder = opus::Decoder::new(RATE, ch).context("opus decoder")?;
        Ok(Self {
            path: path.to_path_buf(),
            reader,
            decoder,
            channels: channels as u16,
            pre_skip,
            samples: Vec::new(),
            index: 0,
            skip: 0,
        })
    }

    fn fill(&mut self) -> Result<bool> {
        self.samples.clear();
        self.index = 0;
        loop {
            let Some(packet) = self.reader.read_packet().context("read Opus packet")? else {
                return Ok(false);
            };
            if packet.data.is_empty() {
                continue;
            }
            let mut pcm = vec![0f32; MAX_FRAME * self.channels as usize];
            let frames = self
                .decoder
                .decode_float(&packet.data, &mut pcm, false)
                .context("decode Opus")?;
            let mut decoded = frames * self.channels as usize;
            if self.skip > 0 {
                let drop = self.skip.min(decoded);
                self.skip -= drop;
                if drop == decoded {
                    continue;
                }
                pcm.drain(..drop);
                decoded -= drop;
            }
            pcm.truncate(decoded);
            self.samples = pcm;
            return Ok(true);
        }
    }

    fn restart(&mut self) -> Result<()> {
        let fresh = Self::open_raw(&self.path)?;
        self.reader = fresh.reader;
        self.decoder = fresh.decoder;
        self.samples.clear();
        self.index = 0;
        self.skip = self.pre_skip as usize * self.channels as usize;
        Ok(())
    }
}

impl Iterator for OpusSource {
    type Item = f32;

    fn next(&mut self) -> Option<f32> {
        loop {
            if self.index < self.samples.len() {
                let sample = self.samples[self.index];
                self.index += 1;
                return Some(sample);
            }
            match self.fill() {
                Ok(true) => {}
                _ => return None,
            }
        }
    }
}

impl Source for OpusSource {
    fn current_span_len(&self) -> Option<usize> {
        None
    }

    fn channels(&self) -> u16 {
        self.channels
    }

    fn sample_rate(&self) -> u32 {
        RATE
    }

    fn total_duration(&self) -> Option<Duration> {
        None
    }

    fn try_seek(&mut self, pos: Duration) -> Result<(), SeekError> {
        if self.restart().is_err() {
            return Err(SeekError::NotSupported {
                underlying_source: "OpusSource",
            });
        }
        let target = (pos.as_secs_f64() * RATE as f64) as u64 * self.channels as u64;
        let mut left = target;
        while left > 0 {
            if self.next().is_none() {
                break;
            }
            left -= 1;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opus_sine_decodes_and_seeks() {
        let path = std::env::temp_dir().join("coda-opus-sine.opus");
        let made = std::process::Command::new("ffmpeg")
            .args([
                "-hide_banner",
                "-loglevel",
                "error",
                "-f",
                "lavfi",
                "-i",
                "sine=frequency=440:duration=0.4",
                "-c:a",
                "libopus",
                "-y",
            ])
            .arg(&path)
            .status();
        if !matches!(made, Ok(status) if status.success()) {
            return;
        }
        assert!(is_ogg_opus(&path));
        let mut source = OpusSource::open(&path).expect("open opus");
        let n = source.by_ref().take(960).filter(|s| s.abs() > 0.01).count();
        assert!(n > 100, "decoded silence, got {n} loud samples");
        source
            .try_seek(Duration::from_millis(80))
            .expect("seek opus");
        assert!(source.next().is_some());
    }
}

fn parse_head(data: &[u8]) -> Result<(u8, u16)> {
    if data.len() < 19 || !data.starts_with(b"OpusHead") {
        bail!("not an Opus stream");
    }
    let channels = data[9];
    if channels != 1 && channels != 2 {
        bail!("Opus channel mapping is not supported");
    }
    if data[18] != 0 {
        bail!("Opus channel mapping is not supported");
    }
    let pre_skip = u16::from_le_bytes([data[10], data[11]]);
    Ok((channels, pre_skip))
}
