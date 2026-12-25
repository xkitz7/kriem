use std::ffi::{CStr, c_char};

#[unsafe(no_mangle)]
pub extern "C" fn kriemrt_panic(message: *const c_char) {
    let message = if message.is_null() {
        "<null>".to_owned()
    } else {
        unsafe { CStr::from_ptr(message) }
            .to_string_lossy()
            .into_owned()
    };
    eprintln!("kriemrt panic: {message}");
}

#[unsafe(no_mangle)]
pub extern "C" fn kriemrt_println(message: *const c_char) {
    let message = if message.is_null() {
        "<null>".to_owned()
    } else {
        unsafe { CStr::from_ptr(message) }
            .to_string_lossy()
            .into_owned()
    };
    println!("{message}");
}

pub fn install_panic_hook() {
    std::panic::set_hook(Box::new(|info| eprintln!("kriemrt panic: {info}")));
}

#[cfg(test)]
mod tests {
    #[test]
    fn panic_hook_can_be_installed() {
        super::install_panic_hook();
    }
}
