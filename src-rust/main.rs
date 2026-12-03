#[cfg(target_os = "windows")]
mod input;
#[cfg(target_os = "windows")]
mod windows;

#[cfg(target_os = "windows")]
fn main() {
    windows::run();
}

#[cfg(not(target_os = "windows"))]
fn main() {
    eprintln!(
        "Onee Meta's GPUI shell is currently implemented for Windows. The core is portable and ready for a Linux or Android shell."
    );
}
