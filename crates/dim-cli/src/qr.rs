//! QR codes drawn in the terminal with half blocks, two modules a cell, so a
//! phone can scan a sign-in off the screen (the `/login` panel and
//! `dimcode login`).

use crate::ui::theme::ansi::{Paint, paint};
use qrcode::{Color, EcLevel, QrCode};

/// Light modules around the code: scanners need a margin, and the terminal's
/// own background may be dark.
const QUIET: usize = 2;

/// The content of a WeChat QR code: `weixin.qq.com` issues the codes of
/// parametric sign-ins, which WeChat scans rather than opens.
pub fn wechat(uri: &str) -> bool {
    url::Url::parse(uri).is_ok_and(|url| url.host_str() == Some("weixin.qq.com"))
}

/// `text` as rows of `▀▄█ ` cells, a cell's foreground being its dark
/// modules; none when `text` is too long for a QR code.
pub fn cells(text: &str) -> Option<Vec<String>> {
    let code = QrCode::with_error_correction_level(text.as_bytes(), EcLevel::L).ok()?;
    let width = code.width();
    let colors = code.to_colors();
    let dark = |x: usize, y: usize| {
        (QUIET..width + QUIET).contains(&x)
            && (QUIET..width + QUIET).contains(&y)
            && colors[(y - QUIET) * width + x - QUIET] == Color::Dark
    };
    let size = width + 2 * QUIET;
    Some(
        (0..size)
            .step_by(2)
            .map(|y| {
                (0..size)
                    .map(|x| match (dark(x, y), dark(x, y + 1)) {
                        (true, true) => '█',
                        (true, false) => '▀',
                        (false, true) => '▄',
                        (false, false) => ' ',
                    })
                    .collect()
            })
            .collect(),
    )
}

/// `rows` painted dark on light with the terminal's black and bright white,
/// whatever its colour scheme, so the code reads the way scanners expect.
pub fn paint_rows(rows: &[String]) -> Vec<String> {
    rows.iter()
        .map(|row| {
            paint(
                row,
                Paint {
                    fg: Some("ansi:0"),
                    bg: Some("ansi:15"),
                    ..Paint::default()
                },
            )
        })
        .collect()
}
