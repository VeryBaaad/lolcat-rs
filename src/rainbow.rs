pub fn rainbow(freq: f64, i: f64) -> (u8, u8, u8) {
    let red = (freq * i).sin() * 127.0 + 128.0;
    let green = (freq * i + 2.0 * std::f64::consts::PI / 3.0).sin() * 127.0 + 128.0;
    let blue = (freq * i + 4.0 * std::f64::consts::PI / 3.0).sin() * 127.0 + 128.0;
    (red as u8, green as u8, blue as u8)
}

pub fn rgb_to_256(r: u8, g: u8, b: u8) -> u8 {
    if r == g && g == b {
        if r < 8 {
            return 16;
        }
        if r > 248 {
            return 231;
        }
        return (((r as f32 - 8.0) / 247.0) * 24.0).round() as u8 + 232;
    }
    let r_idx = ((r as f32 / 255.0) * 5.0).round() as u8;
    let g_idx = ((g as f32 / 255.0) * 5.0).round() as u8;
    let b_idx = ((b as f32 / 255.0) * 5.0).round() as u8;
    16 + 36 * r_idx + 6 * g_idx + b_idx
}

pub fn is_truecolor_env() -> bool {
    match std::env::var("COLORTERM") {
        Ok(ct) => {
            let ct = ct.to_lowercase();
            ct == "truecolor" || ct == "24bit"
        }
        Err(_) => false,
    }
}
