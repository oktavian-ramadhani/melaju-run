use qrcode::render::svg;
use qrcode::QrCode;
use sha2::{Digest, Sha256};

pub fn generate_token() -> String {
    laravel::str::random(48)
}

pub fn sha256_hex(raw: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(raw.as_bytes());
    hex::encode(hasher.finalize())
}

pub fn mask_email(email: &str) -> String {
    let trimmed = email.trim();
    let Some((local, domain)) = trimmed.split_once('@') else {
        return "***".to_owned();
    };
    let mut chars = local.chars();
    let first = chars.next().unwrap_or('*');
    let second = chars.next();
    let prefix = match second {
        Some(ch) if local.chars().count() > 2 => format!("{first}{ch}"),
        _ => format!("{first}"),
    };
    format!("{prefix}***@{domain}")
}

pub fn render_qr_svg(payload: &str) -> String {
    match QrCode::new(payload.as_bytes()) {
        Ok(code) => code
            .render::<svg::Color>()
            .min_dimensions(220, 220)
            .quiet_zone(true)
            .dark_color(svg::Color("#101A42"))
            .light_color(svg::Color("#FFFFFF"))
            .build(),
        Err(_) => String::from(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 220 220\" width=\"220\" height=\"220\"><rect width=\"220\" height=\"220\" fill=\"#FFFFFF\"/><text x=\"16\" y=\"110\" fill=\"#101A42\" font-size=\"14\">QR tidak tersedia</text></svg>",
        ),
    }
}
