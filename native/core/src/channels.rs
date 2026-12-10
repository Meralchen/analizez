//! Display-only channel compositing, LUTs and simple channel math.
//!
//! These functions never change the image used for measurement. They build a
//! preview from the RGB channels, with a window (low/high) and a colour lookup
//! table for each channel.

use image::{Rgba, RgbaImage};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lut {
    Gray,
    Red,
    Green,
    Blue,
    Magenta,
    Cyan,
    Yellow,
}

impl Lut {
    pub fn color(self, value: f32) -> [u8; 3] {
        let value = value.clamp(0.0, 1.0);
        let level = (value * 255.0).round() as u8;
        match self {
            Lut::Gray => [level, level, level],
            Lut::Red => [level, 0, 0],
            Lut::Green => [0, level, 0],
            Lut::Blue => [0, 0, level],
            Lut::Magenta => [level, 0, level],
            Lut::Cyan => [0, level, level],
            Lut::Yellow => [level, level, 0],
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ChannelSetting {
    pub enabled: bool,
    pub lut: Lut,
    pub low: f32,
    pub high: f32,
}

impl ChannelSetting {
    pub fn new(lut: Lut) -> Self {
        Self {
            enabled: true,
            lut,
            low: 0.0,
            high: 255.0,
        }
    }

    pub fn windowed(self, value: f32) -> f32 {
        let span = (self.high - self.low).abs().max(1e-6);
        ((value - self.low) / span).clamp(0.0, 1.0)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChannelMode {
    Original,
    Composite,
    Single(crate::Channel),
    Math,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MathOp {
    Subtract,
    Ratio,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MathChannel {
    Red,
    Green,
    Blue,
}

impl MathChannel {
    pub fn channel(self) -> crate::Channel {
        match self {
            MathChannel::Red => crate::Channel::Red,
            MathChannel::Green => crate::Channel::Green,
            MathChannel::Blue => crate::Channel::Blue,
        }
    }

    pub fn index(self) -> usize {
        match self {
            MathChannel::Red => 0,
            MathChannel::Green => 1,
            MathChannel::Blue => 2,
        }
    }
}

pub fn default_settings() -> [ChannelSetting; 3] {
    [
        ChannelSetting::new(Lut::Red),
        ChannelSetting::new(Lut::Green),
        ChannelSetting::new(Lut::Blue),
    ]
}

/// Make a display image for one of the channel modes. The original image is
/// not modified.
pub fn render(
    image: &RgbaImage,
    mode: ChannelMode,
    settings: &[ChannelSetting; 3],
    math_a: MathChannel,
    math_b: MathChannel,
    math_op: MathOp,
) -> RgbaImage {
    let mut out = RgbaImage::new(image.width(), image.height());
    for (x, y, pixel) in image.enumerate_pixels() {
        let rgb = match mode {
            ChannelMode::Original => [pixel[0], pixel[1], pixel[2]],
            ChannelMode::Composite => {
                let mut result = [0u8; 3];
                for (index, setting) in settings.iter().enumerate() {
                    if !setting.enabled {
                        continue;
                    }
                    let value = pixel[index] as f32;
                    let color = setting.lut.color(setting.windowed(value));
                    for channel in 0..3 {
                        result[channel] = result[channel].max(color[channel]);
                    }
                }
                result
            }
            ChannelMode::Single(channel) => {
                let (index, value) = match channel {
                    crate::Channel::Luma => {
                        let luma = 0.299 * pixel[0] as f32
                            + 0.587 * pixel[1] as f32
                            + 0.114 * pixel[2] as f32;
                        (None, luma)
                    }
                    crate::Channel::Red => (Some(0), pixel[0] as f32),
                    crate::Channel::Green => (Some(1), pixel[1] as f32),
                    crate::Channel::Blue => (Some(2), pixel[2] as f32),
                };
                let lut = index
                    .map(|index| settings[index].lut)
                    .unwrap_or(Lut::Gray);
                let window = index
                    .map(|index| settings[index].windowed(value))
                    .unwrap_or((value / 255.0).clamp(0.0, 1.0));
                lut.color(window)
            }
            ChannelMode::Math => {
                let a = pixel[math_a.index()] as f32;
                let b = pixel[math_b.index()] as f32;
                math_color(a, b, math_op)
            }
        };
        out.put_pixel(x, y, Rgba([rgb[0], rgb[1], rgb[2], pixel[3]]));
    }
    out
}

fn math_color(a: f32, b: f32, operation: MathOp) -> [u8; 3] {
    match operation {
        MathOp::Subtract => {
            let value = ((a - b) / 255.0).clamp(-1.0, 1.0);
            if value >= 0.0 {
                let level = (value * 255.0).round() as u8;
                [level, (level as f32 * 0.55) as u8, 0]
            } else {
                let level = (-value * 255.0).round() as u8;
                [0, (level as f32 * 0.45) as u8, level]
            }
        }
        MathOp::Ratio => {
            let value = (a / (b + 1.0)).clamp(0.0, 2.0) / 2.0;
            let level = (value * 255.0).round() as u8;
            [level, level, level]
        }
    }
}

/// Pure math preview values. Subtract is in -1..1, ratio is in 0..1.
/// This is also used by tests and by the CSV export of a channel preview.
pub fn math_values(a: &[f32], b: &[f32], operation: MathOp) -> Vec<f32> {
    a.iter()
        .zip(b.iter())
        .map(|(a, b)| match operation {
            MathOp::Subtract => ((a - b) / 255.0).clamp(-1.0, 1.0),
            MathOp::Ratio => (a / (b + 1.0)).clamp(0.0, 2.0) / 2.0,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn single_channel_uses_its_lut_and_contrast() {
        let mut image = RgbaImage::new(2, 1);
        image.put_pixel(0, 0, Rgba([60, 120, 200, 255]));
        image.put_pixel(1, 0, Rgba([120, 140, 120, 255]));
        let mut settings = default_settings();
        settings[1].low = 100.0;
        settings[1].high = 140.0;
        settings[1].lut = Lut::Magenta;
        let out = render(
            &image,
            ChannelMode::Single(crate::Channel::Green),
            &settings,
            MathChannel::Green,
            MathChannel::Red,
            MathOp::Subtract,
        );
        assert_eq!(out.get_pixel(0, 0)[0], 128);
        assert_eq!(out.get_pixel(0, 0)[1], 0);
        assert_eq!(out.get_pixel(0, 0)[2], 128);
        assert_eq!(out.get_pixel(1, 0)[0], 255);
    }

    #[test]
    fn composite_can_hide_a_channel() {
        let image = RgbaImage::from_pixel(1, 1, Rgba([100, 200, 50, 255]));
        let mut settings = default_settings();
        settings[0].enabled = false;
        let out = render(
            &image,
            ChannelMode::Composite,
            &settings,
            MathChannel::Green,
            MathChannel::Red,
            MathOp::Subtract,
        );
        assert_eq!(out.get_pixel(0, 0)[0], 0);
        assert_eq!(out.get_pixel(0, 0)[1], 200);
        assert_eq!(out.get_pixel(0, 0)[2], 50);
    }

    #[test]
    fn channel_math_has_direction_and_ratio() {
        let a = [100.0, 50.0];
        let b = [40.0, 50.0];
        let subtract = math_values(&a, &b, MathOp::Subtract);
        assert!(subtract[0] > 0.0);
        assert!(subtract[1].abs() < 1e-6);
        let reverse = math_values(&b, &a, MathOp::Subtract);
        assert!(reverse[0] < 0.0);
        let ratio = math_values(&a, &b, MathOp::Ratio);
        assert!(ratio[0] > ratio[1]);
        assert!((ratio[0] - 1.0).abs() < 1e-6);
    }
}
