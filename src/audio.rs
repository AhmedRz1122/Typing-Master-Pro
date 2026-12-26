use std::thread;
use std::time::Duration;

pub fn play_click(enabled: bool, freq: f32) {
    if !enabled {
        return;
    }
    let freq = freq.round().clamp(40.0, 2000.0) as u32;
    thread::spawn(move || beep(freq, 25));
}

fn beep(freq: u32, duration_ms: u32) {
    #[cfg(windows)]
    {
        #[link(name = "kernel32")]
        unsafe extern "system" {
            fn Beep(dw_freq: u32, dw_duration: u32) -> i32;
        }
        unsafe {
            Beep(freq, duration_ms);
        }
    }
    #[cfg(not(windows))]
    {
        let _ = (freq, duration_ms);
        print!("\x07");
        let _ = std::io::Write::flush(&mut std::io::stdout());
        thread::sleep(Duration::from_millis(1));
    }
    #[cfg(windows)]
    {
        let _ = Duration::from_millis(u64::from(duration_ms));
    }
}
