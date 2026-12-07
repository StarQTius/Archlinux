use sysinfo::{Components, MINIMUM_CPU_UPDATE_INTERVAL};
use std::thread;
use std::fs::OpenOptions;
use std::io::Write;

fn main() {
    let mut components = Components::new_with_refreshed_list().expect("Failed to initialize components");
    let mut pipe = OpenOptions::new()
        .write(true)
        .open("status_bar.pipe")
        .unwrap();

    let units = [" ", "▏", "▎", "▍", "▌", "▋", "▊", "▉"];
    let full_unit = "▉";

    loop {
        components.refresh(false);

        let cpu_temp = components.iter()
            .find(|c| c.label().to_lowercase().contains("cpu") || c.label().to_lowercase().contains("core") || c.label().to_lowercase().contains("package"))
            .and_then(|c| c.temperature())
            .unwrap_or(0.0);

        let unit_count = ((cpu_temp - 50.0) / 40.0).clamp(0.0, 1.0) * 19.0;
        let full_unit_count = unit_count.floor() as usize;
        let last_unit_size = ((unit_count - full_unit_count as f32) * units.len() as f32).floor() as usize;
        let bar = full_unit.repeat(full_unit_count) + units[last_unit_size];

        let _ = writeln!(pipe, "thermal ⎸CPU:{:.1}°C <span foreground='#{:02x}{:02x}{:02x}'>{:<20}</span>⎸",
            cpu_temp,
            (unit_count * 25.0).clamp(0.0, 255.0) as u8,
            255 - (unit_count * 10.0).clamp(10.0, 255.0) as u8,
            40,
            bar);

        thread::sleep(MINIMUM_CPU_UPDATE_INTERVAL);
    }
}
