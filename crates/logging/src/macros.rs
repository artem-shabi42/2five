//! Logging macro definitions.

/// Log a debug message. Compiles to a no-op in release builds.
#[cfg(debug_assertions)]
#[macro_export]
macro_rules! debug {
    ($($arg:tt)*) => {{
        eprintln!("[DEBUG] {}", format_args!($($arg)*));
    }};
}

/// Release-build no-op that still type-checks its arguments without
/// evaluating them.
#[cfg(not(debug_assertions))]
#[macro_export]
macro_rules! debug {
    ($($arg:tt)*) => {{
        if false {
            eprintln!("[DEBUG] {}", format_args!($($arg)*));
        }
    }};
}

/// Log an informational message.
#[macro_export]
macro_rules! info {
    ($($arg:tt)*) => {{
        eprintln!("[INFO] {}", format_args!($($arg)*));
    }};
}

/// Log a warning message.
#[macro_export]
macro_rules! warn {
    ($($arg:tt)*) => {{
        eprintln!("[WARN] {}", format_args!($($arg)*));
    }};
}

/// Log an error message.
#[macro_export]
macro_rules! error {
    ($($arg:tt)*) => {{
        eprintln!("[ERROR] {}", format_args!($($arg)*));
    }};
}
