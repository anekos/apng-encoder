
use std::env;
use std::fs::{File, OpenOptions};
use std::io::{stdout, BufWriter, Read, Write};
use std::process::exit;

use image::GenericImageView;

use apng_encoder::{Color, Delay, Frame, Meta};
use apng_encoder::Encoder;

mod errors;

use crate::errors::{AppResult, AppError};



#[derive(Clone, Debug, Default, Eq, PartialEq)]
struct EntryParameter {
    delay: Option<Delay>,
    offset: Offset,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct Entry {
    filepath: String,
    parameter: EntryParameter,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
struct Setting {
    default_image: Option<String>,
    entries: Vec<Entry>,
    plays: u32,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
struct Parsed {
    output: Option<String>,
    setting: Setting,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct Image {
    color: Color,
    data: Vec<u8>,
    height: u32,
    width: u32,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
struct Offset {
    x: Option<u32>,
    y: Option<u32>,
}


fn main() {
    if let Err(err) = app() {
        let mut message = err.to_string();
        let mut source = std::error::Error::source(&err);
        while let Some(cause) = source {
            message.push_str(&format!("\n\tcaused by: {}", cause));
            source = cause.source();
        }
        eprintln!("{}\n", message);
        print_usage();
        exit(1);
    }
}

fn print_usage() {
    eprintln!(include_str!("usage.txt"));
}

fn app() -> AppResult<()> {
    let parsed = parse_args()?;

    if let Some(output) = parsed.output {
        let mut file = OpenOptions::new().write(true).create(true).open(output)?;
        compile(&mut file, &parsed.setting)
    } else {
        let out = stdout();
        let mut out = out.lock();
        compile(&mut out, &parsed.setting)
    }
}


fn compile<T: Write>(out: &mut T, setting: &Setting) -> AppResult<()> {
    let mut out = BufWriter::new(out);

    let mut encoder;
    let first_color;

    if let Some(first) = setting.entries.first() {
        let image = load_image(&first.filepath)?;
        let meta = Meta {
            width: image.width,
            height: image.height,
            color: image.color,
            frames: setting.entries.len() as u32,
            plays: Some(setting.plays),
        };
        first_color = image.color;
        encoder = Encoder::create(&mut out, meta)?;
        if let Some(default_image) = setting.default_image.as_ref() {
            encoder.write_default_image(&load_image(default_image)?.data, None, None)?;
        }
        let frame = make_frame(&first.parameter, image.width, image.height);
        encoder.write_frame(&image.data, Some(&frame), None, None)?;
    } else {
        return Err(AppError::NotEnoughArgument);
    }

    for entry in setting.entries.iter().skip(1) {
        let image = load_image(&entry.filepath)?;
        if first_color != image.color {
            return Err(AppError::InterminglingColorType);
        }
        let frame = make_frame(&entry.parameter, image.width, image.height);
        encoder.write_frame(&image.data, Some(&frame), None, None)?;
    }

    encoder.finish()?;

    Ok(())
}


fn parse_args() -> AppResult<Parsed> {
    let mut setting = Setting::default();
    let mut output = None;

    let mut args = env::args().skip(1);
    let mut parameter = EntryParameter::default();

    #[allow(clippy::while_let_on_iterator)]
    while let Some(arg) = args.next() {
        let mut next = || args.next().ok_or(AppError::NotEnoughArgument);

        match &*arg {
            "-h" | "--help" => {
                print_usage();
                exit(0);
            },
            "-d" | "--delay" =>
                parameter.delay = Some(parse_delay(&next()?)?),
            "-p" | "--plays" =>
                setting.plays = next()?.parse()?,
            "-x" =>
                parameter.offset.x = Some(next()?.parse()?),
            "-y" =>
                parameter.offset.y = Some(next()?.parse()?),
            "--default" =>
                setting.default_image = Some(next()?),
            "-o" | "--output" =>
                output = Some(next()?),
            filepath => {
                let entry = Entry {
                    filepath: filepath.to_owned(),
                    parameter: parameter.clone(),
                };
                setting.entries.push(entry);
            }
        }
    }

    Ok(Parsed { setting, output })
}


fn parse_delay(s: &str) -> AppResult<Delay> {
    if let Some(div) = s.find('/') {
        let (numerator, denominator) = s.split_at(div);
        let numerator = numerator.parse()?;
        let denominator = denominator[1..].parse()?;
        return Ok(Delay { numerator, denominator });
    }

    let numerator = s.parse()?;
    Ok(Delay { numerator, denominator: 1000 })
}


fn from_color_type(color_type: image::ColorType) -> AppResult<Color> {
    use image::ColorType::*;

    let result = match color_type {
        L8 => Color::Grayscale(8),
        L16 => Color::Grayscale(16),
        Rgb8 => Color::RGB(8),
        Rgb16 => Color::RGB(16),
        La8 => Color::GrayscaleA(8),
        La16 => Color::GrayscaleA(16),
        Rgba8 => Color::RGBA(8),
        Rgba16 => Color::RGBA(16),
        _ => return Err(AppError::UnsupportedColor),
    };

    Ok(result)
}


fn to_be_bytes(samples: &[u16]) -> Vec<u8> {
    samples.iter().flat_map(|it| it.to_be_bytes()).collect()
}


fn load_image(filepath: &str) -> AppResult<Image> {
    use image::ColorType::*;

    let mut file = File::open(filepath)?;
    let mut buffer = vec![];
    file.read_to_end(&mut buffer)?;
    let image = image::load_from_memory(&buffer)?;
    let (width, height) = image.dimensions();
    let color_type = image.color();
    let color = from_color_type(color_type)?;
    // PNG stores 16-bit samples in big-endian order
    let data = match color_type {
        L16 => to_be_bytes(image.into_luma16().as_raw()),
        La16 => to_be_bytes(image.into_luma_alpha16().as_raw()),
        Rgb16 => to_be_bytes(image.into_rgb16().as_raw()),
        Rgba16 => to_be_bytes(image.into_rgba16().as_raw()),
        _ => image.into_bytes(),
    };
    Ok(Image { width, color, data, height })
}


fn make_frame(param: &EntryParameter, width: u32, height: u32) -> Frame {
    Frame {
        delay: param.delay,
        width: Some(width),
        height: Some(height),
        ..Default::default()
    }
}
