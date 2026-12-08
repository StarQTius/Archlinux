use sysinfo::Components;
use std::thread;
use std::time::Duration;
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

        let cpu_temps: Vec<f32> = components.iter()
            .filter(|c| {
                let label = c.label().to_lowercase();
                label.starts_with("core")
                    || label.starts_with("cpu")
                    || label.contains("package")
                    || label.contains("k10temp")
                    || label.contains("coretemp")
            })
            .filter_map(|c| c.temperature())
            .collect();

        let cpu_temp = if cpu_temps.is_empty() { 0.0 } else { cpu_temps.iter().sum::<f32>() / cpu_temps.len() as f32 };

        let unit_count = ((cpu_temp - 40.0) / 50.0).clamp(0.0, 1.0) * 19.0;
        let full_unit_count = unit_count.floor() as usize;
        let last_unit_size = ((unit_count - full_unit_count as f32) * units.len() as f32).floor() as usize;
        let bar = full_unit.repeat(full_unit_count) + units[last_unit_size];

        let _ = writeln!(pipe, "thermal ⎸CPU:{:.1}°C <span foreground='#{:02x}{:02x}{:02x}'>{:<20}</span>⎸",
            cpu_temp,
            (unit_count * 25.0).clamp(0.0, 255.0) as u8,
            255 - (unit_count * 10.0).clamp(10.0, 255.0) as u8,
            40,
            bar);

        thread::sleep(Duration::from_millis(500));
    }
}
